---
id: build-warnings
title: "build.warnings / CARGO_BUILD_WARNINGS — deny warnings without RUSTFLAGS"
since: "1.97"
edition: any
keywords: [build.warnings, CARGO_BUILD_WARNINGS, deny warnings, cargo warnings, CI warnings]
supersedes: [RUSTFLAGS=-D warnings in CI]
legacy-patterns: ["RUSTFLAGS=\"-D warnings\"", "RUSTFLAGS=-Dwarnings"]
category: cargo
status: curated
---

# `build.warnings` / `CARGO_BUILD_WARNINGS` (1.97)

## When this applies

CI should fail on warnings, or local output is too noisy while fixing errors. The old answer was `RUSTFLAGS="-D warnings"`; that rebuilds the world with different flags and can affect how dependencies are compiled.

## Modern pattern

```sh
CARGO_BUILD_WARNINGS=deny cargo check --workspace --all-targets --keep-going
```

Or in config:

```toml,ignore
# .cargo/config.toml
[build]
warnings = "deny" # allow | warn | deny
```

`deny` turns warnings into build failure without changing `RUSTFLAGS`; `allow` silences warning output temporarily; the default `warn` preserves normal behavior.

## Legacy pattern to avoid

```sh,ignore
RUSTFLAGS="-D warnings" cargo check
```

This changes compiler flags, invalidates cache entries, and couples warning policy to the compiler invocation rather than Cargo's build orchestration.

## Fallback for older Rust (< 1.97)

Keep `RUSTFLAGS="-D warnings"` in CI, preferably scoped to workspace crates rather than exported globally for every nested build. Upgrade the CI toolchain before relying on `CARGO_BUILD_WARNINGS`.

## Gotchas

- Combine `deny` with `--keep-going` so CI reports all actionable warnings instead of stopping at the first package.
- This controls whether warnings fail the Cargo build; it does not choose which lints are enabled. Use `[lints]` for policy (see `cargo/lints-table`).
- Dependencies are normally cap-linted; do not expect `deny` to make upstream warnings your crate's fault.
- Linker output has its own `linker_messages` lint behavior in 1.97 — silence it deliberately rather than disabling all warnings.
