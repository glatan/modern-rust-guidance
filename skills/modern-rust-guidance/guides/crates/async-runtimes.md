---
id: async-runtimes
title: "Async runtimes: tokio vs smol vs embassy — pick by context"
since: "1.0"
edition: any
keywords: [tokio, async-std, smol, embassy, async runtime, runtime selection, block_on, std::task::Waker::noop]
supersedes: [async-std for new projects]
legacy-patterns: ["async_std::", "tokio::main", "futures::executor::block_on"]
category: crates
status: curated
---

# Async runtime selection

## The decision

| Runtime | Use when |
|---|---|
| `tokio` | default: servers, networking, the ecosystem center of gravity |
| `smol` | small tools, libraries wanting minimal-runtime async |
| `embassy` | embedded/no_std devices |
| `futures::executor` | tests/examples only — tiny, no IO; not a production application runtime |
| `async-std` | legacy — effectively superseded; don't start new projects on it |

## The rule that matters

**Libraries never choose the runtime.** `#[tokio::main]`/`block_on` in a library locks consumers to your runtime; expose `async fn` and let the caller drive.

```rust,ignore
// library:
pub async fn fetch(url: &str) -> Result<String> { /* no runtime calls */ }

// application:
#[tokio::main]
async fn main() { fetch("..").await; }
```

Runtime-dependent APIs that DO force a choice: `tokio::spawn`, `tokio::fs`, timers, `tokio::sync` channels — a lib using them must document "requires tokio" or take an executor abstraction (`async_executor`/`spawn_handle`).

## Gotchas

- `tokio` features are off-by-default-ish — `rt`, `macros`, `net`, `fs`, `time`, `sync`, `full`; start `features = ["full"]` for apps, pare down for libs.
- `tokio::main` flavors: `flavor = "current_thread"` (single-threaded) vs default multi-thread. `tokio::spawn` requires `Send` futures on **both** flavors — `!Send` work needs `tokio::task::LocalSet`/`spawn_local`.
- Sync code in async contexts blocks the executor — `tokio::task::spawn_blocking` for CPU/FS-heavy work; `block_in_place` requires the multi-thread runtime (it **panics** on `current_thread`).
- `smol`/`futures-lite` — much smaller dep tree; `smol::block_on` drives everything; `async-net`/`async-fs` for IO.
- Mixing runtimes: tokio + a foreign driver deadlocks/timeouts — bridge via `tokio::task::spawn_blocking` or `futures::executor` only at edges.
- `poll_fn` (std, 1.64) + `Waker` for hand-rolled futures; `std::pin::pin!` (1.68) pins an `async {}` for `select!`-style joins. `std::task::Waker::noop()` (1.85) is the standard no-op waker for tests/manual polling — don't hand-roll a dummy RawWaker for that case.
- Edition 2024 + `async fn` in traits is std — see `rpitit-async-traits`; runtimes don't affect that API shape.
