---
id: cstr
title: "c\"...\" literals + CStr/CString helpers"
since: "1.79"
edition: any
keywords: [CStr, CString, c string literal, FFI, extern, nul, to_str, count_bytes]
supersedes: [CString::new(b"..."\0), concat! + \\0 tricks]
legacy-patterns: ["CString::new", "b\"str\\0\"", "concat!(\"str\", \"\\0\")"]
category: std
status: curated
---

# C string literals & `CStr` helpers

## When this applies

FFI constants, `extern` calls expecting `*const c_char`, embedded SQL/format strings for C APIs. `c"..."` (1.77) is a `&'static CStr` literal with an implicit NUL — and rejects interior NULs at compile time.

## Modern pattern

```rust
use std::ffi::{CStr, CString};

const NAME: &CStr = c"my_lib"; // &'static CStr, nul-terminated

fn to_c(s: &str) -> CString {
    CString::new(s).unwrap()
}

fn back(c: &CStr) -> &str {
    c.to_str().unwrap_or("<invalid utf8>") // CStr::to_str — ancient (1.4)
}
```

`CStr::count_bytes` (1.79 — len without NUL) rounds out the set.

## Legacy pattern to avoid

```rust,ignore
const NAME: &[u8] = b"my_lib\0";          // no type-level nul guarantee
let c = CString::new(b"lit\0".to_vec()); // runtime alloc for a constant!
```

## Fallback for older Rust (< 1.77)

`CString::new(...)` for owned, or `unsafe { CStr::from_bytes_with_nul_unchecked(b"...\0") }` for constants. `to_str` itself is ancient — no fallback needed.

## Gotchas

- `c"..."` with an interior `\0` is a **compile error** — that's the point.
- `c""` escapes differ from `b""`: `c"\xff"` errors — raw `\x80`+ byte escapes are rejected, but **Unicode chars are allowed** (encoded UTF-8). Use `c"…"` for text, not arbitrary bytes.
- `CString::new` errors on interior NUL at runtime — `c"lit"` is checked at compile time; user input still needs `CString::new(s)?`.
- `CStr::to_str` = `to_bytes` + UTF-8 validation in one call; `to_string_lossy` for lossy paths.
