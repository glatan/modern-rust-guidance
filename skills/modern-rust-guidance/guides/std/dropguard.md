---
id: dropguard
title: "std::mem::DropGuard — run a closure on every exit path"
since: "1.100"
edition: any
keywords: [DropGuard, RAII, guard, defer, cleanup, rollback, transaction, Drop]
supersedes: [scopeguard, defer, manual Drop impls, mem::forget hacks]
legacy-patterns: ["scopeguard::guard", "defer!", "mem::forget(", "impl Drop for"]
category: std
status: curated
---

# `std::mem::DropGuard`

## When this applies

"Run this cleanup no matter how we exit — early return, `?`, panic." One-off RAII without writing a wrapper struct: temp files, rollback/transaction-style APIs, restoring mutated state.

## Modern pattern

`DropGuard::new(value, closure)` wraps `value`, derefs to it, and on drop calls `closure(value)` (consuming it). `DropGuard::dismiss(guard)` defuses it and returns the value.

```rust
use std::mem::DropGuard;
use std::num::ParseIntError;

/// Push every parseable string; on any failure `nums` is untouched.
fn parse_all(nums: &mut Vec<u32>, strings: &[&str]) -> Result<(), ParseIntError> {
    let len = nums.len();
    let mut nums = DropGuard::new(nums, move |nums| nums.truncate(len));

    for s in strings {
        nums.push(s.parse()?); // ? → guard rolls back via DerefMut'd Vec
    }
    DropGuard::dismiss(nums); // success: keep mutations
    Ok(())
}
```

```rust
use std::mem::DropGuard;
use std::path::PathBuf;

fn scratch() -> std::io::Result<()> {
    let path = PathBuf::from("/tmp/mrg-scratch");
    let guard = DropGuard::new(path, |p| {
        let _ = std::fs::remove_file(p); // consumed by move
    });
    std::fs::write(&*guard, b"data")?;
    Ok(()) // drop runs cleanup even if write failed
}
```

## Legacy pattern to avoid

```rust,ignore
// struct ScratchFile(PathBuf); impl Drop for ScratchFile { ... } // 15 lines
// scopeguard::guard(path, |p| fs::remove_file(p)) // external crate
// mem::forget(file_on_success) // leaks closure captures, loses the value
```

## Fallback for older Rust (< 1.100)

`scopeguard` crate (same `guard(value, fn)` shape — minimal migration), or a small local RAII struct.

## Gotchas

- **`dismiss` is an associated function, not a method**: `DropGuard::dismiss(g)`, not `g.dismiss()`. This is deliberate: `DropGuard` implements `Deref`/`DerefMut` to `T`, and an inherent `g.dismiss()` method would shadow or collide with a same-named method on the wrapped type. It is the smart-pointer API idiom also seen in `Arc::clone`/`ManuallyDrop::into_inner`.
- The closure is `FnOnce(T)` — it *consumes* the wrapped value; perfect for `remove_file(path)`-style cleanup, wrong shape if cleanup must leave the value usable (share via `Rc`/`&mut` as `T` instead — `DropGuard<&mut Vec<T>, _>` as in the example).
- Runs during panic unwinding: keep cleanup infallible — a panic inside the drop closure aborts the process.
- Dismissing drops the closure's captured variables (per docs) — `mem::forget` would leak them; prefer `dismiss`.
