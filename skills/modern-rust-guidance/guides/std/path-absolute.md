---
id: path-absolute
title: "path::absolute + fs::set_times — recent std::path/fs additions"
since: "1.99"
edition: any
keywords: [path::absolute, canonicalize, set_times, set_times_nofollow, FileTimes, PathBuf, relative path]
supersedes: [canonicalize for non-existent paths, cwd.join normalization]
legacy-patterns: ["fs::canonicalize", "env::current_dir().join("]
category: std
status: curated
---

# `std::path::absolute` (1.79) & `std::fs::set_times` (1.99)

## When this applies

Making a relative path absolute **without requiring it to exist** — `canonicalize` errors on missing files; `absolute` doesn't touch the filesystem (except `cwd()`).

## Modern pattern

```rust
fn anchor(p: &std::path::Path) -> std::io::Result<std::path::PathBuf> {
    // lexical join with cwd; "a/../b" stays unnormalized — that's documented
    std::path::absolute(p)
}
```

```rust
fn touch_times(p: &std::path::Path) -> std::io::Result<()> {
    let times = std::fs::FileTimes::new()
        .set_accessed(std::time::SystemTime::now());
    std::fs::set_times(p, times) // set_times_nofollow for symlink itself
}
```

## Legacy pattern to avoid

```rust,ignore
fs::canonicalize(p) // errors if p doesn't exist; resolves symlinks (maybe unwanted)
env::current_dir()?.join(p) // same as absolute() minus edge cases ("..", prefixes)
```

## Fallback for older Rust (< 1.79)

`current_dir().join(p)` is close; `canonicalize` when you *do* want symlink+existence resolution.

## Gotchas

- **`absolute` does NOT normalize**: `.`/`..` components survive (documented, deliberate — normalization would be wrong across symlinks). `canonicalize` still owns that job.
- On Windows, `absolute` resolves prefix/`\\?\` forms — results differ from naive join.
- `set_times` takes `FileTimes` — you can set accessed/modified/created (platform-dependent; `set_modified`/`set_accessed` widely supported, `created` isn't).
- `set_times_nofollow` hits the symlink itself (like `lutimes`); `set_times` follows.
- Still `io::Result` — `cwd()` can fail (deleted cwd, perms).
