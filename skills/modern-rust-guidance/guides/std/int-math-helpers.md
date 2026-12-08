---
id: int-math-helpers
title: "Integer math helpers: div_ceil, midpoint, ilog, bit_width, next_multiple"
since: "1.97"
edition: any
keywords: [div_ceil, checked_div_ceil, midpoint, ilog2, ilog10, bit_width, next_multiple_of, next_power_of_two, integer, carrying_add, carrying_mul, checked_signed_diff, sub_signed, unchecked_neg, unchecked_shl, unchecked_shr, is_multiple_of, cast_signed, cast_unsigned, unbounded_shl, unbounded_shr, unbounded left right shift, unbounded, strict_add, strict_sub, strict_abs, strict_add_unsigned, strict_sub_unsigned, strict_add_signed, strict_sub_signed, checked_sub_signed, overflowing_sub_signed, saturating_sub_signed, wrapping_sub_signed, borrowing_sub, carrying_mul_add]
supersedes: [(a + b - 1) / b, manual bit fiddling]
legacy-patterns: ["(a + b - 1) / b", "32 - x.leading_zeros()", "f32::log2"]
category: std
status: curated
---

# Integer math helpers (current set)

## When this applies

Overflow-safe versions of the classic integer idioms agents still hand-roll with `+ b - 1` or `leading_zeros` arithmetic.

## The set

```rust
fn demo(a: u32, b: u32, n: u32, align: u32) -> (u32, u32, u32, u32) {
    let pages = a.div_ceil(b); // 1.73 — no +b-1 overflow (panics on b==0)
    let mid = a.midpoint(b); // 1.85 unsigned (signed: 1.87) — no (a+b) overflow
    let l2 = n.ilog2(); // 1.67 — floor(log2), PANICS on 0
    let l10 = n.ilog10(); // 1.67 — digit-count pattern
    let bw = n.bit_width(); // 1.97 — floor(log2)+1, returns 0 for 0
    let pad = n.next_multiple_of(align); // 1.73
    let pow = n.next_power_of_two(); // ancient but still top-3
    (pages + mid, l2 + l10 + bw, pad, pow)
}
```

`NonZero` variants exist for `checked_div_ceil`/`bit_width` where it matters (and `NonZero::from_str_radix`, 1.98).

Multi-limb and signed-diff arithmetic (1.90–1.93): `u{N}::carrying_add`/`carrying_mul`/`carrying_mul_add` (1.91 — carry-in/carry-out for bigint), `u{N}::checked_signed_diff` (1.91 — `usize` minus `usize` → `isize` without wrap), `u{n}::*_sub_signed` family — `checked`/`overflowing`/`saturating`/`wrapping` (1.90 — `usize - isize`), and `iN`/`uN::unchecked_neg`/`unchecked_shl`/`unchecked_shr` (1.93 — `unsafe` UB-on-overflow ops for proven-safe hot paths).

1.87 trio worth knowing: `n.is_multiple_of(m)` replaces `n % m == 0`; `n.cast_signed()`/`n.cast_unsigned()` are the `as`-cast spelled explicitly (usize↔isize); `n.unbounded_shl(k)`/`unbounded_shr(k)` shift without the implicit `k % bits` mask — "unbounded" refers to the **shift amount** (k may exceed the bit width); the result stays the same type, so overflowing bits are still lost. 1.91 filled in the mixed-sign strict ops: `strict_add_unsigned`/`strict_sub_unsigned` (i32±u32), `strict_add_signed`/`strict_sub_signed` (u32±i32), `strict_abs` — panic-on-overflow like the rest of `strict_*`.

## Legacy pattern to avoid

```rust,ignore
let pages = (a + b - 1) / b;            // panics/UB on a+b overflow
let mid = (a + b) / 2;                  // same overflow hazard
let bits = 32 - n.leading_zeros();      // bit_width() says it
let digits = (n as f64).log10() as u32; // ilog10 is exact
```

## Fallback

All named methods predate 1.97 except `bit_width` (`32 - n.leading_zeros()` equivalent — mind `n==0` gives 32, not 0).

## Gotchas

- `ilog2`/`ilog10` **panic on 0** — there's no `checked_ilog`; guard with `if n == 0` or use `bit_width` (0 for 0).
- `div_ceil` panics on `b == 0` (there is **no** `checked_div_ceil` on stable — guard `b == 0` yourself or use `checked_div` + remainder logic); `u32::MAX.div_ceil(1)` is fine — the trap was only ever in the hand-rolled `+b-1`.
- `midpoint` rounds **toward negative infinity** for signed ints — `(i32::MIN/2)` edge cases match `(a+b)/2` semantics, not float rounding.
- `next_power_of_two`/`next_multiple_of` panic on overflow in debug — `checked_next_power_of_two` exists for the fallible path.
- Signed `abs()` on `MIN` still panics — `unsigned_abs()` (1.51) or `checked_abs`/`wrapping_abs` instead.
