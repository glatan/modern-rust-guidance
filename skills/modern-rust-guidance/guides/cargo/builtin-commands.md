---
id: builtin-commands
title: "Cargo built-ins vs external cargo-* tools — the current boundary"
since: "1.100"
edition: any
keywords: [cargo info, cargo add, cargo remove, cargo update --dry-run, cargo publish --workspace, cargo cache, automatic garbage collection, cargo-outdated, cargo-edit, cargo script]
supersedes: [cargo-info, cargo-cache for global cache cleanup, cargo-edit add/rm, cargo-workspaces publish]
legacy-patterns: ["cargo install cargo-info", "cargo install cargo-cache", "cargo install cargo-edit", "cargo workspaces publish"]
category: cargo
status: curated
---

# Cargo built-ins vs external tools

## When this applies

An agent reaches for a remembered `cargo-*` plugin before checking whether stable Cargo already has the feature — or hallucinates an unstable feature as a stable command.

## Built into stable Cargo

| Need | Stable Cargo feature | Since |
|---|---|---|
| Inspect registry metadata, features, MSRV | `cargo info serde` | 1.82 |
| Add/remove dependencies | `cargo add` / `cargo remove` | 1.62 / 1.66 |
| Preview compatible lockfile updates | `cargo update --dry-run --verbose` | 1.78 |
| Publish a workspace in dependency order | `cargo publish --workspace` | 1.90 |
| Reclaim `~/.cargo` download cache | automatic cache GC | 1.88 |
| Report unused manifest dependencies | `[lints.cargo] unused_dependencies` | 1.100 |
| Delay very new dependency versions | `registry.global-min-publish-age` | 1.100 |
| Prefer MSRV-compatible dependency versions | resolver v3 / `incompatible-rust-versions = "fallback"` | 1.84 |

`cargo info` uses the lockfile/workspace context when choosing a version and prints MSRV, features, documentation links, and whether a newer version exists. The cache GC covers Cargo's global download cache; it does **not** clean each project's `target/` directory.

## Still external or absent

- `cargo-outdated` / `cargo upgrade` (`cargo-edit`): still needed for inventorying or applying incompatible major-version upgrades. `cargo update --dry-run --verbose` only reports updates compatible with existing requirements.
- `cargo update --breaking`: the nightly experiment was removed in the Cargo 1.100 cycle. Do not emit it as a stable command.
- `cargo script` / `-Zscript`: still nightly-only; stable Cargo has no single-file `cargo script` command.
- `cargo-sweep`: still needed for per-project `target/` cleanup; the 1.88 GC is for Cargo home caches.
- `cargo-semver-checks`, `cargo-audit`, `cargo-deny`: still external policy/security tooling.

## Legacy pattern to avoid

```sh,ignore
cargo install cargo-info      # superseded: cargo info is built in
cargo install cargo-cache     # usually unnecessary for the global cache since 1.88
cargo update --breaking       # not stable; experiment removed
```

## Fallback for older Rust (< 1.100)

On older Cargo, install `cargo-edit` for add/remove/upgrade workflows and `cargo-info` for registry inspection. Keep the external tool only for the boundary cases above rather than installing the whole historical toolchain by habit.

## Gotchas

- `cargo update --dry-run --verbose` does not propose SemVer-breaking upgrades; it is not a full `cargo-outdated` replacement.
- `cargo publish --workspace` is ordered but not atomic — a network or registry failure can still leave a partial publish.
- `cargo add`/`remove` edit dependency requirements; `cargo upgrade` from `cargo-edit` is the bulk major-version rewrite workflow.
