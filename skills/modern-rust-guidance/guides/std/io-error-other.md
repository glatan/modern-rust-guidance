---
id: io-error-other
title: "io::Error::other — the Other-kind shorthand"
since: "1.74"
edition: any
keywords: [io::Error, ErrorKind, error conversion, std::io]
supersedes: [io::Error::new(ErrorKind::Other, e)]
legacy-patterns: ["ErrorKind::Other", "io::Error::new("]
category: std
status: curated
---

# `std::io::Error::other`

## When this applies

Wrapping an arbitrary error value into `io::Error` — `?` in mixed-error functions, callback glue, anyhow-lite boundaries.

## Modern pattern

```rust
fn load(path: &str) -> std::io::Result<u32> {
    let text = std::fs::read_to_string(path)?;
    text.trim()
        .parse()
        .map_err(std::io::Error::other) // ParseIntError -> io::Error
}
```

`other` takes anything `Into<Box<dyn Error + Send + Sync>>` — strings included:

```rust
fn require(cond: bool) -> std::io::Result<()> {
    if !cond {
        return Err(std::io::Error::other("precondition failed"));
    }
    Ok(())
}
```

## Legacy pattern to avoid

```rust,ignore
.map_err(|e| io::Error::new(io::ErrorKind::Other, e))
Err(io::Error::new(io::ErrorKind::Other, "msg".into()))
```

Same result, more noise — `new` remains correct when the kind isn't `Other`.

## Fallback for older Rust (< 1.74)

`io::Error::new(io::ErrorKind::Other, e)` — identical semantics.

## Gotchas

- **Kind still matters downstream**: `ErrorKind::Other` is a catchall — when a specific kind fits (`NotFound`, `PermissionDenied`, `InvalidInput`, `InvalidData`, `UnexpectedEof`, `TimedOut`, `Unsupported`…), construct `io::Error::new(kind, e)` so callers can match it.
- `io::Error::other("static str")` works — `&str`/`String` satisfy the `Into<Box<dyn Error…>>` bound via built-in impls.
- For error *types you own*, prefer `#[derive(Error)]` (thiserror) or a manual `std::error::Error` impl — `other` is for crossing into `io::Result` cheaply, not for public error design.
- `From` impls exist for common error types (`ParseIntError`? — no; `From<ParseIntError>` for io::Error does NOT exist — `other` is precisely for that gap).
