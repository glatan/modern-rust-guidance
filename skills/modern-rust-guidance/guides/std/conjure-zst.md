---
id: conjure-zst
title: "std::mem::conjure_zst — the one true way to conjure ZSTs"
since: "1.100"
edition: any
keywords: [conjure_zst, ZST, zero-sized, unsafe, transmute, MaybeUninit]
supersedes: [transmute(()), MaybeUninit::assume_init for ZSTs]
legacy-patterns: ["transmute(())", "assume_init() // for ZST", "zeroed() // for ZST"]
category: std
status: curated
---

# `std::mem::conjure_zst`

## When this applies

`unsafe` code that must produce a value of a known zero-sized type — token types, capability markers, FFI shims, trait-object plumbing. Previously every author invented their own incantation with different soundness subtleties.

## Modern pattern

```rust
struct Token { _priv: () } // inhabited but not constructible outside

unsafe fn forge() -> Token {
    unsafe { std::mem::conjure_zst() } // the dedicated, auditable way
}
```

One function, one `unsafe` block, greppable: `conjure_zst` is the only blessed way to create a ZST value out of thin air.

## Legacy pattern to avoid

```rust,ignore
// unsafe { std::mem::transmute(()) }              // type-level hack
// unsafe { std::mem::MaybeUninit::uninit().assume_init() } // ZST or not, reads as UB-bait
// unsafe { std::mem::zeroed() }                   // implies "all-zeros is valid"
```

## Fallback for older Rust (< 1.100)

Construct ZSTs through their actual constructors when you have access (`PhantomData`, unit structs in-crate). If you truly must conjure, `MaybeUninit::assume_init` was the least-bad hack — comment it loudly.

## Gotchas

- **`unsafe` for a reason**: APIs rely on ZST tokens being unforgeable (e.g. PyO3's `Python<'py>` GIL token). Conjuring a capability token lets *safe* code violate the invariant it gates — think twice before calling.
- Only for genuinely zero-sized types — misuse on a non-ZST is caught at compile time (the fn is `const` and size-checked).
- Prefer constructors: if the type has `new()`/`Default`/a builder, use it; `conjure_zst` exists for when no legitimate constructor is reachable.
