---
id: generics-vs-dyn
title: "Generics vs dyn Trait — static vs dynamic dispatch selection"
since: "1.86"
edition: any
keywords: [generics, dyn Trait, trait object, monomorphization, dynamic dispatch, impl Trait, Box<dyn>, vtable]
supersedes: [Box<dyn Trait> by default, generics everywhere for flexibility]
legacy-patterns: ["Box<dyn Iterator", "&dyn Display // in hot paths", "enum_dispatch"]
category: lang
status: curated
---

# Generics vs `dyn Trait`

## The decision

| Use | Why |
|---|---|
| `impl Trait` / `<T: Trait>` params | static dispatch, inlined, sized — **default for hot paths** |
| `&dyn Trait` / `Box<dyn Trait>` | heterogenous collections, object safety allows it, plugin boundaries |
| `impl Trait` in returns | caller doesn't name the concrete type; still static |
| `enum` of variants | closed set + matching beats dyn when the set is finite |
| `dyn Trait + Send + 'static` | trait objects crossing threads/ownership |

## Modern pattern

```rust
fn static_dispatch(it: impl Iterator<Item = u32>) -> u32 {
    it.sum() // monomorphized — zero-cost
}

fn dynamic_store(v: Vec<Box<dyn std::fmt::Display>>) -> String {
    v.iter()
        .map(|x| x.to_string())
        .collect::<Vec<_>>()
        .join(",") // heterogenous — dyn is the only option
}
```

Trait objects can also *upcast* (1.86): `&dyn Sub` → `&dyn Super` when `Sub: Super` — see `trait-upcasting`.

## Object safety — the gate

`dyn Trait` requires: no `Self` in args/returns without `Self: Sized`, no generics on methods, no `const`/assoc types used in the signature position, no `static` methods... the compiler lists them. `#[diagnostic]` errors explain precisely.

## Gotchas

- `impl Trait` in **arg position** is sugar for a type param (`fn f(x: impl T)` ≡ `fn f<X: T>(x: X)`) — turbofishable.
- `impl Trait` in **return position** hides the concrete type but is still monomorphized — it's not "dynamic".
- `Box<dyn Trait>` adds an indirection + vtable — for a single type it's pure overhead; `impl Trait`/generic is faster AND simpler.
- `dyn Trait` methods can't be `const`/`async` (as of 1.100 — `async fn` in traits is object-safe only via `-> Pin<Box<dyn Future>>` patterns).
- `enum_dispatch`-style crates macro the enum+match boilerplate — worth it for closed-but-broad trait sets.
- `&dyn Trait` is fat (data + vtable ptr) — `Box<dyn Trait>`/`Arc<dyn Trait>` the same; `*const dyn Trait` keeps both halves.

## Fallback for older Rust (< 1.86)

Only trait-object upcasting is version-gated (see `trait-upcasting`) — pre-1.86, hand-write an `as_super()`/`fn upcast(&self) -> &dyn Super` method. The generics-vs-dyn tradeoff itself is versionless.
