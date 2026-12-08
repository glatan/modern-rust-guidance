---
id: fs-exists
title: "std::fs::exists — Result-returning existence check"
since: "1.81"
edition: any
keywords: [fs::exists, Path::exists, file exists, TOCTOU, io::Result, File::lock, File::unlock, File::try_lock, File::try_lock_shared, try_lock, lock_shared]
supersedes: [Path::exists for correctness-sensitive checks]
legacy-patterns: [".exists()", "try_exists"]
category: std
status: curated
---

# `std::fs::exists`

## When this applies

Checking path existence where an `Err` (permissions, dangling symlink loop, IO failure) must not be silently treated as "doesn't exist".

## Modern pattern

```rust
fn usable(p: &std::path::Path) -> std::io::Result<bool> {
    match std::fs::exists(p)? {
        true => Ok(true),
        false => Ok(false),
    }
}
```

`fs::exists` returns `io::Result<bool>` — `Err` on permission denied / metadata failures instead of `Path::exists`'s silent `false`.

## Legacy pattern to avoid

```rust,ignore
if p.exists() { // swallows errors: EACCES looks exactly like ENOENT
    open(p)
}
```

`Path::exists` is `bool`-returning — errors become `false`. Fine for "is it there, don't care why" probes; wrong for decisions.

## Fallback for older Rust (< 1.81)

`p.try_exists()` is still unstable; match `fs::metadata(p)`: `Ok(_) => true, Err(e) if e.kind() == NotFound => false, Err(e) => Err(e)`.

## Gotchas

- **TOCTOU is unchanged** — the file can disappear between `exists` and `open`; use the result for decisions, not guarantees. `File::open` + matching `NotFound` remains the robust pattern when you'll open anyway.
- `fs::exists` follows symlinks (it's `metadata`-based); for the link itself use `symlink_metadata` matching.
- Not the same as `is_file`/`is_dir`/`is_symlink` — those are still `bool` and still error-blind; `fs::exists` only answers "exists or not".
- `Path::try_exists` exists on nightly — `fs::exists` is the stable spelling; prefer it so code works on stable.
- Since 1.89 `File` has stable OS-level advisory locks: `lock()`, `lock_shared()`, `try_lock()`/`try_lock_shared()`, `unlock()` (nightly-only `file_lock` before). Locks are per-handle — they don't stop other processes' uncooperative writes.
