---
id: cmp-helpers
title: "clamp, total_cmp, min_by/max_by_key — ordering helpers"
since: "1.62"
edition: any
keywords: [clamp, total_cmp, min, max, min_by, max_by_key, Ord, partial_cmp, sort_by, float sort]
supersedes: [manual min/max if-chains, partial_cmp().unwrap() in sorts]
legacy-patterns: ["partial_cmp(&other).unwrap()", "if x < lo { lo } else if", "sort_by(|a,b|"]
category: std
status: curated
---

# Ordering helpers

## When this applies

Bounding values, sorting floats, picking extrema by a key — the patterns agents still expand manually.

## Modern pattern

```rust
fn demos(score: u32, temp: f64, xs: &mut [f64], words: &[&str]) {
    let bounded = score.clamp(0, 100); // panics if min > max — deliberate
    let _ = xs.sort_by(|a, b| a.total_cmp(b)); // NaN-safe float sort (1.62)
    let _ = xs.iter().max_by(|a, b| a.total_cmp(b));
    let shortest = words.iter().min_by_key(|w| w.len());
    let widest = words.iter().max_by(|a, b| a.len().cmp(&b.len()));
    let _ = (bounded, shortest, widest, temp.clamp(0.0, 100.0));
}
```

`Ord::clamp` (1.50) works on any `Ord` — dates, enums, strings. `total_cmp` gives floats a real `Ordering` (IEEE totalOrder: `-NaN < -inf < ... < inf < NaN`).

## Legacy pattern to avoid

```rust,ignore
let bounded = if score < 0 { 0 } else if score > 100 { 100 } else { score };
xs.sort_by(|a, b| a.partial_cmp(b).unwrap()); // panics on NaN — or worse, UB-ish ordering
let max = xs.iter().fold(f64::NEG_INFINITY, |a, b| a.max(*b)); // max_by exists
```

## Fallback

All three predate 1.62 (`clamp` 1.50, `total_cmp` 1.62 — before that: `ordered_float` crate or partial_cmp + NaN policy).

## Gotchas

- `clamp(min, max)` **panics when `min > max`** (and NaN in float bounds) — validate bounds or use `min().max()` if order isn't guaranteed.
- `total_cmp` on `-0.0` vs `0.0` orders them (they're `!=` in totalOrder but `==` in `PartialEq`) — usually desired; document when it matters.
- `min_by_key`/`max_by_key` call the key fn repeatedly — `max_by(|a,b| a.expensive().cmp(&b.expensive()))` is O(n·log n) work either way; `min_by_cached_key` isn't std (itertools).
- Ties: `min_by`/`max_by` return the **last** max / first min? — `Iterator::max_by` returns the last element on ties, `min_by` the first. Rarely matters; stable for sorting is `sort_by` (stable) vs `sort_unstable_by`.
- `Ord` vs `PartialOrd`: implement `Ord` only when the totality holds — floats can't (`total_cmp` is the escape hatch, not `impl Ord for f64`).
