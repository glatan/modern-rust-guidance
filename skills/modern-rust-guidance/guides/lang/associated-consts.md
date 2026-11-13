---
id: associated-consts
title: "Associated constants: i32::MAX, u8::BITS — not ::max_value() or std::u32"
since: "1.43"
edition: any
keywords: [MAX, MIN, BITS, EPSILON, associated constants, primitive constants, deprecated]
supersedes: [std::u32::MAX module paths, ::max_value() functions]
legacy-patterns: ["max_value()", "min_value()", "std::u32::", "std::i32::", "std::f64::"]
category: lang
status: curated
---

# Associated constants on primitives

## When this applies

Numeric bounds (`MAX`, `MIN`), `BITS`, float specials (`EPSILON`, `INFINITY`, `NAN`), and generally the "constants that live on the type" pattern.

## Modern pattern

```rust
fn limits() -> (u8, i32, u32) {
    (u8::MAX, i32::MIN, u8::BITS)
}

fn eps() -> f64 {
    f64::EPSILON
}
```

`INFINITY`, `NEG_INFINITY`, `NAN` live on `f32`/`f64`; `RADIX`, `DIGITS`, `MANTISSA_DIGITS` too. Custom types follow the same convention — put constants on the type (`T::LIMIT`) not in a free module.

## Legacy pattern to avoid

```rust,ignore
use std::u32::MAX;          // std::u32 module: deprecated 1.43, gone in newer editions
let _ = u32::max_value();   // deprecated inherent method
let _ = std::i32::MIN;      // deprecated path form
```

`std::u32`/`std::i32`-style re-export modules and `min_value`/`max_value` methods are all deprecated — old Stack Overflow answers still teach them.

## Fallback for older Rust (< 1.43)

The deprecated forms still compile; prefer the consts even on older toolchains if rust-version allows 1.43+.

## Gotchas

- `T::MAX` consts exist for **all** int primitives — but *not* `char`/`bool` semantics you'd guess: `char::MAX` is `'\u{10FFFF}'`, `bool` has no `MAX`.
- Float consts compare weird by nature: `f64::NAN != f64::NAN` — use `is_nan()`.
- In generic code prefer `T::MAX`-style bounds via `num_traits` or explicit const generics — there is still no `MAX` in std's built-in trait vocabulary (`Bounded` lives in `num-traits`).
- Edition-2015 code using `u32::MAX` still works — the *module* paths are what died, not the consts.
