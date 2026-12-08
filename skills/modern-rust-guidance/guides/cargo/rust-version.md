---
id: rust-version
title: "rust-version (MSRV) in Cargo.toml — declare it, respect it"
since: "1.56"
edition: any
keywords: [rust-version, MSRV, minimum supported rust version, resolver.incompatible-rust-versions]
supersedes: [README-only MSRV claims, CI-only MSRV gates]
legacy-patterns: ["# MSRV: 1.70", "rustc --version"]
category: cargo
status: curated
---

# `rust-version` field

## When this applies

Every crate with an MSRV policy — which should be every crate. `rust-version` makes Cargo fail at resolve time instead of letting an old rustc hit a syntax error mid-build.

## Modern pattern

```toml
[package]
name = "mylib"
version = "0.3.0"
edition = "2024"
rust-version = "1.85" # edition 2024 floor
```

```toml
# .cargo/config.toml — let users build with older-but-compatible toolchains
[resolver]
incompatible-rust-versions = "fallback" # pick dep versions matching MSRV
```

## Legacy pattern to avoid

```toml
# MSRV documented in README, enforced only in CI — users on old
# toolchains get opaque parse errors from newer syntax.
[package]
edition = "2024"
```

## Fallback

CI matrix on the MSRV toolchain; `cargo msrv`/`cargo-msrv` to bisect the true floor.

## Gotchas

- `rust-version` accepts `1.xx` / `1.xx.y` — keep it honest: a version that can't compile the code is a lie Cargo will believe.
- It's a **lower bound check on rustc**, not a guarantee deps respect it — `incompatible-rust-versions = "fallback"` (resolver setting, Cargo 1.84+) picks older dep versions that do.
- `cargo add` respects `rust-version` when picking versions (recent Cargo); manual edits bypass that.
- Workspaces: declare/inherit per-crate — `[workspace.package]` + `rust-version.workspace = true`.
- Bumping `rust-version` is a semver-ish event for libraries — document the policy (e.g., "MSRV = current stable minus 2") in the README and bump it deliberately, not accidentally via a new feature use.
- `cargo publish` warns if `rust-version` is missing on some profiles — include it in crate templates.
- Cargo 1.94 parses TOML 1.1. Multi-line inline tables/trailing commas are convenient, but contributors using Cargo < 1.94 cannot parse such a manifest. Cargo rewrites manifests on publish for older parsers, so this is primarily a development/MSRV-floor decision for people building the repository directly.
