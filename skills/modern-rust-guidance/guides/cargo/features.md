---
id: features
title: "Feature flags: dep: syntax, weak deps, additive design"
since: "1.60"
edition: any
keywords: [features, dep:, optional dependency, weak dependency, cfg(feature), cargo features]
supersedes: [implicit features from optional deps, implicit feature naming]
legacy-patterns: ["serde = { optional = true }", "feature = \"serde\" // implicit", "[features] default ="]
category: cargo
status: curated
---

# Cargo features — the rules that changed

## When this applies

`[features]` design for libraries. Two mechanical changes since 1.60: `dep:` hides implicit features, `?` weakens dep-on-dep edges.

## Modern pattern

```toml
[dependencies]
serde = { version = "1", optional = true, features = ["derive"] }
rayon = { version = "1", optional = true }

[features]
default = []
# dep: makes `serde` an impl detail — no implicit `serde` feature leaks:
serde-impl = ["dep:serde"]
# weak dep: enable rayon's own `serde` feature only if rayon itself is on:
parallel = ["dep:rayon", "rayon?/serde"]
full = ["serde-impl", "parallel"]
```

```rust
#[cfg(feature = "serde-impl")]
mod serde_impl {}
```

## Legacy pattern to avoid

```toml
[dependencies]
serde = { version = "1", optional = true }
# implicit feature `serde = ["dep:serde"]` — public API surface you didn't choose
```

## Gotchas

- **Features are additive** — never gate *behavior changes* behind a feature two crates might disagree on (semver hazard); `no_std`-style "remove" features break unification.
- `dep:foo` needs 1.60+; before that, `foo = ["dep:foo"]` was spelled by the implicit feature — `dep:` is the only way to hide it.
- `pkg/feat` enables `pkg`'s feature; `pkg?/feat` enables it **iff `pkg` is already enabled** (weak dep, 1.60) — the "enable serde on tokio when tokio is enabled" pattern.
- `cfg(feature = "x")` in code + `dep:` in TOML keeps impl details private; use `[lints] unexpected_cfgs` + `cargo::rustc-check-cfg` (build.rs guide) to catch name drift.
- `default = []` hygiene: default features should be the common case, not "everything" — `full`/`all` aggregate features exist for that.
- Feature resolution unified in `resolver = "2"` (edition 2021+) — build-dep and dep feature sets stay separate.
- `cargo add foo --optional` / `--features` / `cargo features` (cargo-edit) — check tree with `cargo tree -e features`.

## Fallback

`features`/`resolver` mechanics predate 1.60 for practical purposes — the gated bits (`dep:` syntax, weak `?/` deps, `resolver = "2"`) each carry their own version inline; below them, name the dep's feature explicitly instead of `dep:`.
