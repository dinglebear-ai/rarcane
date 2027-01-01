"use strict";

const test = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const { JSONPath } = require("jsonpath-plus");

const repoRoot = path.resolve(__dirname, "..", "..", "..");

test("release-please paths cover and transform every published version", () => {
  const config = JSON.parse(fs.readFileSync(path.join(repoRoot, "release-please-config.json"), "utf8"));
  const server = JSON.parse(fs.readFileSync(path.join(repoRoot, "server.json"), "utf8"));
  const paths = config.packages["."]["extra-files"]
    .filter((entry) => entry && entry.type === "json" && entry.path === "server.json")
    .map((entry) => entry.jsonpath);
  const next = "9.9.9";
  const versionPattern = /\d+\.\d+\.\d+(?:-[\w.]+)?(?:\+[-\w.]+)?/;

  for (const jsonpath of paths) {
    let matches = 0;
    JSONPath({
      resultType: "all",
      path: jsonpath,
      json: server,
      callback(payload) {
        matches += 1;
        assert.equal(typeof payload.value, "string", `${jsonpath} must select a string`);
        assert.match(payload.value, versionPattern, `${jsonpath} must select a versioned value`);
        payload.parent[payload.parentProperty] = payload.value.replace(versionPattern, next);
      },
    });
    assert.equal(matches, 1, `${jsonpath} must resolve exactly one live target`);
  }

  const publisher = server._meta["io.modelcontextprotocol.registry/publisher-provided"];
  assert.equal(server.version, next);
  assert.equal(server.packages.find((entry) => entry.identifier === "@dinglebear/rarcane").version, next);
  assert.equal(publisher.distribution.npm, `@dinglebear/rarcane@${next}`);
  assert.equal(publisher.buildInfo.version, next);
});

test("release-please paths transform both npm lockfile versions", () => {
  const config = JSON.parse(fs.readFileSync(path.join(repoRoot, "release-please-config.json"), "utf8"));
  const lockfile = JSON.parse(fs.readFileSync(path.join(repoRoot, "packages/arcane-rmcp/package-lock.json"), "utf8"));
  const paths = config.packages["."]["extra-files"]
    .filter((entry) => entry && entry.type === "json" && entry.path === "packages/arcane-rmcp/package-lock.json")
    .map((entry) => entry.jsonpath);
  const next = "9.9.9";

  for (const jsonpath of paths) {
    const matches = JSONPath({ resultType: "all", path: jsonpath, json: lockfile });
    assert.equal(matches.length, 1, `${jsonpath} must resolve exactly one lockfile target`);
    const [payload] = matches;
    payload.parent[payload.parentProperty] = next;
  }

  assert.equal(lockfile.version, next);
  assert.equal(lockfile.packages[""].version, next);
});

test("native hosted release checks architecture before packaging the binary", () => {
  const workflow = fs.readFileSync(path.join(repoRoot, ".github/workflows/release.yml"), "utf8");
  assert.match(workflow, /target: aarch64-apple-darwin\s+artifact: rarcane-macos-arm64\s+archive: rarcane-macos-arm64\.tar\.gz/);
  assert.match(workflow, /runner: macos-15/);
  const fileCheck = workflow.indexOf('file "$binary"');
  const lipoCheck = workflow.indexOf('lipo "$binary" -verify_arch arm64');
  const stage = workflow.indexOf("Stage artifact and checksum");
  assert.ok(fileCheck >= 0 && fileCheck < lipoCheck && lipoCheck < stage);
  assert.match(workflow, /COPYFILE_DISABLE=1 tar/);
  assert.match(workflow, /git merge-base --is-ancestor/);
  assert.doesNotMatch(workflow, /uses: \.\/\.github\/actions\/setup-rust-kache/);
  assert.doesNotMatch(workflow, /uses: actions\/cache@/);
  assert.match(workflow, /target: x86_64-pc-windows-msvc\s+artifact: rarcane-windows-x86_64\.exe\s+archive: rarcane-windows-x86_64\.tar\.gz\s+ext: "\.exe"\s+runner: windows-2025/);
  assert.match(workflow, /cargo build --release --locked --target x86_64-pc-windows-msvc --bin rarcane/);
  assert.match(workflow, /\.\/target\/x86_64-pc-windows-msvc\/release\/rarcane\.exe --version/);
  assert.doesNotMatch(workflow, /cargo-xwin|cargo xwin/);
});

test("release version resolves explicit or inherited Cargo versions and fails closed with missing workspace metadata", () => {
  const { spawnSync } = require("node:child_process");
  const os = require("node:os");
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "rarcane-version-"));
  try {
    const manifest = path.join(dir, "Cargo.toml");
    const reader = path.join(repoRoot, "scripts/cargo-version.py");
    const resolve = (source) => {
      fs.writeFileSync(manifest, source);
      return spawnSync("python3", [reader, manifest], { encoding: "utf8" });
    };
    const inherited = resolve('[workspace.package]\nversion="2.3.4"\n[package]\nversion.workspace=true\n');
    assert.equal(inherited.status, 0);
    assert.equal(inherited.stdout.trim(), "2.3.4");
    const explicit = resolve('[workspace.package]\nversion="2.3.4"\n[package]\nversion="5.6.7"\n');
    assert.equal(explicit.status, 0);
    assert.equal(explicit.stdout.trim(), "5.6.7");
    assert.notEqual(resolve('[package]\nversion.workspace=true\n').status, 0);
    assert.notEqual(resolve('[package]\nversion=7\n').status, 0);
    const workflow = fs.readFileSync(path.join(repoRoot, ".github/workflows/release.yml"), "utf8");
    assert.match(workflow, /python3 scripts\/cargo-version\.py Cargo\.toml/);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test("release-please targets inherited workspace and both local lock versions precisely", () => {
  const { execFileSync } = require("node:child_process");
  const cfg = JSON.parse(fs.readFileSync(path.join(repoRoot, "release-please-config.json"), "utf8"));
  assert.equal(cfg["release-type"], "simple");
  assert.equal(cfg["version-file"], "version.txt");
  const paths = cfg.packages["."]["extra-files"].filter((entry) => entry?.type === "toml");
  const parse = (file) => JSON.parse(execFileSync("python3", ["-c", "import json,sys,tomllib; print(json.dumps(tomllib.load(open(sys.argv[1],'rb'))))", path.join(repoRoot, file)], { encoding: "utf8" }));
  const manifest = parse("Cargo.toml");
  const lock = parse("Cargo.lock");
  assert.deepEqual(manifest.package.version, {workspace: true});
  const workspaceVersion = manifest.workspace.package.version;
  assert.equal(fs.readFileSync(path.join(repoRoot, "version.txt"), "utf8").trim(), workspaceVersion);
  // release-please 17.13.1 uses a tagged TOML AST: scalar names are objects
  // with a `value` field. Keep these filters stable across lockfile ordering.
  const taggedLock = {package: lock.package.map((entry) => ({...entry, name: {value: entry.name}, version: {value: entry.version}}))};
  const seen = new Set();
  for (const entry of paths) {
    const targets = JSONPath({path: entry.jsonpath, json: entry.path === "Cargo.lock" ? taggedLock : manifest, resultType: "all"});
    assert.equal(targets.length, 1, entry.jsonpath);
    const target = targets[0];
    if (entry.path === "Cargo.lock") {
      assert.equal(target.value.value, workspaceVersion);
      seen.add(target.parent.name.value);
    } else {
      assert.equal(target.value, workspaceVersion);
      assert.equal(entry.jsonpath, "$.workspace.package.version");
    }
  }
  assert.deepEqual(seen, new Set(["rarcane", "xtask"]));
  assert.equal(paths.length, 3);
});
