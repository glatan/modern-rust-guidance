---
id: const-generics
title: "Const generics: [T; N] parameters done right"
since: "1.51"
edition: any
keywords: [const generics, const N, array, generic array, min_const_generics, generic_arg_infer, inferred const]
supersedes: [generic-array crate, typenum, one impl per size]
legacy-patterns: ["generic_array", "typenum", "impl Trait for [T; 1]"]
category: lang
status: curated
---

# Const generics

## When this applies

Functions/types generic over array size or any `usize`/`bool`/`char`/integer constant. The days of `typenum`/`generic-array` and per-size impl lists are over.

## Modern pattern

```rust
fn first<T, const N: usize>(a: &[T; N]) -> Option<&T> {
    a.first()
}

struct Ring<T, const CAP: usize> {
    buf: [T; CAP],
    len: usize,
}

impl<T: Default + Copy, const CAP: usize> Ring<T, CAP> {
    fn new() -> Self {
        Self {
            buf: [T::default(); CAP],
            len: 0,
        }
    }
}
```

Associated consts join in: `struct P<T: Port, const N: usize>` — and generic traits: `impl<const N: usize> From<[u8; N]> for Bytes`.

## Legacy pattern to avoid

```rust,ignore
use generic_array::{ArrayLength, GenericArray}; // pre-1.51 workaround
struct Fixed<T, N: ArrayLength<T>> { buf: GenericArray<T, N> }
```

## Fallback for older Rust (< 1.51)

`generic-array` + `typenum`, or concrete-size wrappers.

## Gotchas

- Only `bool`, `char`, integers (incl. `u8`/`usize`…), and `#[derive(PartialEq, Eq)]` unit structs work as const params — **no floats, no `&'static str`, no user structs** in stable.
- Param-dependent expressions (`[T; N + 1]`, `{ N * 2 }`) are `generic_const_exprs` — **still unstable**. Work around with `where [(); N + 1]:` tricks or restructure.
- `min_const_generics` lets you use `N` inside the type (`[T; N]`); expressions that only *mention* generics in argument position (`Foo::<{ N }>`) also work since `generic_const_params`… no — anonymous `const { N }` can't see generics at all (see `inline-const`). Keep `N` uses to positions the type system already allowed.
- Ordering with lifetimes/types: `fn f<'a, T, const N: usize>` — const params come **last** (error E0770 otherwise… actually they just must follow type params; mix order is `lifetimes, types, consts`).
- Defaults: `struct S<const N: usize = 4>` is allowed (1.59+). `_` inference in const position (`Foo::<{ _ }>`/`foo::<{ _ }>()`) stabilized 1.89 (`generic_arg_infer`) — use it when the literal is obvious from context.
