---
id: matches-macro
title: "matches! — pattern test as a boolean"
since: "1.42"
edition: any
keywords: [matches, pattern matching, if let, boolean, macro, assert]
supersedes: [if let for boolean tests, == on enums with fields]
legacy-patterns: ["if let", "== Some(", "== Ok(", "is_err() &&"]
category: lang
status: curated
---

# `matches!`

## When this applies

A boolean test "does this value match pattern P?" in `if`, `while`, `assert!`, closures, `filter`, `return` position.

## Modern pattern

```rust
#[derive(Debug)]
enum Kind {
    Text { lang: String },
    Binary,
    Unknown,
}

fn classify(k: &Kind, c: char) -> bool {
    // Deep patterns, alternatives, fields — no PartialEq needed.
    matches!(k, Kind::Text { lang } if lang == "rust")
        && matches!(c, '0'..='9' | 'a'..='f')
}
```

```rust
fn hex_only(s: &str) -> bool {
    s.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f' | 'A'..='F'))
}
```

## Legacy pattern to avoid

```rust,ignore
// Reaching for == on enums — needs PartialEq, can't look inside fields:
if kind == Kind::Binary { }
// if let for a pure bool test — works but reads as binding-oriented:
if let Kind::Binary = kind { true } else { false }
```

## Fallback for older Rust (< 1.42)

`if let P = x` — semantically identical in `if` position, just doesn't travel into expressions.

## Gotchas

- `matches!` **borrows nothing**: it evaluates `match x { P => true, _ => false }`, so it works on `&Kind`, `*mut`-free places, and inside `const` contexts (macro expansion is a match).
- Prefer `let PAT = x else`/`if let` when you need the *bound values*; `matches!` throws bindings away.
- A bare `if let '0'..='9' = c` is equally idiomatic for simple cases — use `matches!` when the test lives inside a larger expression or needs a guard.
- Pattern-only tests don't need `PartialEq`/`Eq` — a common reason to pick `matches!` over `==`.
