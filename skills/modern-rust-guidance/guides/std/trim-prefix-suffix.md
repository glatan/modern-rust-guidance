---
id: trim-prefix-suffix
title: "trim_prefix/trim_suffix vs strip_prefix — know which returns Option"
since: "1.100"
edition: any
keywords: [trim_prefix, trim_suffix, strip_prefix, strip_suffix, strip_circumfix, str, slice, Path]
supersedes: [starts_with + manual slicing, trim_start_matches for single prefixes]
legacy-patterns: [".strip_prefix(", ".starts_with(", "trim_start_matches("]
category: std
status: curated
---

# `trim_prefix` / `trim_suffix` (1.100)

## When this applies

Removing a known prefix/suffix where "absent" means "return unchanged" — not an error.

```rust
fn normalized(line: &str) -> &str {
    line.trim_prefix("// ") // removes once, returns &str — never Option
        .trim_suffix('\n')
}
```

Also on `[T]` (slice **pattern**, not element) and `Path`:

```rust
fn trim_demo() -> ([u8; 2], String) {
    let rest: &[u8] = [1u8, 1, 2].as_slice().trim_prefix(&[1u8]); // [1, 2] — ONE prefix
    let rel: &std::path::Path = std::path::Path::new("/a/b").trim_prefix("/a"); // "b"
    let out: [u8; 2] = rest.try_into().unwrap();
    (out, rel.to_string_lossy().into_owned())
}
```

## The family — don't confuse return types

| Method | Returns | Removes | Since |
|---|---|---|---|
| `strip_prefix` / `strip_suffix` | `Option<&T>` | once | 1.45 |
| `trim_prefix` / `trim_suffix` | `&T` (unchanged if absent) | once | 1.100 |
| `strip_circumfix` (str/`[T]`) | `Option<&T>` | both at once | 1.98 |
| `trim_start_matches` | `&str` | **repeatedly** | 1.30 |

```rust
fn kinds() -> (Option<&'static str>, Option<&'static str>, &'static str) {
    let a: Option<&str> = "[x]".strip_circumfix("[", "]"); // Some("x")
    let b: Option<&str> = "x".strip_circumfix("[", "]");   // None
    let c: &str = "---x".trim_prefix("-"); // "--x" — once, not trim_start_matches
    (a, b, c)
}
```

## Legacy pattern to avoid

```rust,ignore
let rest = if line.starts_with("// ") { &line[3..] } else { line };
```

## Fallback for older Rust (< 1.100)

`strip_prefix(p).unwrap_or(s)` is exactly equivalent; `trim_start_matches` if you want repeated.

## Gotchas

- **`trim` ≠ `strip` ≠ `trim_start_matches`**: `trim_prefix` removes once and always returns; `strip_prefix` returns `Option`; `trim_start_matches` repeats — `"==x".trim_prefix("=")` is `"=x"`, not `"x"`.
- `[T]::trim_prefix` takes a slice (`&[T]`/`&[T; N]` via `SlicePattern`), not a scalar — `t.trim_prefix(&[1u8])`, not `&1`.
- `Path::trim_prefix` returns `&Path` relative-style (`"/a/b"` minus `"/a"` → `"b"`), not `Option` — `strip_prefix` on `Path` (1.7-era) still gives `Option` + component-aware semantics; for real path work prefer `strip_prefix`/`starts_with` since `trim_prefix` is string-level.
