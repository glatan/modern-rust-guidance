---
id: build-rs-directives
title: "build.rs: cargo:: directive syntax + check-cfg"
since: "1.77"
edition: any
keywords: [build script, cargo::, cargo:, check-cfg, rustc-cfg, rerun-if-changed, CARGO_CFG_FEATURE, CARGO_CFG_DEBUG_ASSERTIONS, DEP_, cargo::metadata, build-dependencies]
supersedes: [cargo: single-colon directives, unguarded cfg names]
legacy-patterns: ["cargo:rustc-cfg=", "cargo:rerun-if-changed=", "cargo::rustc-check-cfg"]
category: cargo
status: curated
---

# `build.rs` — modern directive syntax

## When this applies

Any `build.rs` that emits cfg flags, reruns conditions, or linker args. The `cargo::` (double-colon) namespace landed in 1.77 — new keys will *only* exist there.

## Modern pattern

```rust
fn main() {
    // Declare custom cfgs up-front (silences unexpected_cfgs warnings):
    println!("cargo::rustc-check-cfg=cfg(feature_foo)");
    if version_supports() {
        println!("cargo::rustc-cfg=feature_foo");
    }
    println!("cargo::rerun-if-changed=src/wrapper.c");
    println!("cargo::rerun-if-env-changed=MY_PREFIX");
    println!("cargo::warning=generated code refreshed");
}

fn version_supports() -> bool {
    true
}
```

## Legacy pattern to avoid

```rust,ignore
println!("cargo:rustc-cfg=feature_foo"); // old single-colon — still works, old namespace
// cargo::rustc-cfg is identical behavior; only NEW keys are cargo::-only
println!("cargo:rustc-check-cfg=cfg(feature_foo)"); // ERROR — key never existed in cargo:
```

Undeclared `rustc-cfg` → `unexpected_cfgs` warnings (1.80+ lint) — `check-cfg` is the fix.

## Fallback for older Rust (< 1.77)

`cargo:` single-colon for everything except `check-cfg`/`metadata`/`warning` (those need `cargo::` or don't exist).

## Gotchas

- `cargo:` and `cargo::` are interchangeable **for pre-1.77 keys** — mixing is legal; pick `cargo::` for new code so `check-cfg`/`warning`/`metadata` don't surprise.
- `cargo::rustc-check-cfg=cfg(name)` accepts `cfg(name, values("v1","v2"))` — declare value sets for feature-y cfgs.
- `rerun-if-changed` on a missing file = always rerun → slow builds; `rerun-if-env-changed` covers env-driven codegen.
- `cargo::warning=` (1.77) — build warnings that surface without failing; there's no `cargo::error=` — panic! for hard fails.
- `CARGO_CFG_DEBUG_ASSERTIONS` (1.93) is available to build scripts and follows the profile being built — prefer it over inferring debug/release from `PROFILE` when enabling assertion-dependent code generation.
- `cargo::metadata KEY=VALUE` — pass values to dependent crates' build scripts via `DEP_<PKG>_<KEY>` env.
- Links to system libs: `cargo::rustc-link-lib`, `rustc-link-search`, plus `pkg-config`/`cc` crates for real C builds — don't hand-roll `-L` logic.
- `links = "..."` in Cargo.toml makes the build script the sole owner of that native dep — required for native-linking scripts.
- `CARGO_CFG_FEATURE` env (1.85+) lists enabled features — read it in build.rs instead of hand-parsing `cargo build --features` invocations; `CARGO_CFG_*` covers every `--cfg` flag (`target_os`, `target_arch`, `feature`, …).
- `CARGO_BIN_EXE_<name>` (1.94) is now set at *runtime* too — integration tests get the built binary path; runtime code can embed sibling binaries' locations.
