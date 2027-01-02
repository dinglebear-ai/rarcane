"use strict";

const test = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const { spawnSync } = require("node:child_process");
const crypto = require("node:crypto");

const root = path.resolve(__dirname, "../../..");
const release = fs.readFileSync(path.join(root, ".github/workflows/release.yml"), "utf8");
const caller = fs.readFileSync(path.join(root, ".github/workflows/release-please.yml"), "utf8");
const SHA = "39f6e01498ac464a4838282883fdee5469df9c4e";

function stepCode(name, marker = `      - name: ${name}\n`, source = release) {
  const start = source.indexOf(marker);
  assert.ok(start >= 0, `missing step ${name}`);
  const next = source.indexOf("\n      - ", start + marker.length);
  const step = source.slice(start, next < 0 ? undefined : next);
  const run = step.indexOf("        run: |\n");
  assert.ok(run >= 0);
  const lines = step.slice(run + "        run: |\n".length).split("\n");
  const script = [];
  for (const line of lines) {
    if (line.trim() && !line.startsWith("          ")) break;
    script.push(line.slice(10));
  }
  return script.join("\n");
}

function withFixture(fn) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "rarcane-release-fixture-"));
  try {
    const executable = (name, script) => fs.writeFileSync(path.join(dir, name), `#!/usr/bin/env bash\nset -euo pipefail\n${script}\n`, { mode: 0o755 });
    const run = (step, extra = {}) => spawnSync("bash", ["-c", step], {
      cwd: dir,
      encoding: "utf8",
      env: { PATH: `${dir}:${process.env.PATH}`, HOME: dir, RUNNER_TEMP: dir,
        GITHUB_REPOSITORY: "dinglebear-ai/rarcane", TAG_NAME: "v0.5.0", SOURCE_REF: SHA,
        RELEASE_ID: "506945664", ASSET_MANIFEST: crypto.createHash("sha256").update(JSON.stringify(Array.from({length:12}, () => ({digest:null,id:null,name:null}))) + "\n").digest("hex"), VERSION: "0.5.0", TARBALL: `${dir}/package.tgz`,
        INTEGRITY: "sha512-fixture", MODE: "ok", ...extra },
      timeout: 10000,
    });
    fn({ dir, executable, run });
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
}

test("release.yml is always started as its own run, which npm trusts, and never uses npm tokens", () => {
  assert.match(caller, /gh workflow run release\.yml --repo "\$GITHUB_REPOSITORY" --ref "\$TAG_NAME"/);
  assert.match(caller, /-f release_id="\$RELEASE_ID" -f recover_draft=false/);
  assert.match(caller, /RELEASE_ID: \$\{\{ needs.release-please.outputs.release_id \}\}/);
  assert.doesNotMatch(caller, /uses: \.\/|recover_tag|id-token: write/);
  assert.match(caller, /steps.release.outputs.upload_url/);
  assert.match(release, /\non:\n  workflow_dispatch:\n/);
  assert.doesNotMatch(release, /workflow_call:/);
  assert.doesNotMatch(release, /NPM_TOKEN|NODE_AUTH_TOKEN|npm whoami|softprops\/action-gh-release/);
  assert.match(release, /npm install --global --ignore-scripts npm@11\.21\.3/);
  assert.match(release, /node-version: 24/);
  assert.match(release, /--source-digest "\$SOURCE_REF" --deny-self-hosted-runners/);
  assert.match(release, /--signer-workflow "\$GITHUB_REPOSITORY\/\.github\/workflows\/release.yml"/);
  assert.match(release, /!inputs.recover_draft/);
  assert.match(release, /inputs.recover_draft && needs.stage-release-assets.result == 'skipped'/);
  assert.match(release, /npm run prepublishOnly/);
  assert.match(release, /finalize-release:\n    needs: \[release-meta, npm\]\n    if: \$\{\{ !cancelled\(\) && needs.release-meta.result == 'success' && needs.npm.result == 'success' \}\}/);
});

test("finalization pins tag and target without editing draft notes, refuses moved tags and wrong drafts", () => {
  withFixture(({ dir, executable, run }) => {
    executable("git", `
      if [[ "$MODE" == "network" ]]; then exit 128; fi
      if [[ "$MODE" == "wrong-tag" ]]; then printf '%040d\\trefs/tags/v0.5.0\\n' 1; exit 0; fi
      if [[ -e finalized ]]; then printf '%s\\trefs/tags/v0.5.0\\n' "$SOURCE_REF"; fi`);
    executable("gh", `
      if [[ "$*" == *"--method PATCH"* ]]; then
        [[ "$*" == *"tag_name=$TAG_NAME"* && "$*" == *"target_commitish=$SOURCE_REF"* && "$*" == *"draft=false"* ]]
        [[ "$*" != *"body="* ]]
        touch finalized
        jq -n --arg tag "$TAG_NAME" --arg sha "$SOURCE_REF" '{draft:false,tag_name:$tag,target_commitish:$sha}'
      else
        sha="$SOURCE_REF"
        [[ "$MODE" != "wrong-draft" ]] || sha=wrong
        jq -n --arg tag "$TAG_NAME" --arg sha "$sha" '{draft:true,tag_name:$tag,target_commitish:$sha,assets:[range(12)|{id:null,name:null,digest:null}],body:"OAuth upgrade note"}'
      fi`);
    const step = stepCode("Publish fully assembled draft by ID without retagging");
    for (const mode of ["wrong-tag", "wrong-draft", "network", "changed-assets"]) {
      const result = run(step, { MODE: mode, ...(mode === "changed-assets" ? { ASSET_MANIFEST: "different" } : {}) });
      assert.notEqual(result.status, 0, `${mode}: ${result.stderr}`);
      assert.ok(!fs.existsSync(path.join(dir, "finalized")), `${mode} must not finalize`);
    }
    const ok = run(step);
    assert.equal(ok.status, 0, ok.stderr);
    assert.ok(fs.existsSync(path.join(dir, "finalized")));
  });
});

test("npm publishes only on a version 404, verifies registry integrity, and refuses network errors or mismatches", () => {
  withFixture(({ dir, executable, run }) => {
    executable("npm", `
      case "$1" in
        view)
          if [[ "$MODE" == "network" ]]; then echo E503 >&2; exit 1; fi
          if [[ "$MODE" == "mismatch" ]]; then printf '"sha512-other"\\n'; exit 0; fi
          if [[ "$MODE" == "existing" || -e published ]]; then printf '"%s"\\n' "$INTEGRITY"; exit 0; fi
          echo E404 >&2; exit 1 ;;
        publish)
          [[ "$*" == *"$TARBALL"* && "$*" == *"--provenance"* ]]
          [[ -z "\${NODE_AUTH_TOKEN:-}" && -z "\${NPM_TOKEN:-}" ]]
          touch published ;;
        *) exit 10 ;;
      esac`);
    const step = stepCode("Publish immutable npm tarball via trusted OIDC or verify identical existing version");
    for (const mode of ["network", "mismatch", "existing"]) {
      const result = run(step, { MODE: mode });
      assert.equal(result.status === 0, mode === "existing", result.stderr);
      assert.ok(!fs.existsSync(path.join(dir, "published")), `${mode} must not publish`);
    }
    const result = run(step);
    assert.equal(result.status, 0, result.stderr);
    assert.ok(fs.existsSync(path.join(dir, "published")));
  });
});

test("draft preflight accepts exact original source and refuses wrong source or non-draft", () => {
  withFixture(({ executable, run }) => {
    executable("git", 'exit 0');
    executable("gh", `
      sha="$SOURCE_REF"; draft=true; tag="$TAG_NAME"
      [[ "$MODE" != "wrong-source" ]] || sha=wrong
      [[ "$MODE" != "published" ]] || draft=false
      [[ "$MODE" != "untagged" ]] || tag=untagged-fixture
      [[ "$MODE" != "other-tag" ]] || tag=v0.4.9
      jq -n --arg sha "$sha" --arg tag "$tag" --argjson draft "$draft" '{draft:$draft,target_commitish:$sha,tag_name:$tag}'`);
    const step = stepCode("Verify exact draft and source");
    for (const mode of ["wrong-source", "published", "other-tag"]) {
      assert.notEqual(run(step, { MODE: mode, RECOVER_DRAFT: "true" }).status, 0);
    }
    assert.equal(run(step, { RECOVER_DRAFT: "true" }).status, 0);
    for (const recover of ["true", "false"]) {
      assert.equal(run(step, { MODE: "untagged", RECOVER_DRAFT: recover }).status, 0,
        "release-please may leave an untagged draft identified by exact ID and source");
      assert.notEqual(run(step, { MODE: "other-tag", RECOVER_DRAFT: recover }).status, 0,
        "a different explicit version must not be accepted");
    }
  });
});

test("attestation gate verifies every binary and archive and rejects tampering before finalization", () => {
  withFixture(({ dir, executable, run }) => {
    executable("gh", `
      [[ "$*" == *"--source-digest $SOURCE_REF"* && "$*" == *"--deny-self-hosted-runners"* ]]
      printf '%s\\n' "$*" >> ../../attestations
      [[ "$MODE" != "bad-attestation" ]]`);
    const assets = path.join(dir, "dist/release-assets");
    fs.mkdirSync(assets, {recursive:true});
    const names = ["rarcane-linux-x86_64", "rarcane-macos-arm64", "rarcane-windows-x86_64.exe", "rarcane-x86_64.tar.gz", "rarcane-macos-arm64.tar.gz", "rarcane-windows-x86_64.tar.gz"];
    for (const name of names) {
      const payload = `fixture ${name}`;
      const hash = crypto.createHash("sha256").update(payload).digest("hex");
      fs.writeFileSync(path.join(assets, name), payload);
      // Native Windows GNU sha256sum writes the binary marker, unlike Linux/macOS.
      const marker = name.includes("windows") ? "*" : " ";
      fs.writeFileSync(path.join(assets, `${name}.sha256`), `${hash} ${marker}${name}\n`);
    }
    const step = stepCode("Require checksums and hosted build provenance for the immutable source");
    assert.notEqual(run(step, { MODE:"bad-attestation" }).status,0);
    fs.writeFileSync(path.join(dir,"attestations"), "");
    const valid = run(step);
    assert.equal(valid.status, 0, valid.stderr);
    assert.equal(fs.readFileSync(path.join(dir,"attestations"),"utf8").trim().split("\n").length, names.length);
    const sidecar = path.join(assets,"rarcane-windows-x86_64.exe.sha256");
    const checksum = fs.readFileSync(sidecar,"utf8");
    for (const invalid of [checksum.replace("*", "**"), checksum.replace("rarcane-windows-x86_64.exe", "different.exe"), checksum.trim() + " extra\n"]) {
      fs.writeFileSync(sidecar, invalid);
      const rejected = run(step);
      assert.notEqual(rejected.status, 0);
      assert.match(rejected.stdout, /Invalid checksum metadata/);
    }
    fs.writeFileSync(sidecar,checksum);
    fs.writeFileSync(path.join(assets,names[0]), "tampered");
    assert.notEqual(run(step).status,0);
  });
});

test("normal release requires the OIDC workflow revision to equal its source; recovery reuses existing attestations", () => {
  withFixture(({ dir, run }) => {
    const step = stepCode("Resolve draft release", "        name: Resolve draft release\n");
    const env = { GITHUB_REF:"refs/heads/main", GITHUB_OUTPUT:path.join(dir,"outputs"), GITHUB_SHA:SHA, RECOVER_DRAFT:"false" };
    assert.equal(run(step, env).status, 0);
    const advanced = { ...env, GITHUB_SHA:"a".repeat(40) };
    const rejected = run(step, advanced);
    assert.notEqual(rejected.status, 0);
    assert.match(rejected.stdout, /stop before building/);
    assert.equal(run(step, { ...advanced, RECOVER_DRAFT:"true" }).status,0);
    assert.equal(run(step, { ...env, GITHUB_REF:"refs/tags/v0.5.0" }).status, 0);
    for (const ref of ["refs/tags/v0.4.9", "refs/heads/other", "refs/heads/v0.5.0"]) {
      assert.notEqual(run(step, { ...env, GITHUB_REF:ref }).status, 0, ref);
    }
  });
});

test("the release tag is made once at the exact commit, kept when right, and never moved", () => {
  withFixture(({ dir, executable, run }) => {
    executable("gh", `
      case "$2" in
        */git/matching-refs/tags/v0.5.0)
          [[ "$MODE" != "network" ]] || exit 1
          other='{"ref":"refs/tags/v0.5.0-rc.1","object":{"sha":"other"}}'
          case "$MODE" in
            right) printf '[%s,{"ref":"refs/tags/v0.5.0","object":{"sha":"%s"}}]' "$other" "$SOURCE_REF" ;;
            moved) printf '[{"ref":"refs/tags/v0.5.0","object":{"sha":"other"}}]' ;;
            *) printf '[%s]' "$other" ;;
          esac ;;
        */git/refs) [[ "$*" == *"ref=refs/tags/$TAG_NAME"* && "$*" == *"sha=$SOURCE_REF"* ]]; touch created ;;
        *) exit 10 ;;
      esac`);
    const step = stepCode("Make the release tag at the exact commit", undefined, caller);
    const created = path.join(dir, "created");
    for (const mode of ["moved", "network", "right"]) {
      const result = run(step, { MODE: mode });
      assert.equal(result.status === 0, mode === "right", `${mode}: ${result.stderr}`);
      assert.ok(!fs.existsSync(created), `${mode} must not make a tag`);
    }
    const result = run(step);
    assert.equal(result.status, 0, result.stderr);
    assert.ok(fs.existsSync(created));
  });
});
