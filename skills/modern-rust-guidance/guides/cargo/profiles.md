---
id: profiles
title: "Cargo profiles: opt-level/debug/lto/strip per-profile and per-package"
since: "1.59"
edition: any
keywords: [profile, opt-level, lto, codegen-units, strip, debug, release, panic, workspace profile]
supersedes: [RUSTFLAGS for profile concerns, strip via post-build]
legacy-patterns: ["RUSTFLAGS=\"-C lto", "[profile.release]", "panic = \"abort\""]
category: cargo
status: curated
---

# `[profile.*]` in Cargo.toml

## When this applies

Build-speed/binary-size/perf tuning belongs in the manifest — not in `RUSTFLAGS` env or CI flags.

## Modern pattern

```toml
# root workspace Cargo.toml (profiles only work at the ROOT)
[profile.dev]
opt-level = 0
debug = true # or "line-tables-only" / "limited"
debug-assertions = true
overflow-checks = true

[profile.dev.package."*"]
opt-level = 1 # deps get a speed boost without hurting your debug experience

[profile.release]
opt-level = 3
lto = "fat" # or "thin" — fat is slower to build, faster to run
codegen-units = 1 # max optimization (slower builds)
strip = "symbols" # or "debuginfo" — 1.59+
panic = "unwind" # default; "abort" for size/security, breaks catch_unwind

[profile.bench]
inherits = "release" # benches share the release profile by default anyway
```

## Legacy pattern to avoid

```bash
RUSTFLAGS="-C target-cpu=native -C lto=fat" cargo build --release # CI-only, invisible in manifest
```

## Gotchas

- **Profiles are workspace-root only** — member-crate `[profile]` sections are ignored (warning since forever); put them in the root `Cargo.toml` even in single-crate workspaces.
- `strip = true` / `"symbols"` / `"debuginfo"` — stable since 1.59; `strip` on a `bin`/`cdylib` removes the symbols, not the rlib.
- An empty `[profile.release]` table is not an optimization change — it merely inherits Cargo defaults. Populate it only when you are choosing non-default settings.
- `panic = "abort"` in `release` breaks `catch_unwind` and `thread::spawn` joins-on-panic semantics — use it when you've measured the win. In `dev` it usually trades away useful panic unwinding/test behavior for little benefit, so don't copy release hardening there by default.
- `codegen-units = 1` is the classic `lto`-adjacent win — combine with `lto = true`/`"fat"` for max perf; `codegen-units = 16` for faster dev builds.
- `debug-assertions`/`overflow-checks` are **on** in dev, **off** in release — `debug_assert!`/`checked_*` behave accordingly.
- `[profile.dev.build-override]` controls build scripts/proc-macros separately (they run on the host).
- Custom profiles: `[profile.custom]` + `cargo build --profile custom` — `test` inherits `dev` defaults, `bench` inherits `release`.

## Fallback

Profile keys (`opt-level`, `lto`, `codegen-units`, `strip`, `panic`, per-package overrides) each work back to ~1.57 — below that, `[profile.release]` plain keys only; `strip` in particular needs the toolchain flag equivalent.
