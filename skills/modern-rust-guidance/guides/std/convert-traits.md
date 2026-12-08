---
id: convert-traits
title: "From/Into/TryFrom vs AsRef vs Borrow — conversion trait map"
since: "1.87"
edition: any
keywords: [From, Into, TryFrom, AsRef, Borrow, Deref, Infallible, identity, conversion]
supersedes: [ad-hoc to_* methods, manual From boilerplate where blanket covers]
legacy-patterns: [".into()", "impl Into<X> for", "to_string()"]
category: std
status: curated
---

# Conversion traits — which to implement, which to consume

## The map

| Trait | Direction | Use when |
|---|---|---|
| `From<T>` | owned → owned, infallible | impl **this** (`Into` is free via blanket) |
| `TryFrom<T>` | owned → owned, fallible | `TryInto`/`TryFrom` free via blanket; `Error = Infallible` for From cases |
| `AsRef<T>` | cheap reference view | generic params: `fn f(x: impl AsRef<Path>)` |
| `Borrow<T>` | same-`Hash`/`Ord` reference | `HashMap<K,V>::get` needs it — impl only if `Hash`/`Eq`/`Ord` agree |
| `Deref`/`DerefMut` | smart-pointer coercion | newtypes and pointers **only** — never for "convenience" |
| `Infallible` | "can't fail" error type | `!`-adjacent; `impl From<Infallible> for E` exists for all `E` |

## Modern pattern

```rust
use std::convert::Infallible;

struct Port(u16);

impl From<u16> for Port {
    fn from(p: u16) -> Self {
        Port(p)
    }
} // Into<Port> for u16 is now automatic — never impl Into directly

impl TryFrom<u32> for Port {
    type Error = &'static str;
    fn try_from(p: u32) -> Result<Self, Self::Error> {
        u16::try_from(p).map(Port).map_err(|_| "port out of range")
    }
}

fn accepts_infallible(e: Infallible) -> ! {
    match e {} // Infallible is an alias for `!` (1.100) — empty match
}
```

Generic consumers: `fn open(p: impl AsRef<Path>)`, `fn len(s: impl AsRef<str>)`.

## Legacy pattern to avoid

```rust,ignore
impl Into<u16> for Port { fn into(self) -> u16 { self.0 } } // impl From instead
fn open(p: &Path) // forces callers to build a Path; AsRef<Path> accepts str/&str/PathBuf
```

## Gotchas

- **`Into` inference**: `foo.into()` with no expected type fails to infer — annotate or use the explicit `Type::from(foo)`. Likewise, `.to_string()` is only the `Display` → `String` conversion, not a general substitute for implementing or calling `From`.
- `From<T> for T` is reflexive (identity) — `String::from(s)` on a `String` is a free no-op, `convert::identity` for the function form.
- `TryFrom` auto-derived from `From` with `Error = Infallible` — `u8::try_from(u8)` compiles and is `Ok`.
- `?` uses `From` to convert errors — that's why `#[from]`-style impls are the currency of error design.
- `AsRef` composes (`AsRef<Path> for PathBuf/String/...`); `Borrow` is stricter (hash-equality contract) — `impl Borrow` wrong = `HashMap::get` silently misses.
- `Deref` abuse (newtype → inner for "free methods") is an anti-pattern — it leaks the inner API; use explicit `as_inner`/`Deref` only for true smart-pointer semantics.

## Fallback for older Rust (< 1.87)

The trait map itself is versionless. `Infallible` as `!` (1.100) → match on `unreachable!()` instead of the empty match; `From<Infallible> for E` exists regardless. Per-item labels gate the rest.
