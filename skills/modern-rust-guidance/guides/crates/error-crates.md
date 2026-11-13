---
id: error-crates
title: "Error handling crates: thiserror vs anyhow (and the std core)"
since: "1.81"
edition: any
keywords: [thiserror, anyhow, error handling, Error trait, std::error::Error, Result, eyre, miette]
supersedes: [failure crate, manual Error impls for libs, Box<dyn Error> everywhere]
legacy-patterns: ["failure::", "err_msg", "Box<dyn Error> // as public API", "impl Error for"]
category: crates
status: curated
---

# Error handling crate selection

## The decision

| Crate | Role | Reach for it when |
|---|---|---|
| `std::error::Error` + `thiserror` | **Library** error types | downstream must `match` on variants |
| `anyhow` | **Application** top-level errors | you only need messages + backtrace + `?` |
| `core::error::Error` (1.81) | no_std / embedded libs | the trait moved into `core` |
| `miette` / `eyre` | fancy diagnostics (spans, reports) | CLI tools wanting pretty output |

## Modern pattern — library

```toml
[dependencies]
thiserror = "2"
```

```rust,ignore
#[derive(thiserror::Error, Debug)]
pub enum ParseError {
    #[error("invalid header at byte {0}")]
    BadHeader(usize),
    #[error("io error")]
    Io(#[from] std::io::Error), // automatic From impl
    #[error(transparent)]
    Other(#[from] anyhow::Error), // rarely needed in libs
}
```

## Modern pattern — application

```rust,ignore
use anyhow::{Context, Result};

fn run() -> Result<()> {
    let cfg = std::fs::read_to_string("app.toml")
        .context("reading app.toml")?; // wraps ANY error, keeps source chain
    Ok(())
}
```

## Legacy pattern to avoid

- `failure` — deprecated, absorbed by `Error` + anyhow/thiserror.
- `Box<dyn Error>` in **public library APIs** — callers can't match; fine in `main()`/app internals.
- Hand-rolled `impl Display + Error for MyError` when variants are mechanical — `thiserror` is cheaper *and* clearer.

## Gotchas

- Don't `anyhow` in libraries — it erases the type; consumers can't `is::<E>()` reliably.
- `thiserror` v2 (2024+) is current; v1 still fine — v2 improves `#[error]` attrs/backtrace plumbing.
- `?` converts via `From` — `#[from]` on one variant per source type (conflicts are compile errors, pick a variant).
- `anyhow::Error` is **not** `std::error::Error` (it's a wrapper) — interop via `.into_boxed_dyn()`/`anyhow::Error::from` direction only.
- Backtrace: `std::backtrace` captured automatically by anyhow & thiserror(`#[backtrace]`); `RUST_BACKTRACE=1` for print.
- Errors in `main() -> Result<(), E>` print `Debug` — pick `E: Debug`-rich types (anyhow prints the chain nicely).
- New std APIs narrow the crate need: `core::error::Error` (1.81), `io::Error::other` (1.74) cover simple cases without deps.
