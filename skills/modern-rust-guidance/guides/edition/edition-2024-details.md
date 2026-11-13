---
id: edition-2024-details
title: "Edition 2024 details: unsafe attrs, unsafe env, tail drops, gen"
since: "1.85"
edition: "2024"
keywords: [edition 2024, unsafe attributes, no_mangle, export_name, link_section, env::set_var, unsafe_op_in_unsafe_fn, tail_expr_drop_order, gen keyword]
supersedes: ["#[no_mangle]", "#[export_name]", "env::set_var without unsafe"]
legacy-patterns: ["#[no_mangle]", "#[export_name =", "#[link_section", "std::env::set_var("]
category: edition
status: curated
---

# Edition 2024 — the smaller breaking changes

`edition-2024` guide covers the headline items. These are the compile-breakers agents hit on migrated code.

## `#[unsafe(...)]` attributes — hard error

```rust
#[unsafe(no_mangle)]
pub extern "C" fn exported() {}

#[unsafe(export_name = "renamed")]
fn alias() {}

#[unsafe(link_section = ".probe")]
static _S: u8 = 0;
```

Bare `#[no_mangle]`/`#[export_name]`/`#[link_section]` are **compile errors** in 2024 (`unsafe attribute used without unsafe`). Also applies to `#[unsafe(naked)]`/`#[unsafe(link_section)]` on `unsafe extern` items. `cargo fix --edition` rewrites these.

## `std::env::set_var` / `remove_var` are `unsafe fn`

```rust
fn init() {
    unsafe {
        // SAFETY: called before any threads are spawned.
        std::env::set_var("APP_MODE", "prod");
    }
}
```

Process-wide env mutation races with readers in other threads → genuinely unsafe. Safer alternatives: pass config down, or `Command::env` for children. `env::var` stays safe.

## Other 2024 landmines

- **`unsafe_op_in_unsafe_fn`** is warn-by-default in 2024: `unsafe fn` bodies no longer grant an implicit `unsafe {}` block — wrap the unsafe ops explicitly (deny it crate-wide via `#![deny(unsafe_op_in_unsafe_fn)]` or `[lints]`).
- **`tail_expr_drop_order`** (1.90): drop order of temporaries in tail expressions changed in 2024 — `RefCell` borrows in tail position can now panic where they silently worked before.
- **`impl Trait` lifetime capture**: captures all in-scope lifetimes — see `use-precise-capturing`.
- **`gen` is a reserved keyword** (generator syntax incoming) — rename `gen` bindings/modules.
- **`if let` temporary scope**: temporaries in `if let` scrutinees drop before the `else` branch in 2024 — subtle `MutexGuard`/`RefMut` behavior change.
- **Match ergonomics restrictions** tightened (the `binding_modifier` rework, not `expr_2021`): `mut` on binding-mode-reference mixing is an error in 2024.
- **`never_type` fallback**: `!`-inferring positions now fail loudly instead of silently falling back to `()`.

## Fallback

These rules don't apply below edition 2024 — the crate compiles as before. `cargo fix --edition` + `cargo build` on 2021 → review → `edition = "2024"`.

## Gotchas

- `unsafe(set_var)` in 2024 is a **signal**, not busywork — audits of set_var call sites usually find real races; prefer `std::sync::OnceLock` config or passing env through `Command`.
- The attribute change is edition-gated: `#[no_mangle]` still fine in `edition = "2021"` crates — same toolchain.
- `tail_expr_drop_order` fixes are usually "bind to a local first" — `let guard = l.lock(); f(guard)` instead of `f(l.lock().unwrap())` at tail position.
