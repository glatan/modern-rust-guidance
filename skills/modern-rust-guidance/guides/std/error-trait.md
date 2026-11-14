---
id: error-trait
title: "std::error::Error — manual impls, source() chains, request_ref-free design"
since: "1.81"
edition: any
keywords: [Error trait, source, Display, Debug, error chain, From, std::error, core::error]
supersedes: [failure crate impls, Box<dyn Error> without source]
legacy-patterns: ["failure::Fail", "description() // deprecated", "fn cause("]
category: std
status: curated
---

# `std::error::Error` — the trait itself

## When this applies

When you implement errors by hand (no thiserror), or consume `dyn Error` sources. Crate selection lives in `error-crates`; this is the std mechanics.

## Modern pattern

```rust
use std::error::Error;
use std::fmt;

#[derive(Debug)]
struct LoadError {
    file: String,
    source: std::io::Error,
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "failed to load {}", self.file)
    }
}

impl Error for LoadError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.source) // chain — report() / anyhow walks this
    }
}
```

`core::error::Error` (1.81) — the same trait in `core` for `no_std`; `std::error::Error` re-exports it. `Error::source` replaced `cause`/`description` (deprecated long ago).

```rust
use std::error::Error;

fn walk(e: &(dyn Error + 'static)) -> usize {
    let mut depth = 0;
    let mut cur = e.source();
    while let Some(cause) = cur {
        depth += 1;
        cur = cause.source();
    }
    depth
}
```

## Legacy pattern to avoid

```rust,ignore
fn cause(&self) -> Option<&dyn Error> { // 'static missing + name deprecated since 1.33
    Some(&self.0)
}
```

## Gotchas

- `Error` requires `Debug + Display` — `#[derive(Debug)]` is enough for Debug; Display must be hand-written (thiserror's `#[error]` exists for a reason).
- `source()` returns `Option<&(dyn Error + 'static)>` — the `+ 'static` lets `downcast_ref` work on the chain.
- `impl From<X> for MyError` for `?` ergonomics — thiserror's `#[from]` automates; hand-written `From` wraps the source.
- `Box<dyn Error + Send + Sync>` is the boundary type — `From<E: Error + Send + Sync + 'static>` impl'd on it; `Send + Sync` matters for cross-thread results.
- `error::request_ref`/`provide` (typed attachments — anyhow's `.context()`) — **still unstable**; anyhow's `Context` trait is the stable path.
- `Infallible` as `Error`: `impl From<Infallible> for E` exists — `?` on `Result<_, Infallible>` infallibly maps.
- `Termination`/`ExitCode` for `main`-returnable errors is in `process-exitcode`; `io::Error::other` for the `io::` boundary is in `io-error-other`.
- Don't leak `String` errors in libraries — `Box<dyn Error>`-typed `&'static str`/`String` impls exist but erase structure.

## Fallback for older Rust (< 1.81)

`core::error::Error` doesn't exist — `no_std` code either skips `Error` (own trait or `core::fmt` only) or feature-gates `std`. Everything else here (`source()`, `From` glue, `Box<dyn Error>`) is far older than 1.81.
