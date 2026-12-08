---
id: hint-cold-path
title: "hint::cold_path — mark unlikely branches without #[cold] fn tricks"
since: "1.95"
edition: any
keywords: [cold_path, unlikely, branch hint, #[cold], black_box, hint, optimization, hint::select_unpredictable]
supersedes: ["#[cold] fn unlikely() {}", "if x { cold() } idiom"]
legacy-patterns: ["#[cold]", "std::intrinsics::unlikely", "core::intrinsics"]
category: std
status: curated
---

# `std::hint::cold_path`

## When this applies

Telling the optimizer an `if` arm is rare — error paths, OOM handling, panic-adjacent code — so the hot path stays compact. Replaces the `#[cold]` empty-function-call idiom.

## Modern pattern

```rust
fn process(n: u32) -> u32 {
    if n > 1_000_000 {
        std::hint::cold_path(); // this arm is unlikely
        handle_huge(n)
    } else {
        n * 2
    }
}

fn handle_huge(n: u32) -> u32 {
    n / 2
}
```

Sister API: `std::hint::select_unpredictable(cond, a, b)` (1.85) — branchless select for benchmarks; `std::hint::black_box` (1.66) for bench barriers.

## Legacy pattern to avoid

```rust
#[cold]
fn unlikely_path() {}

fn process_old(n: u32) -> u32 {
    if n > 1_000_000 {
        unlikely_path(); // indirect: the call itself is the hint
        handle_huge_old(n)
    } else {
        n * 2
    }
}

fn handle_huge_old(n: u32) -> u32 {
    n / 2
}
```

Works, but leaks a call boundary and relies on the optimizer reading `#[cold]` through it.

## Fallback for older Rust (< 1.95)

The `#[cold]` fn above, or the `likely`/`unlikely` crates.

## Gotchas

- It's a **hint**, not semantics — no guarantee of layout; measure before/after on hot code.
- Call it *inside* the unlikely arm (`if bad { cold_path(); ... }`), not before the `if` — placement defines which edge is cold.
- `#[cold]` on a *function* is still right for "this whole function is rare" (panic handlers); `cold_path` is for branches.
- Don't sprinkle — wrong hints pessimise. Typical wins: allocation-failure, error enums, oversized-input fallbacks.
