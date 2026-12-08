---
id: crate-replacements
title: "Legacy crate → std/modern replacement map"
since: "1.0"
edition: any
keywords: [dependencies, lazy_static, once_cell, structopt, failure, dotenv, scopeguard, chrono, crate selection]
supersedes: [lazy_static, once_cell, structopt, failure, error-chain, rustc-serialize, dotenv, getopts, scopeguard, num_cpus, async-std, allocator_api2]
legacy-patterns: ["lazy_static", "once_cell", "structopt", "failure::", "error_chain!", "rustc_serialize", "extern crate", "try!"]
category: crates
status: curated
---

# Crate replacement map

## When this applies

Before `cargo add` — and when touching a `Cargo.toml` that accumulated deps over years. Many crates exist only because std lacked the feature when they were written.

## The map

| Legacy / avoid | Use instead | Why |
|---|---|---|
| `lazy_static`, `once_cell` | `std::sync::{LazyLock, OnceLock}`, `std::cell::{LazyCell, OnceCell}` | Absorbed into std (1.70/1.80). See `lazy-init`. |
| `cfg-if` | `std::cfg_select!` | Standard macro since 1.95; syntax differs, so migrate deliberately. See `lang/cfg-select`. |
| `scopeguard`, `defer` | `std::mem::DropGuard` | In std since 1.100. See `dropguard`. |
| `allocator_api2` | `std::alloc::Allocator` | Polyfill for the now-stable trait (1.100). |
| `structopt` | `clap` (derive feature) | structopt merged into clap 3+. |
| `failure`, `error-chain` | `thiserror` (libs), `anyhow` (apps) | failure unmaintained since 2020. |
| `rustc-serialize` | `serde` | Dead since ~2017. |
| `dotenv` | `dotenvy` | Renamed maintained fork — same API. |
| `getopts` | `clap`/`pico-args`/`argh` | Weak ergonomics, stale. |
| `num_cpus` | `std::thread::available_parallelism()` | std since 1.59. |
| `remove_dir_all` | `std::fs::remove_dir_all` | Fix folded back into std (1.58). |
| `time` vs `chrono` confusion | `jiff` for new code; keep whichever exists | jiff (2024) is the modern default; don't mix two date libs. |
| `async-std` | `tokio` or `smol` | Effectively archived upstream. |
| `parking_lot` | `std::sync::Mutex`/`RwLock` (usually) | std caught up for common cases; parking_lot still valid for its extra APIs (`lock` without poison). Keep if already used deliberately. |
| `itertools` | check std first, keep if genuinely needed | `map_while`/`intersperse`-ish patterns are std; but slice `array_chunks`/`next_chunk`/`map_windows` are **still unstable** (see `slice-apis`) — itertools stays for those. |
| `mem::replace(&mut x, _)` | `mem::take(&mut x)` / `mem::replace(x, new)` | `take` needs `Default`; both in std forever — the legacy is forgetting they exist. |
| `extern crate`, `try!` | nothing / `?` | Pre-2018 artifacts; `cargo fix` removes them. |

## Principles

- **std first**: when std covers it, the crate is a liability (audit surface, build time, version churn).
- **Check maintenance, not just fame**: last release > ~2 years ago → look for the successor (structopt→clap, dotenv→dotenvy pattern recurs).
- **Replacing isn't free**: swap a dep only when touching that code anyway, or when it's a flagged vulnerability — churn for churn's sake breaks `Cargo.lock` stability.
- **Renames hide in imports**: `use structopt::StructOpt` in code vs `structopt` in Cargo.toml — grep both.

## Fallback

Not applicable — this guide is about the dependency graph, not toolchain features.
