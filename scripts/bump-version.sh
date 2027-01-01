#!/usr/bin/env bash
# bump-version.sh — update version in all version-bearing files atomically.
#
# Usage:
#   ./scripts/bump-version.sh 1.3.5
#   ./scripts/bump-version.sh patch   # auto-increment patch
#   ./scripts/bump-version.sh minor   # auto-increment minor
#   ./scripts/bump-version.sh major   # auto-increment major

set -euo pipefail

REPO_ROOT="${CLAUDE_PLUGIN_ROOT:-$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)}"

# Cargo.toml is the canonical version source for this template.
# Plugin manifests intentionally do not contain a version field.
VERSION_FILES=(
    "${REPO_ROOT}/Cargo.toml"
    "${REPO_ROOT}/server.json"
    "${REPO_ROOT}/packages/arcane-rmcp/package.json"
    "${REPO_ROOT}/packages/arcane-rmcp/package-lock.json"
)

current_version() {
    python3 "${REPO_ROOT}/scripts/cargo-version.py" "${REPO_ROOT}/Cargo.toml"
}

bump() {
    local version="$1" part="$2"
    local major minor patch
    IFS='.' read -r major minor patch <<< "$version"
    case "$part" in
        major) echo "$((major + 1)).0.0" ;;
        minor) echo "${major}.$((minor + 1)).0" ;;
        patch) echo "${major}.${minor}.$((patch + 1))" ;;
    esac
}

# Resolve new version
ARG="${1:-}"
CURRENT="$(current_version)"

case "$ARG" in
    major|minor|patch) NEW="$(bump "$CURRENT" "$ARG")" ;;
    "") echo "Usage: $0 <version|major|minor|patch>"; exit 1 ;;
    *) NEW="$ARG" ;;
esac

[[ "$NEW" =~ ^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$ ]] || { echo "Expected a stable MAJOR.MINOR.PATCH version" >&2; exit 1; }
echo "Bumping $CURRENT → $NEW"
# The shared workspace version is inherited by the root crate and xtask. Let
# Cargo update only those workspace entries instead of rewriting all dependency
# versions whose textual value happens to equal the previous release.


for file in "${VERSION_FILES[@]}"; do
    [ -f "$file" ] || { echo "  skip (not found): $file"; continue; }
    sed -i "s/\"version\": \"${CURRENT}\"/\"version\": \"${NEW}\"/" "$file"
    sed -i "s/\"packageVersion\": \"${CURRENT}\"/\"packageVersion\": \"${NEW}\"/" "$file"
    sed -i "s/^version = \"${CURRENT}\"/version = \"${NEW}\"/" "$file"
    sed -i "s|@dinglebear/rarcane@${CURRENT}\"|@dinglebear/rarcane@${NEW}\"|" "$file"
    echo "  updated: ${file#"${REPO_ROOT}/"}"
done

if [ -f "${REPO_ROOT}/Cargo.toml" ]; then
    (cd "${REPO_ROOT}" && cargo update --workspace --offline)
fi

printf '%s\n' "$NEW" > "${REPO_ROOT}/version.txt"
bash "${REPO_ROOT}/scripts/check-version-sync.sh" "$REPO_ROOT"
echo "Done. Don't forget to add a CHANGELOG.md entry for ${NEW}."
