---
id: type-name-any
title: "type_name / TypeId / Any + #[track_caller] — reflection-light toolkit"
since: "1.83"
edition: any
keywords: [type_name, TypeId, Any, downcast_ref, track_caller, Location::caller, std::any]
supersedes: [manual Debug wrappers for type names, panic-location guesswork]
legacy-patterns: ["type_name_of_val", "panic!(\"at \")", "core::any::type_name::<"]
category: std
status: curated
---

# `std::any` + `#[track_caller]`

## When this applies

Runtime type names for logging/debug, heterogenous maps (`TypeId` keys), and assert-style helpers that must report the *caller's* location.

## Modern pattern

```rust
use std::any::{type_name, Any, TypeId};

fn names() -> (&'static str, TypeId) {
    (type_name::<Vec<u8>>(), TypeId::of::<Vec<u8>>()) // const-stable
}

fn downcast(b: &dyn Any) -> Option<&u32> {
    b.downcast_ref::<u32>() // or downcast_mut, Box<dyn Any>::downcast
}

#[track_caller]
fn check(cond: bool, msg: &str) {
    if !cond {
        panic!("check failed: {msg}"); // reports CALLER's file:line
    }
}

fn locate() -> &'static std::panic::Location<'static> {
    std::panic::Location::caller() // where locate() was invoked
}
```

`type_name_of_val(&x)` (1.76) when you have a value not a type.

## Legacy pattern to avoid

```rust,ignore
fn check(cond: bool, msg: &str) { // no #[track_caller]
    if !cond { panic!("check failed: {msg}") } // location = inside check(), useless
}
eprintln!("{}", std::any::type_name::<T>()); // this part was always fine
```

## Fallback

All ancient except `type_name_of_val` (1.76 → use `type_name::<T>()` or `mem::discriminant` cousins) and `const TypeId::of` (1.83 → runtime calls before).

## Gotchas

- `type_name` output is **not a stable format** — `alloc::vec::Vec<u8>`-style paths, changes between releases; fine for logs, never for serialization/keys.
- `TypeId::of::<T>()` requires `T: 'static` — non-'static types can't be fingerprinted.
- `Any` requires `'static` too — `&'a dyn Any` only holds 'static contents; `downcast_ref` borrows, no lifetime trickery.
- `#[track_caller]` composes — a tracked fn calling a tracked fn preserves the outermost call site; it does nothing across `catch_unwind` boundaries' formatting expectations… it does work through `expect`/`unwrap` (they're tracked — that's why their panics point at your code).
- `Location::caller()` inside a `#[track_caller]` fn = the caller's site; without the attribute it's the literal source position.
