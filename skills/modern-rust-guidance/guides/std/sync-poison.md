---
id: sync-poison
title: "Mutex/RwLock poisoning — handle it deliberately"
since: "1.77"
edition: any
keywords: [Mutex, RwLock, poison, PoisonError, clear_poison, into_inner, lock, unwrap, std::sync::Once, Once]
supersedes: [.lock().unwrap() without a poisoning decision]
legacy-patterns: [".lock().unwrap()", ".read().unwrap()", "PoisonError::into_inner"]
category: std
status: curated
---

# `Mutex`/`RwLock` poisoning

## When this applies

Shared-state sync where a panicking holder could leave the data half-updated — std poisons the lock so the *next* locker decides: propagate or recover.

## The decision

```rust
use std::sync::Mutex;

fn deliberate(m: &Mutex<u32>) -> std::sync::MutexGuard<'_, u32> {
    match m.lock() {
        Ok(g) => g,
        Err(poisoned) => {
            // Policy A: recover — data is still coherent for OUR invariants
            let g = poisoned.into_inner();
            m.clear_poison(); // 1.77 — acknowledge, reset the flag
            g
        }
    }
}
```

## The three policies

1. **`.lock().unwrap()`** — panic propagates (the default, and *usually right*: if invariants might be broken, don't pretend)
2. **`into_inner()`** — take the guard anyway (you know the panic didn't corrupt *this* state — e.g. append-only logs, caches)
3. **`clear_poison()`** — reset for *future* lockers too (rare: when you've repaired or accept the state — 1.77)

```rust
use std::sync::Mutex;

fn cache_get(m: &Mutex<Vec<u8>>) -> Vec<u8> {
    // Append-only cache: a panic mid-push can't produce a wrong vec —
    // maybe a truncated one, which is still coherent.
    m.lock().unwrap_or_else(|e| e.into_inner()).clone()
}
```

## Legacy pattern to avoid

```rust,ignore
let g = m.lock().unwrap(); // and the thread that poisoned it also panicked — cascading
```

That `.unwrap()` IS a policy (propagate). The bug is not choosing it deliberately.

## Fallback

`clear_poison` is 1.77 — before that, `PoisonError::into_inner` + drop-and-recreate the `Mutex` (it's not `Clone`-able, so real recovery needed `Arc<Mutex>` replacement).

## Gotchas

- `RwLock` has the same model — `read`/`write`/`try_*` all return `Result<Guard, PoisonError>`.
- `try_lock`/`try_read` also return `TryLockError::Poisoned` — poison applies to non-blocking paths too.
- `into_inner()` on `Mutex`/`RwLock` (1.77: `Mutex::into_inner` / `RwLock::into_inner`/`get_mut`) — bypass the lock entirely when you have `&mut`/ownership: `Mutex::into_inner(m) -> LockResult<T>`.
- Poison propagates through `MutexGuard` drop order — the guard drops, THEN the lock is marked poisoned? No: the *thread* panics while holding the guard → the guard's Drop marks the lock poisoned. Order matters for nested locks.
- `OnceLock`/`LazyLock` don't poison (no mutation-after-init model); `std::sync::Once` has its own `is_poisoned`/`clear_poison` (1.100 adds `Default` for `Once`).
- Cross-thread panic containment belongs to `catch_unwind`/scoped threads — poisoning is about *data* integrity, not error recovery.
