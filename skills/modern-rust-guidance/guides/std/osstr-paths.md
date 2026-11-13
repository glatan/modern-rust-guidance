---
id: osstr-paths
title: "OsStr/OsString/Path — non-UTF8 string handling"
since: "1.87"
edition: any
keywords: [OsStr, OsString, Path, PathBuf, as_encoded_bytes, display, to_str, WTF-8]
supersedes: [to_str().unwrap() on user paths, lossy everywhere]
legacy-patterns: [".to_str().unwrap()", ".to_string_lossy() // then forget it was lossy", "OsStr::from_encoded_bytes_unchecked"]
category: std
status: curated
---

# `OsStr` / `OsString` / `Path` handling

## When this applies

Filenames, argv, env vars, FFI path args — things that are bytes-not-quite-UTF8. The rule: carry `OsStr`/`Path` as far as possible, convert at the boundary.

## Modern pattern

```rust
use std::ffi::{OsStr, OsString};
use std::path::Path;

fn inspect(p: &Path) -> String {
    p.display().to_string() // printable ALWAYS — escapes non-UTF8
}

fn name_or_placeholder(p: &Path) -> &str {
    p.file_name().and_then(OsStr::to_str).unwrap_or("<non-utf8>")
}

fn raw(s: &OsStr) -> &[u8] {
    s.as_encoded_bytes() // 1.74 — self-same slice, encoding unspecified!
}

fn round_trip(b: &[u8]) -> OsString {
    // SAFETY: bytes came from as_encoded_bytes() — encoding is round-trippable.
    unsafe { OsString::from_encoded_bytes_unchecked(b.to_vec()) }
}
```

`OsStr::to_str` (1.87 — `Option<&str>` without `str::from_utf8` on bytes), `os_str.display()` (1.87), `Path::file_prefix`, `Path::is_empty` (1.98).

## Legacy pattern to avoid

```rust,ignore
let s = p.to_str().unwrap(); // panics on non-UTF8 filenames — real on Unix
let s = p.to_string_lossy(); // mangles silently — then the mangled name is used for I/O
```

## Gotchas

- `to_string_lossy` is for **display** — never feed the lossy name back into `open()`/`Command` (it won't match the real file).
- `as_encoded_bytes` is **unspecified encoding** (WTF-8 on Unix-ish builds) — write/round-trip is fine; *interpreting* the bytes as UTF-8 is the bug.
- `Path::display()` is for humans; `to_str()`/byte access for programs — the choice is the semantics.
- `OsString::from_encoded_bytes_unchecked` is `unsafe` — the contract is "bytes came from `as_encoded_bytes` on this platform"; keep the pair together.
- `OsStr::new`/`OsString::from` accept `str`/`String`/`Path`/`PathBuf` freely — `From` covers the conversions.
- `Path` methods (`file_name`, `extension`, `with_extension`) are `OsStr`-typed — string ops need the boundary conversion.
- `join`/`push` are component-aware — `p.join("a/b")` splits on `/`; never `format!("{}/{}", p, s)` for path construction.
