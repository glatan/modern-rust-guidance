---
id: smart-ptr-map
title: "Box::map / Rc::map / Arc::map / Box::take — transform the contents"
since: "1.100"
edition: any
keywords: [Arc::map, Rc::map, Box::map, Box::take, new_zeroed, new_zeroed_slice, transform, smart pointer, Box::into_non_null, Box::into_raw, Box::leak]
supersedes: [Arc::new(transform(&*arc)), Box::new(f(*boxed))]
legacy-patterns: ["Rc::new(f(&*rc))", "Box::new(transform(*boxed))"]
category: std
status: curated
---

# `Box::map` / `Rc::map` / `Arc::map` (1.100)

## When this applies

`Option::map`-style transformation of a smart pointer's contents into a **new owned value** — not a projection into the existing allocation.

```rust
use std::sync::Arc;

struct Conn { config: String, pool: Vec<u8> }

fn len_of(conn: Arc<Conn>) -> Arc<usize> {
    Arc::map(conn, |c| c.config.len()) // closure sees &Conn, returns usize
}
```

```rust
fn boxed_len(b: Box<String>) -> Box<usize> {
    Box::map(b, |s| s.len()) // Box: closure CONSUMES the String (T, not &T)
}
```

```rust
use std::rc::Rc;

fn rc_len(s: Rc<String>) -> Rc<usize> {
    Rc::map(s, |s| s.len())
}
```

`Rc`/`Arc` pass `&T` (the original stays shared, a fresh `Rc<U>`/`Arc<U>` is allocated); `Box` passes `T` by value.

## Also new: `Box::take` — move the value out, keep the allocation

```rust
use std::mem::MaybeUninit;

fn recycle(b: Box<u32>) -> (u32, Box<MaybeUninit<u32>>) {
    Box::take(b) // (value, reusable allocation)
}
```

`Box::new_zeroed()`/`Rc::new_zeroed()` (1.92) allocate pre-zeroed memory — pair with `assume_init` for FFI buffers and large POD structs where zero is a valid bit pattern.

For intentionally unmanaged memory, prefer `Box::into_non_null` (1.99) or `Box::into_raw` over `Box::leak` when the allocation may later be reclaimed. Since 1.99 the std docs explicitly recommend **against** round-trip unleaking after `leak`; reserve `leak` for memory that lives for the rest of the program.

## Legacy pattern to avoid

```rust,ignore
let len: Arc<usize> = Arc::new(conn.config.len()); // fine — but map() is the direct form
let b2 = Box::new(b.len()); // Box::map says it in one step
```

## Fallback for older Rust (< 1.100)

Exactly those: `Arc::new(f(&arc))`, `Box::new(f(*b))`, or `*b` to move the value out (`Box::into_inner` is still unstable — deref-move does it).

## Gotchas

- **Not a borrow-projection**: `|c| &c.field` can't work — the source pointer is consumed inside `map`; the closure must return an owned `U`. For "share a field, keep parent alive via refcount", there is **no std API** — keep `Arc<Conn>` and write `conn.config`, or restructure (`Arc<String>` field inside `Conn`).
- `Box::map` consumes `T` — for `T: Clone` fields you don't want moved, deref and map manually.
- `Box::take` returns `Box<MaybeUninit<T>>` — the allocation lives on; it's for allocation recycling, not for "optional box" patterns.
- `Rc::map`/`Arc::map` allocate a new pointer — the original `Rc<T>` is consumed but the refcount decrement may free it (drop order: new alloc happens before old drop).
