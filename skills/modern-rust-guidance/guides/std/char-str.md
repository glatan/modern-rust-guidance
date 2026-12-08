---
id: char-str
title: "char & str methods: is_digit's radix, escapes, char_indices"
since: "1.97"
edition: any
keywords: [char, is_digit, is_control, is_alphanumeric, to_digit, from_u32, escape_default, escape_debug, char_indices, len_utf8, str, str::substr_range, str::ceil_char_boundary, str::floor_char_boundary, str::eq_ignore_ascii_case, eq_ignore_ascii_case]
supersedes: [manual c >= '0' && c <= '9' checks, c.is_numeric() confusion]
legacy-patterns: ["is_numeric()", "c >= '0' && c <= '9'", "chars().enumerate()"]
category: std
status: curated
---

# `char` / `str` methods (current set)

## When this applies

Character classification, escaping, and per-char iteration — where agents write hand-rolled ASCII checks for things `char` already knows.

## The set

```rust
fn chars(c: char, s: &str) -> (bool, bool, Option<char>, usize) {
    let digit = c.is_digit(10); // takes the RADIX — is_digit(16) for hex
    let ctrl = c.is_control(); // 1.0-era — C0/C1 control codes (const since 1.97)
    let alpha = c.is_alphanumeric(); // Unicode-aware
    let num = c.to_digit(10); // Some(7) for '7', None otherwise
    let _ = (digit, ctrl, alpha, num);
    (c.is_ascii(), c.is_whitespace(), char::from_u32(0x1F980), s.len())
}
```

```rust
fn iterate(s: &str) -> impl Iterator<Item = char> + '_ {
    // char_indices gives (byte_offset, char) — NOT an index into chars
    s.char_indices().map(|(_, c)| c)
}
```

Escapes: `c.escape_default()`/`escape_debug()`/`escape_unicode()` → `Display`-able iterators (the extended `escape_debug_ext` arg-form stays internal/unstable — don't reach for it).

## Legacy pattern to avoid

```rust,ignore
let is_digit = c.is_numeric(); // Unicode numerics — '٣' counts; is_digit(10) is the ASCII-radix check
let is_digit = c >= '0' && c <= '9'; // works, but is_digit(10) documents intent
for (i, c) in s.chars().enumerate() { } // i is a CHAR count — char_indices gives byte offsets
```

## Gotchas

- `is_digit(radix)` takes the **radix** — `is_digit(16)` includes `a-f`; `to_digit(radix)` returns `Option<u32>` value.
- `is_numeric` ≠ `is_digit` — numeric covers all Unicode Nd/Nl/No; `is_digit` is radix-bounded.
- `char` is 4 bytes — `s.len()` is **byte** length; `s.chars().count()` is char count. `c.len_utf8()`/`len_utf16()` for encodings.
- `char::from_u32(n)` → `Option<char>` (surrogates rejected); `char::from_digit(digit, radix)` for the reverse of `to_digit`.
- `char_indices` offsets are byte positions — slice with them: `&s[..offset]` is valid. `str::substr_range` (1.98) is the inverse direction: given a `&str` known to come from a parent `str`, recover its byte `Range<usize>` safely. `floor_char_boundary`/`ceil_char_boundary` (1.91) move an arbitrary byte index to a legal boundary instead of slicing blindly. For ASCII-only case-insensitive comparison, prefer `eq_ignore_ascii_case` over lowercase allocation.
- `is_ascii()`/`is_ascii_alphanumeric`/etc on `char` check the ASCII subset; the non-prefixed `is_*` are Unicode-aware — pick deliberately.
- `escape_debug`/`escape_default` for repr-style output (`'\n'` → `\n`) — debug-formatting user input is `{:?}` on `&str`, which handles this.

## Fallback for older Rust (< 1.97)

Same API surface — `is_control` etc. exist since 1.0; 1.97 only made them `const`-callable. On < 1.97 keep them out of `const fn`/`const` items.
