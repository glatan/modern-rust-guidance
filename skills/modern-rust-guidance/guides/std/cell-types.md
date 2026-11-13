---
id: cell-types
title: "Cell / RefCell / OnceCell — interior mutability on one thread"
since: "1.80"
edition: any
keywords: [Cell, RefCell, OnceCell, LazyCell, interior mutability, UnsafeCell, borrow_mut, try_borrow]
supersedes: [Rc<RefCell> for everything, unsafe mut aliasing]
legacy-patterns: ["Rc<RefCell<", "borrow_mut().unwrap()", "unsafe { &mut *(", "RefCell::new"]
category: std
status: curated
---

# Single-threaded interior mutability

## When this applies

Mutation through a shared (`&`) reference — but only where `Send`/`Sync` isn't needed. Cross-thread versions: `Mutex`/`RwLock`/`OnceLock`/`LazyLock`.

## Pick by shape

| Type | Holds | Access |
|---|---|---|
| `Cell<T>` | `Copy`-able values (ints, bools, `Option<&T>`) | `get`/`set`/`replace` — no references inside |
| `RefCell<T>` | any `T` | `borrow()`/`borrow_mut()` — runtime borrow checks, **panics** on violation |
| `OnceCell<T>` | write-once | `set`/`get`/`get_or_init` (1.70) |
| `LazyCell<T, F>` | init-on-first-use | `LazyCell::new(|| ...)`, `*lazy` derefs (1.80) |
| `UnsafeCell<T>` | the primitive underneath | `unsafe` — don't use directly unless building abstractions |

## Modern pattern

```rust
use std::cell::{Cell, RefCell, OnceCell, LazyCell};

struct Stats {
    hits: Cell<u32>,                    // cheap counter, Copy
    cache: RefCell<std::collections::HashMap<String, u32>>, // guarded borrow
    expensive: OnceCell<Vec<u8>>,       // compute once
    lazy_regex: LazyCell<String>,       // on first deref
}

fn bump(s: &Stats) {
    s.hits.set(s.hits.get() + 1);
    let _ = s.cache.try_borrow_mut().map(|mut c| c.insert("k".into(), 1));
    let _ = s.expensive.get_or_init(|| vec![1, 2, 3]);
}
```

## Legacy pattern to avoid

```rust,ignore
unsafe { &mut *(self.field.get() as *mut _) } // RefCell does this safely
Rc<RefCell<T>> // when a plain field or &mut restructure would do — ask first
```

## Fallback

`once_cell::sync`/`unsync` crate for `< 1.70`; everything else is ancient std.

## Gotchas

- **`RefCell` panics are runtime bugs**: `borrow_mut` while a `borrow` lives → panic. `try_borrow*` returns `Result`; `RefCell::replace`/`take` sidestep borrows.
- Holding a `Ref`/`RefMut` across an `await`/`.borrow()` call chain is the classic panic generator — scope them tightly, or use `RefCell::take`/`with` patterns.
- `Cell` is `Copy`-values only — `Cell<Vec<T>>` can `take`/`replace` whole contents but can't hand out `&mut` parts.
- `OnceCell::set` fails if already set (`Result`); `get_or_try_init` for fallible init is still **unstable** as of 1.100 — hand-roll with `get_or_init` + inner `Result`.
- `LazyCell` isn't `Sync`-able — for shared lazy values see `lazy-init` (`OnceLock`/`LazyLock` are the `Sync` pair).
- `UnsafeCell::replace`/`as_ref_unchecked`/`as_mut_unchecked` landed 1.100 — the only legal way to get `&mut`/`&` from `&UnsafeCell` — `Cell`/`RefCell`/`Mutex` are all `UnsafeCell` inside.
