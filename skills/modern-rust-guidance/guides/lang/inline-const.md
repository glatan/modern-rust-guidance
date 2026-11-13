---
id: inline-const
title: "const { } blocks — inline const evaluation"
since: "1.79"
edition: any
keywords: [const block, inline const, const generics, const eval, array length]
supersedes: [named const items for one-off values]
legacy-patterns: ["const N: usize =", "static "]
category: lang
status: curated
---

# `const { }` expressions

## When this applies

A compile-time-evaluated value where you don't want to name it — array lengths, const-generic arguments, const contexts inside expressions.

## Modern pattern

```rust
fn buffer() -> [u8; 4096] {
    [0; const { 64 * 64 }] // anonymous const item — no module-scope name
}

fn bits_in_u64() -> usize {
    const { std::mem::size_of::<u64>() * 8 }
}
```

```rust
// Const items get evaluated once and shared — including in generics.
fn table() -> &'static [u8; 4] {
    const { &[1, 2, 3, 4] }
}
```

## Legacy pattern to avoid

```rust
const TABLE_OLD: [u8; 4] = [1, 2, 3, 4]; // named item for a one-off value
fn table_old() -> &'static [u8; 4] {
    &TABLE_OLD
}
```

## Fallback for older Rust (< 1.79)

Named `const` items or `static`s hoisted to module scope.

## Gotchas

- `const { }` creates an **anonymous const item** — it can't capture local variables (`const { x + 1 }` where `x` is a let-bound var is an error).
- Anonymous consts also **can't see enclosing generics** — `const { N }` where `N` is a const param is an error. Param-dependent const exprs (`{ N + 8 }` in type position) are `generic_const_exprs` and still **unstable** — don't emit them.
- The block must be const-evaluable — no `Heap` ops, no `Vec::new` (it's runtime), but `size_of`, arithmetic, `&'static` arrays/strs are fine.
- `const { }` in a `static`/`const` initializer is redundant but harmless.
- Great for `#[cfg]`-style sizing: `const { size_of::<Header>() + size_of::<Payload>() }` inline in a union/array decl.
