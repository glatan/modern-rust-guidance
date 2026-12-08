---
id: range-module
title: "std::range — Copy, non-iterator range types"
since: "1.96"
edition: any
keywords: [range, std::range, Range, RangeInclusive, RangeFrom, RangeToInclusive, range::legacy, Copy range, iterator, core::range::RangeFromIter, core::range::RangeIter, core::range::RangeInclusiveIter, core::range::RangeToInclusiveIter]
supersedes: [storing ops::Range fields, custom RangePair structs]
legacy-patterns: ["std::ops::Range", "core::ops::RangeInclusive"]
category: std
status: curated
---

# `std::range` module

## When this applies

You need a range as a **value** — stored in a struct, returned, copied freely — not as an iterator. The `a..b` literal produces `ops::Range`, which *is* an `Iterator` (consumed on use, not `Copy`). `std::range` provides separate value types.

```rust
use std::range::Range;

#[derive(Clone, Copy)]
struct Span {
    rows: Range<usize>, // Copy — no clone() ceremony, no lifetimes
}

fn expanded(r: Range<i32>) -> Vec<i32> {
    let first: Vec<i32> = r.into_iter().collect();
    let second: Vec<i32> = r.into_iter().collect(); // still usable: Copy
    assert_eq!(first, second);
    first
}
```

Types: `Range`, `RangeInclusive`, `RangeFrom`, `RangeTo`, `RangeToInclusive`, `RangeFull` (`std::range` / `core::range`, iterators at `*Iter`). `RangeInclusive` alone arrived in 1.95; `Range`/`RangeFrom`/`RangeToInclusive` in 1.96; `RangeTo`/`RangeFull` re-exports and `range::legacy` arrived in 1.98. Build via `Range::from(0..5)` / `RangeInclusive::from(1..=3)` — there is no `::new`.

## Legacy pattern to avoid

```rust
struct Old {
    rows: std::ops::Range<usize>, // an Iterator: no Copy, partially consumed state leaks in
}
```

## Fallback for older Rust (< 1.96)

Store `(start, end)` pairs, or keep `ops::Range` and accept its non-`Copy` iterator semantics.

## Gotchas

- **`std::range::Range` is NOT an iterator** — call `.into_iter()` (it's `IntoIterator` → `RangeIter`); `ops::Range` *is* one. `for x in r` works either way.
- `RangeInclusive::from(a..=b)` — iteration handles the `exhausted` flag internally (no more `Option<RangeInclusive>` weirdness).
- `NonZero` endpoints work: `NonZeroU32::new(1).unwrap()..=NonZeroU32::new(3).unwrap()` iterates (1.96).
- `std::range::legacy` (1.98) re-exports the `ops` types for name collisions.
- Choosing between them: params you consume once → `ops::Range`/impl `RangeBounds`; data you keep → `std::range::*`.
