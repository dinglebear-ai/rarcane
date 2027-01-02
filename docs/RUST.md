---
title: "Rust"
created: "2026-07-30"
updated: "2027-01-02"
---

# Rust

What you need to build rarcane:

| Tool | What it is for | Install |
|---|---|---|
| Rust 1.99.1 | The compiler. `rust-toolchain.toml` picks the version | [rustup](https://rustup.rs) |
| `just` | Runs the recipes in the `Justfile`. Optional | `cargo install just` |
| `cargo-nextest` | Runs the tests faster. `just test` needs it | `cargo install cargo-nextest` |
| `taplo` | Checks TOML files | `cargo install taplo-cli` |
| `clang` and `mold` | Link faster on Linux. Optional | `apt install clang mold` |

Check that it works:

```bash
cargo build
cargo xtask --help
```

## Settings for Cargo

`.cargo/config.toml` in this repo only holds the shortcut `cargo xtask`. Keep it that way.
Settings that fit your computer, such as a faster linker, the number of jobs or `sccache`,
belong in your own `~/.cargo/config.toml`:

```toml
[target.x86_64-unknown-linux-gnu]
linker = "clang"
rustflags = ["-C", "link-arg=-fuse-ld=mold"]
```

Don't put `rustflags` for your platform in the repo's file. Cargo would mix them with
yours, or drop yours, on every computer that builds rarcane.

The profiles for a release are in `Cargo.toml`. [soma's page about
Rust](https://github.com/dinglebear-ai/soma/blob/main/docs/RUST.md) has the full setup that
all Dinglebear servers share.

GitHub builds the Windows and Mac programs on their own systems, so you don't need a
cross-compiler.
