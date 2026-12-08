---
id: mismatched-lifetime-syntaxes
title: "mismatched_lifetime_syntaxes — make elided output lifetimes visible"
since: "1.89"
edition: any
keywords: [mismatched_lifetime_syntaxes, lifetime elision, elided lifetimes, "Iter<'_, T>", "Formatter<'_>"]
supersedes: [hidden lifetime return types]
legacy-patterns: ["-> std::slice::Iter<u8>", "-> std::str::Chars", "-> fmt::Result"]
category: lang
status: curated
---

# `mismatched_lifetime_syntaxes` (1.89)

## When this applies

A function input uses an elided reference lifetime and the output type also contains that lifetime, but the output type hides it syntactically. Rust 1.89 warns by default:

```rust,ignore
fn items(scores: &[u8]) -> std::slice::Iter<u8> {
    scores.iter()
}
```

The warning is not that the lifetimes are wrong; elision already connects them. The problem is that `Iter<u8>` hides a lifetime the caller must understand.

## Modern pattern

Write `'_` in the return type when it is the same elided lifetime:

```rust
fn items(scores: &[u8]) -> std::slice::Iter<'_, u8> {
    scores.iter()
}
```

Use a named lifetime when relationships matter in the API contract:

```rust
fn first<'a>(scores: &'a [u8]) -> std::slice::Iter<'a, u8> {
    scores.iter()
}
```

## Legacy pattern to avoid

```rust,ignore
fn items(s: &[u8]) -> std::slice::Iter<u8> { s.iter() }
fn chars(s: &str) -> std::str::Chars { s.chars() }
```

Those signatures compile, but the returned type secretly borrows. The warning exists because this is a common source of "why doesn't this outlive the function?" confusion.

## Fallback for older Rust (< 1.89)

The explicit `'_` syntax is much older than 1.89; use it everywhere. The lint simply makes the guidance enforceable.

## Gotchas

- Do not blindly add `'_` to every type. `fmt::Formatter` in a `fmt` method has a lifetime irrelevant to callers; the lint targets input/output lifetime connections, not all hidden lifetimes.
- `'_` means "infer this lifetime here"; it is not a named reborrow or a new lifetime parameter.
- If input and output intentionally have different lifetimes, name them — elision cannot express the contract clearly.
- `mismatched_lifetime_syntaxes` supersedes the older `elided_named_lifetimes` lint; do not re-enable broad `elided_lifetimes_in_paths` without expecting noise.
