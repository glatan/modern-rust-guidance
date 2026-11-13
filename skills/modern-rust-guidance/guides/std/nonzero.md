---
id: nonzero
title: "NonZero<T> — niche optimization + the grown-up API"
since: "1.97"
edition: any
keywords: [NonZero, NonZeroU32, niche optimization, Option<NonZero>, new_unchecked, bit_width, FromStr, from_str_radix]
supersedes: [u32+assert_ne!(0), sentinel 0/MAX values]
legacy-patterns: ["if x == 0", "x.checked_sub(1).map(", "Option<NonZero"]
category: std
status: curated
---

# `NonZero<{integer}>`

## When this applies

Domain "can't be zero" at the type level — IDs, counts, denominators — and free `Option` size (`Option<NonZeroU32>` == 4 bytes, niche optimization).

## Modern pattern

```rust
use std::num::NonZeroU32;

fn workers(n: u32) -> Option<NonZeroU32> {
    NonZeroU32::new(n) // None if 0 — validation at the boundary
}

fn use_nz(n: NonZeroU32) -> u32 {
    n.get() // back to plain integer
}

fn parse(s: &str) -> Option<NonZeroU32> {
    s.parse().ok() // FromStr — errors on "0"
}
```

1.96+: `NonZero` ranges iterate — `nz(1)..=nz(3)`. 1.97: `nz.bit_width()`. 1.98: `NonZeroU32::from_str_radix(s, 16)`.

## Legacy pattern to avoid

```rust,ignore
fn workers(n: u32) -> u32 {
    assert_ne!(n, 0); // runtime assert on a type-level fact
    n
}
```

## Fallback

`NonZero::new(x).context("must be nonzero")?` works on any era — the API surface has been stable since 1.28–1.34; only the extras (ranges, bit_width, radix parse) are new.

## Gotchas

- `NonZeroU32::new(0)` → `None`, not panic — `new_unchecked(0)` is instant UB (niche).
- `Option<NonZero>` niche optimization works through `transmute`-level layout — it's a documented guarantee, rely on it.
- `NonZero` isn't `Default`/`Zeroable` — `bytemuck`/`zerocopy` need their `NonZero` impls, and `mem::zeroed()` on a struct containing `NonZero` is UB.
- `get()` is free but noisy in arithmetic — `nz.get() * 2` vs staying `NonZero` (`nz.checked_mul`?) — arithmetic stays on the inner type; `NonZero` offers `checked_*`/`saturating_*` returning `Option<NonZero>`/`NonZero`.
- `FromStr`/`from_str_radix` reject `"0"` — a free validation; `NonZeroI32::new(-1)` is fine (any nonzero value).
