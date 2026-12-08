---
id: iterator-toolkit
title: "Iterator toolkit: collect::<Result>, partition, fold vs reduce, constructors"
since: "1.51"
edition: any
keywords: [iter::Repeat::last, Iterator, collect, partition, fold, reduce, zip, enumerate, flat_map, try_for_each, iter::from_fn, successors, once_with, chain, next_if_map, next_if_map_mut, Peekable]
supersedes: [for-loops for accumulation, .iter().map().collect() boilerplate]
legacy-patterns: ["for x in &v { out.push(", ".fold(0, |a, b| a + b)", "loop { ... if let Some"]
category: std
status: curated
---

# Iterator toolkit (current state of the art)

## When this applies

The `for`-loop shapes agents still write out — most have a one-method answer.

## The set

```rust
fn toolkit(nums: &[u32], parts: &[&str]) -> (Vec<u32>, Vec<u32>, usize) {
    // fallible collect — FromIterator for Result/Option (1.0)
    let parsed: Result<Vec<u32>, _> = parts.iter().map(|s| s.parse()).collect();
    // split in one pass:
    let (even, odd): (Vec<u32>, Vec<u32>) = nums.iter().copied().partition(|n| n % 2 == 0);
    // fold-with-early-exit:
    let sum = nums.iter().sum::<u32>();
    let prod = nums.iter().copied().reduce(|a, b| a * b); // Option — empty-safe
    // in-order side effects that keep laziness (closure returns Try):
    let _: Result<(), &'static str> = nums
        .iter()
        .try_for_each(|n| {
            println!("{n}");
            if *n > 100 {
                Err("too big") // try_for_each: 1.27 — `?`-friendly early exit
            } else {
                Ok(())
            }
        });
    let _ = (parsed, sum, prod);
    (even, odd, parts.len())
}
```

```rust
fn sources() -> impl Iterator<Item = u32> {
    let mut n = 0;
    std::iter::from_fn(move || {
        n += 1;
        (n < 5).then_some(n) // 1.62 — Option -> iterator
    })
    .chain(std::iter::once_with(|| 99)) // 1.43 — lazy once
    .chain(std::iter::successors(Some(1u32), |x| x.checked_mul(2))) // 1.34
}
```

Also: `zip` (pairing), `chain` — including the free `std::iter::chain(a, b)` (1.91), `enumerate`, `map_while` (1.57), `take_while`, `flat_map`, `find_map`, `scan` (state + yield), `copied`/`cloned` (1.36), `by_ref` (reborrow), `fuse` (post-`None` safety), `peekable`, `position`/`rposition`, `flatten`. `Peekable` gained `next_if_map(f)`/`next_if_map_mut(f)` (1.94) — conditional pop driven by a mapped `Option`.

## Legacy pattern to avoid

```rust,ignore
let mut out = Vec::new();
for s in parts { out.push(s.parse()?); } // collect::<Result<_,_>> IS this
let mut even = vec![]; let mut odd = vec![]; // partition() exists
```

## Gotchas

- `collect()` needs a **type annotation** — `Vec<T>`, `HashMap<K,V>`, `String`, `Result<C,E>`, `Option<C>` all work via `FromIterator`.
- `reduce` returns `Option` (empty input = `None`); `fold` needs an initial value — `fold(0, add)` vs `sum()`/`product()` specials.
- `try_for_each`/`try_fold` exit early on `Err`/`Break` — the `?`-in-loop replacement (`try_reduce` is still unstable).
- `map_while` is **not fused** — after the first `None` its behavior is unspecified; chain `.fuse()` if you keep pulling.
- `flat_map` vs `flatten` — `flat_map(f)` maps-then-flattens in one; `flatten()` on `iter<iter>`/`iter<Option>`/`iter<Result>`.
- `Itertools` still earns its dep for `group_by`, `intersperse`, `tuple_windows`, `chunks`, `cartesian_product` — std doesn't cover those.
- `filter_map` = map+filter; `scan` = fold-with-yield — the two agents forget most.

`iter::Repeat::last`/`count` (1.92) panic rather than looping forever because `repeat` is infinite — bound it with `take(n)` first when a size-like answer is needed.

## Fallback

Per-item labels gate usage. `iter::chain(a, b)` (1.91) → `a.chain(b)`. `Peekable::next_if_map`/`_mut` (1.94) → `next_if`/`next_if_eq`, or `peek()` + `next()` by hand. `Iterator::next_chunk` stays unstable — `take(N).collect::<Vec<_>>().try_into()` or `chunks_exact`/`as_chunks` are the stable covers.
