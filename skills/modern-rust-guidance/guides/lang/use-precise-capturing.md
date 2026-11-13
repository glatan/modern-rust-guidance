---
id: use-precise-capturing
title: "impl Trait + use<> — precise lifetime/param capture"
since: "1.82"
edition: any
keywords: [use bound, precise capturing, impl Trait, lifetime capture, RPIT, APIT]
supersedes: [+ '_ workarounds, named type params to force capture]
legacy-patterns: ["impl Iterator<Item = &'_", "+ 'a // to capture"]
category: lang
status: curated
---

# `use<>` precise capturing

## When this applies

`impl Trait` return types that should borrow from *some but not all* in-scope lifetimes/parameters — the signature lies otherwise.

Edition 2024 note: `impl Trait` now captures **all** in-scope lifetimes by default (was: none unless named) — `use<>` is the way back down.

## Modern pattern

```rust
// `n` is used eagerly — the return borrows only `xs`, so `use` names
// exactly the one lifetime it relies on (despite `'b` being in scope).
fn head<'a, 'b, T>(xs: &'a [T], n: &'b usize) -> impl Iterator<Item = &'a T> + use<'a, T> {
    let n = *n;
    xs.iter().take(n)
}
```

```rust
// Nothing captured — fully owned return type, explicit about it.
fn owned() -> impl Iterator<Item = u32> + use<> {
    (0..10).into_iter()
}
```

## Legacy pattern to avoid

```rust,ignore
// Pre-1.82 tricks: adding `+ 'a` just to name ONE lifetime meant
// capturing it opaquely anyway; unused-params required PhantomData
// or named type params purely to mention them in bounds.
```

## Fallback for older Rust (< 1.82)

Write the lifetime bounds directly (`impl Iterator<Item = &'a T> + 'a`); pre-2024 editions already only captured named lifetimes.

## Gotchas

- `use<...>` must name a **subset** of params/lifetimes actually usable by the impl — capturing less than needed errors; capturing more than needed is the point.
- All type params must be listed if any is (`use<T>` requires all type params of the fn — can't drop a `U`); lifetimes can be freely subset.
- `use<>` with nothing = explicitly non-capturing — clearer than relying on pre-2024 defaults.
- In edition 2024 the default flipped to capture-everything — code migrated by `cargo fix --edition` may hold over-capturing signatures; tighten with `use<>` for API honesty.
- `async fn`/`impl Future` positions have the same capture rules (AFIT included).
