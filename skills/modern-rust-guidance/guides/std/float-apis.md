---
id: float-apis
title: "Float APIs: rounding, mul_add, algebraic_*, consts — the 1.90–1.98 set"
since: "1.98"
edition: any
keywords: [floor, ceil, round, round_ties_even, trunc, fract, mul_add, algebraic_add, algebraic_sub, algebraic_mul, algebraic_div, algebraic_rem, EULER_GAMMA, GOLDEN_RATIO, float, NaN]
supersedes: [cast-and-recast rounding, manual (a*b)+c]
legacy-patterns: ["(x + 0.5).floor()", "x as i32 as f64", "a * b + c"]
category: std
status: curated
---

# `f32`/`f64` — the 1.90–1.98 additions

## When this applies

Rounding, fused multiply-add, strict-IEEE arithmetic, named constants — the gaps agents patch with casts.

## The set

```rust
fn floats(x: f64, y: f64) -> (f64, f64, f64, f64) {
    let r1 = x.floor(); // 1.90 — const-capable
    let r2 = x.ceil();
    let r3 = x.trunc();
    let r4 = x.fract();
    let r5 = x.round(); // half away from 0
    let r6 = x.round_ties_even(); // banker's rounding — IEEE roundToIntegralTiesToEven
    let fused = x.mul_add(y, 1.0); // 1.94 — single rounding, FMA hardware
    let fast = x.algebraic_add(y); // 1.98 — compiler may use algebraic rewrites
    let _ = (r3, r5, fast);
    (r1, r2, r4, fused)
}
```

```rust
fn consts() -> (f64, f64) {
    (std::f64::consts::EULER_GAMMA, std::f64::consts::GOLDEN_RATIO) // 1.94
}
```

## Legacy pattern to avoid

```rust,ignore
let truncated = x as i64 as f64;        // trunc() — and it saturates on overflow
let bank = (x + 0.5).floor();           // wrong for negatives AND not ties-even
let fused = x * y + 1.0;                // double-rounding — mul_add keeps precision
```

## Fallback

All names predate the version column except the newest (`round_ties_even`/`algebraic_*`/consts) — before 1.90: `libm`-equivalent casts or `round()` + sign checks.

## Gotchas

- `round()` is half-**away-from-zero** — `round_ties_even` (1.77, `const` 1.90) is the IEEE ties-to-even; they differ exactly at `.5`.
- `fract()` keeps the sign: `(-1.5f64).fract()` == `-0.5` — `x - x.trunc()`, not `x - x.floor()`.
- `algebraic_*` (add/sub/mul/div/rem) opts **into** algebraic optimization — the compiler may reassociate/reorder as if real-number algebra held. It can enable vectorization and is nondeterministic across optimization choices, but never causes UB; do not use it when strict IEEE evaluation or cross-platform bit reproducibility matters.
- `mul_add` = `a*b+c` with one rounding — different result than `a*b+c` sometimes; don't swap them mid-refactor of golden tests.
- `is_sign_positive`/`is_sign_negative` catch `-0.0`; `signum()` returns `±1`/`NaN`.
- NaN ordering: `total_cmp` (see `cmp-helpers`) is the sort answer; `f64::NAN` is guaranteed **quiet** since 1.88.
- `EULER_GAMMA`/`GOLDEN_RATIO` joined `consts` in 1.94 — `PI`/`TAU`/`E`/`LN_2`/`SQRT_2`/`FRAC_1_PI` etc. were already there.
