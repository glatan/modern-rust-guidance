---
id: lints-table
title: "[lints] tables in Cargo.toml — including [lints.cargo] and unused_dependencies"
since: "1.74"
edition: any
keywords: [lints, clippy config, workspace lints, cargo::unused_dependencies, unused deps, Cargo.toml]
supersedes: [crate-root #![allow], RUSTFLAGS -A, cargo-udeps, cargo-machete]
legacy-patterns: ["#![allow(", "#![warn(", "cargo udeps", "cargo machete"]
category: cargo
status: curated
---

# `[lints]` tables

## When this applies

Centralizing lint policy in `Cargo.toml` (rustc + Clippy) instead of `#![...]` attributes, sharing it across a workspace, and — since 1.100 — Cargo's own lints including the built-in unused-dependency check.

## Modern pattern

```toml,ignore
# Cargo.toml
[lints.rust]
unsafe_op_in_unsafe_fn = "warn"
unused_lifetimes = "warn"

[lints.clippy]
# priority resolves overlap when groups set different levels
pedantic = { level = "warn", priority = -1 }
unwrap_used = "deny"

# 1.100+: Cargo's own lint namespace
[lints.cargo]
unused_dependencies = "warn"
```

Workspace-wide:

```toml,ignore
# root Cargo.toml
[workspace.lints.rust]
unsafe_op_in_unsafe_fn = "warn"

# member Cargo.toml
[lints]
workspace = true
```

## `cargo::unused_dependencies` (1.100)

**On by default at `warn`.** Cargo reports `Cargo.toml` deps the code never uses — natively, without `cargo-udeps`/`cargo-machete`:

```text
warning: unused dependency `tracing-subscriber`
 = note: `cargo::unused_dependencies` is set to `warn` by default
```

## Legacy pattern to avoid

```rust
#![allow(unused)] // crate-root blanket suppression — rots silently
```

```toml,ignore
# ad-hoc RUSTFLAGS = "-A dead_code" in CI — invisible to local builds
```

## Fallback for older Rust

- < 1.74: `#![warn]`/`#![deny]` at crate root or `.cargo/config.toml` rustflags.
- < 1.100 for unused deps: `cargo-machete`/`cargo-udeps` in CI.

## Gotchas

- **Unused-deps coverage caveat**: the warning only fires when *all* build targets that could use a dep are built — `cargo check --bin foo` alone won't warn (another bin might use it), and `dev-dependencies` never warn. Use `cargo check --all-targets` for full coverage.
- `[lints]` needs cargo ≥1.74 in `rust-version` implicitly — older cargo errors on the table.
- `priority` is required when two entries set the same lint to different levels (group + individual) — error without it.
- Table lints apply to the current package's code only, not to dependencies — that's the point vs `-A` flags.
