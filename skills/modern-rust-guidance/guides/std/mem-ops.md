---
id: mem-ops
title: "mem::take / replace / swap / forget / ManuallyDrop — ownership moves that aren't moves"
since: "1.77"
edition: any
keywords: [mem::take, mem::replace, mem::swap, mem::forget, ManuallyDrop, mem::drop, mem::discriminant, size_of_val, align_of_val, ptr::swap, fn_addr_eq, offset_of]
supersedes: [ptr::read/write for moves, Option::take().unwrap() chains]
legacy-patterns: ["ptr::read(&", "self.x = Default::default()", "Option::take().unwrap()"]
category: std
status: curated
---

# `std::mem` operations

## When this applies

Moving a value out of a place you can only borrow — the reason `mem` exists.

## The set

```rust
fn ops(v: &mut Vec<u32>, opt: &mut Option<String>, a: &mut u32, b: &mut u32) {
    let old_v: Vec<u32> = std::mem::take(v); // leaves Default, needs T: Default
    let _ = std::mem::replace(v, old_v); // leaves your replacement, returns old
    std::mem::swap(a, b); // two &mut, no temporaries
    let _inner = opt.take(); // Option::take — mem::take(&mut *opt)
}
```

`mem::forget(x)` (leak, no drop — `ManuallyDrop` is the less-destructive cousin), `mem::discriminant` (enum-tag compare), `mem::offset_of!` (1.77 — field byte offset without a reference).

```rust
use std::mem::ManuallyDrop;

fn peek(v: Vec<u8>) -> usize {
    let m = ManuallyDrop::new(v);
    let len = m.len();
    // `m` never drops — reclaim with ManuallyDrop::into_inner(m)
    len
}
```

## Legacy pattern to avoid

```rust,ignore
let old_v = unsafe { std::ptr::read(v) }; // leaves a bitwise duplicate — UB on drop
*v = Vec::new(); // works, but `mem::take` states intent + needs Default visible
```

## Fallback

`replace`/`swap`/`forget` are Rust 1.0-era; `take` (1.40) is `replace(&mut x, T::default())` spelled short. `offset_of!` needs 1.77 → before: `memoffset`/`offset_of` crates or field-address math.

## Gotchas

- `mem::take` **requires `T: Default`** — for non-Default types use `replace(v, specific_value)`.
- `Option::take`/`Result` have their own `take` — reach for the method, not `mem::take(&mut opt)`.
- `mem::drop(x)` on a `Copy` type is a no-op — the `dropping_copy_types` lint (extended in 1.100) catches it; `DropGuard` (1.100) is the RAII answer for scoped cleanup.
- `ManuallyDrop` isn't "forget-lite": you own the responsibility — `into_inner` it back or `ManuallyDrop::drop` exactly once.
- `mem::offset_of!(Type, field.nested)` — returns `usize`, works on `repr(Rust)` (order isn't guaranteed; the offset is real but layout may change between compilations).
