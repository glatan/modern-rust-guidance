---
id: thread-scope
title: "thread::scope — borrowing locals across threads, no 'static needed"
since: "1.63"
edition: any
keywords: [thread::scope, scoped threads, Builder, stack_size, stack size, spawn_scoped, available_parallelism, park, JoinHandle]
supersedes: [crossbeam::scope, Arc-wrapping locals to satisfy 'static]
legacy-patterns: ["crossbeam", "thread::spawn(move // + Arc everywhere", "rayon for simple fan-out"]
category: std
status: curated
---

# `std::thread::scope`

## When this applies

Parallel fan-out over borrowed data — `thread::spawn` needs `'static`, so agents wrap everything in `Arc`/clone; `scope` proves the threads end before the borrows do.

## Modern pattern

```rust
fn parallel_sum(xs: &[i64]) -> i64 {
    let mid = xs.len() / 2;
    let (lo, hi) = xs.split_at(mid); // borrowed slices
    std::thread::scope(|s| {
        let a = s.spawn(|| lo.iter().sum::<i64>());
        let b = s.spawn(|| hi.iter().sum::<i64>());
        a.join().unwrap() + b.join().unwrap() // borrows are legal — scope guarantees join
    })
}
```

Mutating borrowed data works too — `&mut` slices split per worker.

```rust
fn workers() -> usize {
    std::thread::available_parallelism().map_or(4, |n| n.get())
}
```

Named/configured scoped spawns use `Builder::spawn_scoped(&scope, f)` (1.63) — `name`/`stack_size` on top of borrowed captures.

## Legacy pattern to avoid

```rust,ignore
let xs = Arc::new(xs); // clones/Arcs just to satisfy 'static
crossbeam::thread::scope(|s| { ... }); // std::thread::scope IS crossbeam::scope upstream
```

## Fallback for older Rust (< 1.63)

`crossbeam::scope` (same API — std's version is literally it upstreamed) or `rayon::scope`.

## Gotchas

- All spawned threads are **joined when `scope` returns** — a panicking thread propagates via `join`/`scope` exit; an abandoned `ScopedJoinHandle` still joins at scope end.
- `scope` itself can panic if any spawned thread panicked and you didn't join — handle `JoinHandle::join()` results deliberately.
- `available_parallelism` returns `io::Result` — cgroup/container limits already accounted for; `unwrap_or(1)` or a sane default, never `unwrap` in prod.
- `park`/`unpark` is the low-level block primitive — `Condvar`/`mpsc`/`Barrier` for real coordination.
- CPU-bound parallelism beyond ~2 threads: reach for `rayon` (`par_iter`) — `scope` is for "a few tasks", rayon for work-stealing pools.
- `Builder::spawn_scoped` (1.63) ties a configured spawn to a `Scope` — needed for name/stack-size + borrowed captures.
