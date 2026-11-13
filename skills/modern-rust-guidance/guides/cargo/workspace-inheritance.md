---
id: workspace-inheritance
title: "Workspace inheritance: [workspace.dependencies] + *.workspace = true"
since: "1.64"
edition: any
keywords: [workspace, workspace.dependencies, inheritance, Cargo.toml, workspace.package, workspace.lints, monorepo, publish, multi-package]
supersedes: [copy-pasted dependency versions across members, path+version drift]
legacy-patterns: ["version = \"0.1.0\" // in every member", "[dependencies] serde = \"1\""]
category: cargo
status: curated
---

# Cargo workspace inheritance

## When this applies

Any multi-crate workspace: dependency versions, `edition`/`rust-version`/`license`, and lints live **once** in the root `Cargo.toml`; members opt in with `.workspace = true`.

## Modern pattern

```toml
# root Cargo.toml
[workspace]
members = ["crates/*"]
resolver = "2"

[workspace.package]
edition = "2024"
rust-version = "1.85"
license = "MIT OR Apache-2.0"

[workspace.dependencies]
serde = { version = "1", features = ["derive"] }
tokio = { version = "1", features = ["full"] }
internal-crate = { path = "crates/internal" }

[workspace.lints.clippy]
pedantic = "warn"
```

```toml
# crates/foo/Cargo.toml
[package]
name = "foo"
edition.workspace = true
rust-version.workspace = true
license.workspace = true
version.workspace = true # version IS inheritable — or override per-member

[dependencies]
serde.workspace = true # version+features come from root
tokio = { workspace = true, features = ["macros"] } # member adds features
internal-crate.workspace = true
```

## Legacy pattern to avoid

```toml
# Every member repeating versions — drift is guaranteed:
[dependencies]
serde = { version = "1.0.219", features = ["derive"] }
```

## Fallback for older Rust (< 1.64)

Repeat versions; keep them aligned via `cargo upgrade -w`-style scripts or `cargo-edit`.

## Gotchas

- **Not inheritable**: `name` (each member needs its own). Everything else package-ish IS inheritable via `[workspace.package]` — `version`, `description`, `authors`, `keywords`, `categories`, `homepage`, `documentation`, `repository`, `publish`, `readme`, `exclude`/`include`, `edition`, `rust-version`, `license`.
- `.workspace = true` on a `path` dep resolves **relative to the root** — member-local `path` deps (not inherited) stay member-relative. That's the usual footgun.
- Features merge: root-declared features are a base set; members add, never remove — same unification rules as normal deps.
- `[workspace.dependencies]` entries are *templates* — nothing becomes a dependency until a member says `.workspace = true`.
- Workspace `rust-version` isn't enforced per-member publish — still declare `rust-version` in each published crate (inherit it).
- `resolver = "2"` (default since edition 2021) — required for correct feature unification with build deps; set it explicitly on virtual workspaces.
- `cargo publish` is **multi-package** since Cargo 1.90 — `cargo publish --workspace` publishes the whole workspace in dependency order (verify with `--dry-run` first).
