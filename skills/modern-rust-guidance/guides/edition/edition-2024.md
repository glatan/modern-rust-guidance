---
id: edition-2024
title: "Edition 2024 — what changed and what it gates"
since: "1.85"
edition: "2024"
keywords: [edition, edition 2024, 2024 edition, migration, gen keyword, unsafe attributes, unsafe_op_in_unsafe_fn, static_mut_refs, tail_expr_drop_order, prelude, let chains]
supersedes: [edition 2021 idioms]
legacy-patterns: ["#[no_mangle]", "#[export_name", "edition = \"2021\""]
category: edition
status: curated
---

# Edition 2024

## When this applies

`cargo new` defaults to `edition = "2024"` since 1.85. Migrate existing crates with `cargo fix --edition` then bump the field. Guides tagged `edition: 2024` (e.g. `let-chains`) apply only here.

## What actually changed

**New syntax & gates**

- `let`-chains in `if`/`while` — see `lang/let-chains` (needs ≥1.88 too).
- `gen` is a reserved keyword — `r#gen` to keep old identifiers; `gen` *blocks* themselves are still unstable, do not use.
- `unsafe` attributes: `#[no_mangle]` → `#[unsafe(no_mangle)]`, `#[export_name]` → `#[unsafe(export_name = "...")]`, `#[unsafe(link_section = "...")]`. Bare forms error in 2024.

**Stricter unsafe**

- `unsafe_op_in_unsafe_fn`: inside `unsafe fn`, unsafe ops need explicit `unsafe { }` — the signature no longer makes the whole body unsafe.
- `static_mut_refs`: taking `&`/`&mut` to a `static mut` is a hard error — use `UnsafeCell`/`SyncUnsafeCell` or atomics.

**Semantics**

- `tail_expr_drop_order`: tail-expression temporaries drop *before* locals in 2024 (was: after). `cargo fix --edition` inserts `.into()`/`let` bindings where behavior changes — review them, don't merge blind.
- `if let` scrutinee temporaries: scope tightened so `if let PAT = EXPR` drops `EXPR`'s temporaries before the `else` arm — fixes long-standing `let`-temp footguns.
- `impl Trait` in return position captures *all* lifetimes by default in 2024 (RPIT, including RPITIT); opt out with `+ use<'a, T>` precise capturing (syntax itself stable since 1.82 in all editions). APIT still matters because its anonymous type parameters are in scope for an RPIT, but `use<>` cannot name them unless you rewrite them as explicit generics.
- Prelude additions: `Future`, `IntoFuture` (`AsyncFn*` joined in 1.85, all editions).
- `macro_rules` `expr` fragments now also match `const`/`_`/inline-const — `expr_2021` recovers old matching if a macro depended on it.

## Modern pattern

```toml,ignore
# Cargo.toml
[package]
edition = "2024"
rust-version = "1.85"
```

```rust,edition-2024
#[unsafe(no_mangle)]
pub extern "C" fn entry() {}

unsafe fn raw(p: *mut u8) {
    unsafe { *p = 0 } // explicit inner unsafe block (2024)
}
```

## Fallback for older Rust (edition ≤ 2021)

Stay on 2021: all 2024-gated guides have explicit fallbacks. Don't flip `edition` casually on public crates — it's a semver-relevant MSRV event.

## Gotchas

- `cargo fix --edition` is conservative: it rewrites *for* compat, not *to* idioms — run `cargo clippy` after and fix by hand.
- Edition is **per-crate**: a 2021 dependency calling your 2024 crate is fine; mixing inside one file is impossible.
- `rustfmt` follows `style_edition` — set `style_edition = "2024"` in `rustfmt.toml` deliberately or formatting diffs will surprise reviewers.
- never-type fallback (`()`→`!`) now applies to pre-2024 editions too since 1.100 — edition choice no longer shields that edge case; see `lang/never-type`.
