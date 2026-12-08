---
id: marker-traits
title: "Send / Sync / Unpin / Copy / Clone / Sized / PhantomData — the auto-trait map"
since: "1.85"
edition: any
keywords: [Send, Sync, Unpin, Copy, Clone, Sized, PhantomData, auto traits, marker traits, ?Sized, do_not_recommend, diagnostic]
supersedes: [unsafe impl Send/Sync to silence errors]
legacy-patterns: ["unsafe impl Send for", "unsafe impl Sync for", "PhantomData<T>"]
category: lang
status: curated
---

# Auto & marker traits

## The map

| Trait | Means | Auto? |
|---|---|---|
| `Send` | movable across threads | auto (opt-out via `!Send`) |
| `Sync` | `&T` shareable across threads | auto |
| `Unpin` | moveable after `Pin` (most types) | auto |
| `Copy` | bitwise-copyable, implicit copy | opt-in + `Clone` required |
| `Clone` | explicit `.clone()` | opt-in (derive-able) |
| `Sized` | known size at compile time | default — `?Sized` to relax |
| `PhantomData<T>` | "pretend I own/borrow T" marker | manual, zero-size |

## The rules that matter

- `&T: Send` iff `T: Sync` — sharing a reference across threads needs `Sync`.
- `Rc`/`RefCell`/`UnsafeCell`-ish types are `!Sync`; `Rc` is `!Send` too (`Cell`/`RefCell` are `Send` when `T: Send`, but `!Sync` — cell state can't be shared).
- `PhantomData<T>` is not a variance guess or a way to silence compiler errors — choose the ownership/borrowing shape deliberately.
- `PhantomData<T>` controls variance/drop-check/auto-traits: `PhantomData<T>` = owns `T` (covariant, `Send`/`Sync` inherited); `PhantomData<&'a T>` = borrows `T` for `'a`; `PhantomData<fn() -> T>` = contravariant-and-`Send/Sync`-free pattern for raw pointers.

```rust
use std::marker::PhantomData;

struct Handle<T> {
    ptr: *mut u8,       // raw ptr: !Send + !Sync + no drop-check
    _owned: PhantomData<T>, // claims ownership of T: gets Send/Sync IF T has them
}

unsafe impl<T: Send> Send for Handle<T> {}
unsafe impl<T: Sync> Sync for Handle<T> {}
```

## Gotchas

- **`unsafe impl Send/Sync` is a proof obligation** — only for raw-pointer/FFI types where YOU guarantee exclusivity/sharing; never to silence a legit error (`Rc` can't be made `Send` — it's `!Send` for a reason).
- `Copy` requires `Clone` — and "cheap to copy" is the contract (`Copy` on `Vec<u8>` is impossible: owns data).
- `Unpin` is auto for almost everything — `!Unpin` mostly means generators/`self`-referential `Pin<P>` constructions.
- `Sized` is a default bound — `fn f<T: ?Sized>(x: &T)` accepts slices/`dyn`/unsized; `T: Sized` params are the norm.
- `Drop` on a type with `PhantomData<T>` changes drop-check behavior (`#[may_dangle]`-adjacent semantics) — PhantomData is how you claim drop ownership for dropck.
- `PhantomPinned` (1.33) marks self-referential structs `!Unpin`.
- `auto trait` definitions (`auto trait Foo`) are nightly-only — the auto traits you get are std's fixed set.
- Library authors: `#[diagnostic::do_not_recommend]` on an impl (1.78) keeps it out of trait-resolution error suggestions — use it for impls that exist for completeness, not for users to call through.

## Fallback

Each trait's stabilization version labels its availability — below the label the trait simply doesn't exist to `impl`/`derive`/`auto`-leak; there is no degraded form, only older code that predates the marker.
