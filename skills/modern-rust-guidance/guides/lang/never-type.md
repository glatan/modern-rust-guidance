---
id: never-type
title: "The never type `!` is stable (and Infallible is now an alias)"
since: "1.100"
edition: any
keywords: [never type, !, diverging, uninhabited, Infallible, AsMut, Result]
supersedes: [custom Never enums, Infallible workarounds]
legacy-patterns: ["enum Never {}", "Infallible>"]
category: lang
status: curated
---

# The never type `!`

## When this applies

Writing `!` in **any type position** — generics, struct fields, trait bounds, casts — and relying on the never-to-any coercion. `-> !` return types were already stable; 1.100 makes `!` a first-class type everywhere.

## Modern pattern

```rust
// Infallible results are now honest types.
fn parse_config(text: &str) -> Result<String, !> {
    Ok(text.to_uppercase())
}

fn unwrap_infallible<T>(res: Result<T, !>) -> T {
    let Ok(v) = res; // irrefutable — the Err(!) variant can't exist
    v
}
```

```rust
// Diverging arms coerce without helper types.
fn size(o: Option<u32>) -> u32 {
    let v: u32 = match o {
        Some(v) => v,
        None => return 0, // `return` has type `!`, coerces to u32
    };
    v
}
```

`std::convert::Infallible` is now an **alias for `!`** — every API written against `Infallible` accepts `!` transparently and vice versa.

## Legacy pattern to avoid

```rust
// Custom uninhabited stand-ins: gone.
enum Never {}

fn bad() -> Result<u32, Never> { Ok(1) } // use Result<u32, !>
```

## Fallback for older Rust (< 1.100)

`std::convert::Infallible` in signatures; custom `enum Never {}` only if the codebase predates `Infallible` (1.34). Expression-level coercion (`match`/`return` diverging arms) has always worked.

## Gotchas

- **Edition-independent, but a breaking edge exists**: never-type fallback changed from `()` to `!` in pre-2024 editions too (matching 2024). Rare old code ignoring `Result<_, E>`-like generic returns can break — update the dependency, don't patch around it.
- `match` on a `!`-typed value needs no arms: `match x {}`.
- More code is now *detectably unreachable* — expect new `unreachable_code` warnings after upgrading; they're real findings, not noise.
- `!` in a struct field makes the struct uninhabited — intentional for marker/impossible-state designs.
