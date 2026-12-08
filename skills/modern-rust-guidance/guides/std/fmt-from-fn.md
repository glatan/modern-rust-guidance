---
id: fmt-from-fn
title: "fmt::from_fn + fmt::NumBuffer — formatting without impl boilerplate"
since: "1.99"
edition: any
keywords: [fmt::from_fn, std::fmt::from_fn, std::fmt::FromFn, Display, Debug, NumBuffer, formatting, write!]
supersedes: [wrapper struct + impl Display for one-off formatting]
legacy-patterns: ["struct Wrapper", "impl fmt::Display for"]
category: std
status: curated
---

# `std::fmt::from_fn` (1.93, `const` 1.95) and `fmt::NumBuffer` (reachable 1.99 — the `int_format_into` attribute says 1.98 but the type didn't link into `std::fmt` until 1.99)

## When this applies

One-off `Display`/`Debug`-style formatting without declaring a wrapper type + trait impl — closures become formatters.

## Modern pattern

```rust
use std::fmt;

fn describe(xs: &[u32]) -> impl fmt::Display + '_ {
    fmt::from_fn(|f| {
        write!(f, "[")?;
        for (i, x) in xs.iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{x}")?;
        }
        write!(f, "]")
    })
}
```

`describe(&[1,2])` formats as `[1, 2]` — usable in `println!`, `format!`, `.to_string()`, anywhere `Display` goes.

`NumBuffer` gives a stack buffer for integer→str without `String`:

```rust
fn small(n: u64) -> String {
    let mut b = std::fmt::NumBuffer::new();
    let s: &str = n.format_into(&mut b); // formats into the stack buffer
    s.to_string()
}
```

## Legacy pattern to avoid

```rust,ignore
struct SliceFmt<'a>(&'a [u32]);
impl fmt::Display for SliceFmt<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { /* same body */ }
}
```

Still correct for a reusable formatter — `from_fn` wins for single-use sites.

## Fallback for older Rust (< 1.93)

The wrapper-struct approach, or the `itertools`/`displaydoc`-style crates.

## Gotchas

- The closure signature is `Fn(&mut fmt::Formatter<'_>) -> fmt::Result` — it must return the `write!` results (`?` or final `write!`), not `()`.
- The returned `FromFn<F>` implements **only `Debug` + `Display`** — no `LowerHex`/`Octal`/`Pointer`/etc., so it can't fill those trait positions.
- Capturing borrows: `impl Display + '_` keeps the borrow — same lifetime rules as any `impl Trait`.
- `NumBuffer` formats **integers only** — the call direction is `n.format_into(&mut buf) -> &str` (the method lives on the integer); floats/strings need the real formatting machinery.
- Error paths: `from_fn` propagates `fmt::Error` — you can't produce custom error messages out of `Formatter`.
