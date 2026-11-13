---
id: cow
title: "Cow<'_, T> — borrow-or-own for string/path/slice return types"
since: "1.56"
edition: any
keywords: [Cow, borrow, clone-on-write, String, str, Path, lifetime]
supersedes: [to_owned() unconditional clones in return position]
legacy-patterns: ["to_string() // always-alloc returns", "fn f() -> String // borrowed input!", "std::borrow::Cow::Borrowed("]
category: std
status: curated
---

# `std::borrow::Cow`

## When this applies

Functions that *usually* return their input borrowed but sometimes produce an owned variant — normalization, escaping, path rewriting.

## Modern pattern

```rust
use std::borrow::Cow;

fn normalize(s: &str) -> Cow<'_, str> {
    if s.contains(' ') {
        Cow::Owned(s.replace(' ', "_"))
    } else {
        Cow::Borrowed(s) // zero-cost passthrough
    }
}

fn use_cow(s: &str) -> usize {
    let n = normalize(s);
    n.len() // Cow derefs to str — read-only usage is transparent
}
```

`Cow::to_mut()` clones on first write (the actual COW); `Cow<str>`/`Cow<[T]>`/`Cow<Path>`/`Cow<OsStr>`/`Cow<CStr>` are the usual inhabitants.

## Legacy pattern to avoid

```rust,ignore
fn normalize(s: &str) -> String { // always allocates — even when input was fine
    s.replace(' ', "_")
}
```

## Fallback

`Cow` is ancient (`std::borrow::Cow` since 1.0-era; `From`/`Deref` conveniences accumulated). The `since` above marks `Cow::to_mut`-era API maturity — nothing here is new.

## Gotchas

- `Cow<'a, B>` requires `B: ToOwned + ?Sized` — `Cow<str>` ↔ `String`, `Cow<[T]>` ↔ `Vec<T>`, `Cow<Path>` ↔ `PathBuf`. No `Cow<Vec<T>>` — that's not how the pair works.
- The lifetime ties to the **borrowed input**, not to `self` — `fn f<'a>(s: &'a str) -> Cow<'a, str>` is the honest signature (elided `'_` works too).
- `Cow` doesn't implement `DerefMut` — `to_mut()` is the only write path (first call allocates if borrowed).
- `Owned` values from `Cow::into_owned` move out; `Cow` itself is `Clone` only if `B::Owned: Clone`.
- Serialization: `Cow<str>` round-trips through `String` in serde — don't expect `Cow` to survive a round trip as "borrowed".
- `Cow::Borrowed` vs `&T` params: use `Cow` when the function *might* need ownership — for pure readers `&T` stays simpler.
