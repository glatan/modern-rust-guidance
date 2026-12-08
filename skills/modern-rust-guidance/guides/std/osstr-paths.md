---
id: osstr-paths
title: "OsStr/OsString/Path — non-UTF8 string handling"
since: "1.99"
edition: any
keywords: [OsStr, OsString, Path, PathBuf, as_encoded_bytes, display, to_str, WTF-8, is_empty, from_utf8_lossy_owned, String::from_utf16le, String::from_utf16be, String::from_utf16le_lossy, String::from_utf16be_lossy, string::FromUtf8Error::into_utf8_lossy, PathBuf::into_string, Path::file_prefix, PathBuf::add_extension, PathBuf::with_added_extension, home_dir, env::home_dir]
supersedes: [to_str().unwrap() on user paths, lossy everywhere]
legacy-patterns: [".to_str().unwrap()", ".to_string_lossy()", "OsStr::from_encoded_bytes_unchecked"]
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

`OsStr::to_str` (1.0-era — `Option<&str>` without `str::from_utf8` on bytes), `os_str.display()`/`os_str::Display`/`OsString::display` (1.87), `Path::file_prefix`, `Path::is_empty` (1.98).

Decoding bytes → `String` lossily: `String::from_utf8_lossy_owned(Vec<u8>) -> String` (1.99 — consumes the buffer; vs `String::from_utf8_lossy(&[u8]) -> Cow`), `String::from_utf16le`/`from_utf16be` and their `_lossy` variants (1.98) make endianness explicit, unlike the platform-endian `from_utf16`/`from_utf16_lossy` pairs. `PathBuf::into_string`/`into_os_string` (1.98) move the buffer out instead of cloning when converting path storage. If validation already failed, `FromUtf8Error::into_utf8_lossy()` (1.99) consumes the error and reuses its buffer instead of revalidating or cloning.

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
- `join`/`push` are component-aware — `p.join("a/b")` splits on `/`; never `format!("{}/{}", p, s)` for path construction. For extension manipulation, `PathBuf::add_extension`/`with_added_extension` (1.91) append without replacing an existing extension, unlike `set_extension`.
- `std::env::home_dir()` was **undeprecated** in 1.87 — use it for the user home; `dirs`/`dirs-next` only when you need the XDG/known-folder variants.

## Fallback for older Rust (< 1.99)

`from_utf8_lossy_owned(b)` → `String::from_utf8_lossy(&b).into_owned()` (same bytes, one extra copy). `from_utf16le`/`be` and `_lossy` (1.98) → `from_utf16`/`from_utf16_lossy`, but byte-swap to native-endian `u16` pairs yourself first — platform-endian input is the pre-1.98 footgun. `Path::is_empty` (1.98) → `p.as_os_str().is_empty()`. `OsStr`/`OsString` `display()` (1.87) → `to_string_lossy()` (display-only; escapes nothing on Unix). `env::home_dir()` pre-undeprecation (1.86) → `dirs::home_dir()`.
