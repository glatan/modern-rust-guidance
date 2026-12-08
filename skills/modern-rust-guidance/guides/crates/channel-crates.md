---
id: channel-crates
title: "Channels: std::mpsc vs crossbeam vs flume vs tokio::sync"
since: "1.0"
edition: any
keywords: [channel, mpsc, crossbeam, flume, tokio::sync, broadcast, oneshot, watch]
supersedes: [std::sync::mpsc as the only option]
legacy-patterns: ["std::sync::mpsc::channel()", "crossbeam::channel"]
category: crates
status: curated
---

# Channel selection

## The decision

| Channel | Semantics | Use when |
|---|---|---|
| `std::sync::mpsc` | multi-producer, single-consumer, sync threads | default for std-thread pipelines |
| `crossbeam-channel` | mpmc, `select!`, bounded+unbounded | mpmc or `select` needed |
| `flume` | mpmc, async-capable, `futures` streams | sync+async bridges, tiny API |
| `tokio::sync::mpsc` | async mpsc (bounded) | inside tokio tasks |
| `tokio::sync::broadcast` | fan-out (all receivers see all) | pub/sub |
| `tokio::sync::oneshot` | single-use response | RPC-style reply |
| `tokio::sync::watch` | latest-value broadcast | config/state that updates |
| `postage`/`thingbuf` | niche | specialized |

## Modern pattern

```rust,ignore
// std threads — mpsc:
let (tx, rx) = std::sync::mpsc::channel::<Msg>();
std::thread::spawn(move || { tx.send(work()); });
for msg in rx { /* Iter! */ }

// tokio — bounded:
let (tx, mut rx) = tokio::sync::mpsc::channel::<Msg>(100);
tokio::spawn(async move { while let Some(m) = rx.recv().await { } });
```

## Gotchas

- `std::mpsc::Receiver` is **not** `Sync`/`Clone` — one consumer; need mpmc → `crossbeam-channel` or `flume`.
- `std::mpsc` has `sync_channel(n)` for bounded — the unbounded `channel()` has no backpressure; `sync_channel(0)` = rendezvous.
- `flume` bridges: `Receiver::stream()` yields `Stream` — one channel usable from sync AND async code (the bridging story is its killer feature).
- `tokio::mpsc::unbounded_channel` exists — prefer bounded `channel(n)` for backpressure; unbounded hides producer bursts as memory.
- `broadcast` receivers lag: `Lagged` error when the ring overflows — handle it or use `watch` for "latest only" semantics.
- `oneshot` errors on dropped sender — `Result` everywhere; `watch::Receiver::borrow` for value reads.
- `std::sync::mpsc` never gets new APIs (frozen) — `crossbeam-channel` is the active evolution for thread code. That does not make crossbeam the default everywhere: use it when you need mpmc or `select!`; std `mpsc` remains the smaller dependency for ordinary single-consumer pipelines.
- `select!`: `crossbeam::select!` for sync, `tokio::select!` inside async — `std` has no select (that's the main reason to upgrade from `std::mpsc`).
