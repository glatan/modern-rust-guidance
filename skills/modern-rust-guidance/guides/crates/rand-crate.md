---
id: rand-crate
title: "rand 0.9: rng() / random_range — the API renamed"
since: "1.0"
edition: any
keywords: [rand, rng, thread_rng, random_range, gen_range, random, Rng, distr, Alphanumeric]
supersedes: [thread_rng(), gen_range(), rand::random for all sampling]
legacy-patterns: ["thread_rng()", "gen_range(", "rand::distributions::", "SliceRandom::choose"]
category: crates
status: curated
---

# `rand` 0.9 — the renamed API

## When this applies

Training data teaches `thread_rng().gen_range(..)` — **renamed in rand 0.9** (2025-01). Old names still compile as `#[deprecated]` (warnings, not errors) — upgrade is soft, but new code should use the new names. This is one of the biggest name-rot cases in the ecosystem.

## Modern pattern

```toml
[dependencies]
rand = "0.9"
```

```rust,ignore
use rand::prelude::*;

let mut rng = rand::rng();          // was: rand::thread_rng()
let n: u32 = rng.random_range(1..=100); // was: gen_range(1..=100)
let b: bool = rng.random();         // was: gen() for values
let shuffled = {
    let mut v = vec![1, 2, 3];
    v.shuffle(&mut rng);            // shuffle stays on SliceRandom
    v
};
```

## Renames (0.8 → 0.9)

| Old | New |
|---|---|
| `rand::thread_rng()` | `rand::rng()` |
| `rng.gen::<T>()` / `gen_range()` | `rng.random()` / `rng.random_range()` |
| `rand::distributions` | `rand::distr` |
| `distributions::Standard` | `distr::StandardUniform` |
| `distributions::Alphanumeric` | `distr::Alphanumeric` |
| `seq::SliceRandom::choose` | `IndexedRandom::choose` / `IteratorRandom` on iterators |

`rand::random()` free function and `SmallRng`/`StdRng::from_seed` unchanged-ish; `SeedableRng` API same shape.

## Legacy pattern to avoid

```rust,ignore
let mut rng = rand::thread_rng(); // compiles but deprecated on 0.9
let x = rng.gen_range(0..10);     // deprecated → random_range()
```

## Gotchas

- `rand::rng()` is still thread-local `ThreadRng` underneath — `CryptoRng + RngCore`, fine for most uses; `StdRng`/`SmallRng` for seedable/perf.
- `random_range` takes a `Range`/`RangeInclusive` — `0..10` or `0..=9`, never a plain `(lo, hi)`.
- `IndexedRandom` for slices (`choose`/`choose_multiple`); `IteratorRandom` for iterators — the trait split is the subtle API change.
- `no_std`: `rand` with `default-features = false` + `small_rng` — `rand_core` traits are `no_std`-native.
- Seeded reproducibility: `StdRng::seed_from_u64(n)` / `SmallRng::seed_from_u64` — `rand::SeedableRng` import needed.
- Non-uniform sampling: `rand::distr` covers uniform + `weighted::WeightedIndex` + `Bernoulli`; the `rand_distr` crate is only needed for `Normal`/`LogNormal`/`Exp`-family distributions.
