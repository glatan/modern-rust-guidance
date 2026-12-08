---
id: atomic-ordering
title: "std::sync::atomic — Ordering selection and the load/store/fetch ops"
since: "1.98"
edition: any
keywords: [atomic, Ordering, Relaxed, Acquire, Release, AcqRel, SeqCst, fetch_add, compare_exchange, AtomicBool, AtomicUsize, AtomicPtr::update, AtomicBool::update, AtomicUsize::update, AtomicIsize::update, AtomicPtr::try_update, AtomicBool::try_update, AtomicUsize::try_update, AtomicIsize::try_update, AtomicPtr::fetch_ptr_add, AtomicPtr::fetch_ptr_sub, AtomicPtr::fetch_byte_add, AtomicPtr::fetch_byte_sub, AtomicPtr::fetch_or, AtomicPtr::fetch_and, AtomicPtr::fetch_xor]
supersedes: [SeqCst by default for everything, Mutex for counters]
legacy-patterns: ["Ordering::SeqCst", "fetch_add(1, SeqCst)", "compare_and_swap("]
category: std
status: curated
---

# `std::sync::atomic` — Ordering by intent

## When this applies

Shared counters/flags/state words across threads. The API surface is `load`/`store`/`fetch_*`/`compare_exchange*` — the hard part is `Ordering`.

## Ordering selection

| Ordering | Meaning | Reach for it |
|---|---|---|
| `Relaxed` | atomic only, no sync edges | pure counters, stop flags that carry no data |
| `Acquire` (load) | reads-after can't reorder before | reader of a produced flag/ptr |
| `Release` (store) | writes-before can't reorder after | publisher of data+flag |
| `AcqRel` | Acquire+Release | read-modify-write (`fetch_*`/`swap`) on data |
| `SeqCst` | total order across all SeqCst ops | proof-of-correctness when unsure (usually the priciest on weak-memory targets, but that's a perf heuristic, not a semantic difference) |

## Modern pattern

```rust
use std::sync::atomic::{AtomicUsize, Ordering};

fn counter() -> usize {
    static HITS: AtomicUsize = AtomicUsize::new(0);
    HITS.fetch_add(1, Ordering::Relaxed) // pure count — Relaxed suffices
}

fn publish_flag() -> bool {
    use std::sync::atomic::AtomicBool;
    static READY: AtomicBool = AtomicBool::new(false);
    // writer: READY.store(true, Release)
    // reader: READY.load(Acquire) sees all data written before the store
    READY.load(Ordering::Acquire)
}
```

1.98 adds `Atomic<T>::from_mut(&mut T) -> &mut Atomic<T>` — reinterpret `&mut` as atomic.

## Legacy pattern to avoid

```rust,ignore
flag.store(true, Ordering::SeqCst); // SeqCst everywhere "to be safe" — pessimizes ARM/RISC
let _ = ctr.compare_and_swap(1, 2, Ordering::SeqCst); // deprecated → compare_exchange
```

## Gotchas

- **The Relaxed trap**: a flag is only Relaxed-safe when it publishes *nothing* — if the flag says "the data behind me is ready", readers can observe the flag before the data → writer needs `Release`, reader `Acquire` (the publish pattern above).
- `fetch_add`/`fetch_sub`/etc return the **old** value — `fetch_add(1, _) == 0` means "first".
- `compare_exchange(expected, new)` — `compare_exchange_weak` may **spuriously fail** (LL/SC loops on ARM): always `loop` on `_weak`.
- `fetch_update` (1.45) packages the CAS loop: `a.fetch_update(Relaxed, Relaxed, |x| Some(x * 2))`. Since 1.95, `update`/`try_update` are the simpler forms for most integer/bool/pointer RMWs: `update(set_order, fetch_order, f)` retries until success, while `try_update(set_order, fetch_order, f)` reports failure instead of spinning forever.
- `Ordering` on `fetch_*` — AcqRel for read-modify-write that both reads and publishes; `Relaxed` when it's just a counter. Since 1.91 `AtomicPtr` also has pointer/byte arithmetic and bit-op fetch variants (`fetch_ptr_add`, `fetch_byte_add`, `fetch_or`, …), which are the correct spelling for pointer RMWs rather than round-tripping through integers.
- `fence(Ordering)` is a separate sync edge — rare; pair with the right atomic op instead.
- `#[repr(align)]`/`AtomicPtr`/`AtomicU64` portability: `AtomicU64` needs 64-bit atomics — `#[cfg(target_has_atomic = "64")]` for `no_std`-portable code.
- `Atomic*` isn't `Clone`/`Copy` — `#[repr(transparent)]` wrappers + `get_mut`/`into_inner` for single-thread phases.
- For `Arc`+`Mutex` alternatives see `sync-poison`; for plain shared values across scoped threads see `thread-scope`.

## Fallback for older Rust (< 1.98)

`Atomic::from_mut` → restructure so the value is atomic from construction (`get_mut`/`into_inner`/`into_raw`/`from_mut` round-trips cover most cases), or `unsafe { &mut *(ptr as *mut AtomicT) }` with an alignment/layout comment. The orderings themselves predate 1.0 — no fallback needed there.
