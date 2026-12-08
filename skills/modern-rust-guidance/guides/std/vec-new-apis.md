---
id: vec-new-apis
title: "Vec::from_fn / from_parts / push_mut — new Vec & deque APIs (1.95–1.100)"
since: "1.100"
edition: any
keywords: [Vec::from_fn, Vec::from_parts, push_mut, insert_mut, push_front_mut, push_back_mut, VecDeque, LinkedList, array::from_fn, retain_back, extract_if, ExtractIf, Vec::pop_if, VecDeque::pop_front_if, VecDeque::pop_back_if, vec::len, vec::capacity, vec::as_ptr, vec::as_mut_ptr, vec::as_slice, vec::as_mut_slice, into_parts, into_raw_parts, into_non_null, from_non_null]
supersedes: [collect() from (0..n).map, push-then-index for mutation]
legacy-patterns: [".collect::<Vec<_>>()", "v.push(x); v.last_mut()"]
category: std
status: curated
---

# Recent `Vec`/`VecDeque` additions (1.95–1.100)

## `Vec::from_fn(len, f)` — 1.100

```rust
fn squares() -> Vec<usize> {
    Vec::from_fn(5, |i| i * i) // [0,1,4,9,16]
}
```

The `Vec` counterpart of `array::from_fn` (1.63): `(0..n).map(f).collect()` without the intermediate iterator.

## `push_mut` / `insert_mut` — 1.95: returns `&mut` to the new element

```rust
fn mutate() -> Vec<u32> {
    let mut v: Vec<u32> = Vec::new();
    *v.push_mut(7) += 1; // v == [8]
    v.insert_mut(0, 0);
    v
}
```

`VecDeque::push_front_mut`/`push_back_mut`/`insert_mut`, `LinkedList` equivalents, and `VecDeque::retain_back` (1.99) joined too. Earlier entries worth knowing: `Vec::extract_if` (1.87 — drain-filter, like `HashMap::extract_if`), `Vec::pop_if` (1.86), `VecDeque::pop_front_if`/`pop_back_if` (1.93), and const-promoted `Vec::len`/`capacity`/`as_ptr`/`as_mut_ptr` (1.87) usable in const contexts.

## `Vec::from_parts` / `Box::from_non_null` — 1.99: safe-ish reconstruction

```rust
use std::ptr::NonNull;

fn rebuild(buf: Vec<u8>) -> Vec<u8> {
    let mut m = std::mem::ManuallyDrop::new(buf);
    // SAFETY: parts came from the same Vec, split honestly.
    unsafe {
        Vec::from_parts(NonNull::new_unchecked(m.as_mut_ptr()), m.len(), m.capacity())
    }
}
```

`from_parts` still `unsafe` (you vouch for the invariants) but packages the `from_raw_parts` footguns into a `NonNull`-typed API.

## Legacy pattern to avoid

```rust,ignore
let v: Vec<_> = (0..5).map(|i| i * i).collect(); // fine, but from_fn is direct
v.push(x);
let e = v.last_mut().unwrap(); // push_mut returns it
```

## Fallback

- `from_fn` → `(0..n).map(f).collect()`.
- `push_mut` → `push` then `last_mut().unwrap()`.
- `from_parts` → `Vec::from_raw_parts` (same requirements).

## Gotchas

- `Vec::from_fn` takes `(len, f)` — length **first**; `f` is `FnMut(usize) -> T` called `0..len`.
- `push_mut` mutates in place — if the returned `&mut` isn't used, it still pushed the value you passed.
- `from_parts(ptr, len, cap)` invariants equal `from_raw_parts`: allocated, T-aligned, `len <= cap`, initialized `len`. Forgetting `ManuallyDrop` on the donor = double-free.
- `retain_back` walks the back for early-exit-friendly filtering — `retain` keeps the front-biased traversal.
