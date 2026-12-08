---
id: assert-macros
title: "assert! family + todo!/unimplemented!/unreachable! — the right macro for the intent"
since: "1.0"
edition: any
keywords: [assert, assert_eq, assert_ne, assert_matches, debug_assert_matches, debug_assert, unreachable, todo, unimplemented, panic]
supersedes: [panic! for invariant checks, unimplemented! for scaffolding]
legacy-patterns: ["panic!(\"unreachable\")", "unimplemented!()", "assert!(x == y)"]
category: std
status: curated
---

# Assertion & panic macros — intent matters

## When this applies

Choosing between `assert!`, `debug_assert!`, `unreachable!`, `todo!`, `unimplemented!`, `panic!` — each has a distinct contract.

## The map

```rust
fn classify(x: i32, stub_ok: bool) -> i32 {
    match x {
        0 => unreachable!("zero was filtered upstream"), // invariant — UB-adjacent trust
        1..=5 => x * 2,
        _ if stub_ok => todo!("negative branch"), // deliberate WIP — compiles, panics on hit
        _ => panic!("unhandled range {x}"), // genuine unexpected input
    }
}

fn check(v: &[i32]) {
    assert!(!v.is_empty(), "empty input"); // always on — invariant
    assert_eq!(v.len(), 3, "expected 3, got {}", v.len()); // diffs in the message
    debug_assert!(v[0] > 0, "dev-only check"); // stripped in release
    debug_assert_ne!(v[0], v[1], "dup head"); // _ne/_eq families are ancient too
}
```

## Legacy pattern to avoid

```rust,ignore
assert!(x == y); // assert_eq! prints BOTH sides on failure
unimplemented!(); // historically "TODO" — today means "by design not impl'd"
panic!("not reached"); // unreachable!() documents the intent
```

## Gotchas

- `unimplemented!` ≠ `todo!`: `unimplemented!` = "this API stub is permanent-ish" (trait method you can't support); `todo!` = "will fill in" — both panic identically, but grep-ability and docs differ.
- `debug_assert!`/`debug_assert_eq!`/`debug_assert_ne!` compile out in release — never put **side effects** inside them.
- `unreachable!` in a reachable spot is just a panic — `unreachable_unchecked` (unsafe, real UB-if-hit) is the optimizer-hint variant; use sparingly.
- `assert!(matches!(x, P))` → since 1.96 use `use std::assert_matches;` + `assert_matches!(x, P)` (and `debug_assert_matches!`). They are intentionally **not in the prelude** because third-party macros use the same names, but their failure output includes the `Debug` value.
- `assert_eq!` requires `PartialEq + Debug` — for floats use `abs_diff_eq` patterns (`assert!((a-b).abs() < EPS)` or `approx`/`float-cmp` crates).
- `#[should_panic]`/`catch_unwind` for testing panic paths — `panic::set_hook` for custom reporting.
- `compile_error!` for cfg-time assertions; `static_assertions` crate for const-time type checks.

## Fallback

Everything here predates the practical MSRV floor — `assert!`/`debug_assert!`/`assert_ne!`/`matches!` are 1.x-old. Nothing to degrade to; the macros are the floor.
