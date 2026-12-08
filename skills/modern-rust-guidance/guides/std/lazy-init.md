---
id: lazy-init
title: "std::sync::{LazyLock, OnceLock} replaces lazy_static/once_cell"
since: "1.80"
edition: any
keywords: [static, lazy, LazyLock, OnceLock, LazyCell, OnceCell, global state, initialization, LazyLock::get, LazyLock::get_mut, LazyLock::force_mut, LazyCell::get, LazyCell::get_mut, LazyCell::force_mut]
supersedes: [lazy_static, once_cell, ctor, static mut init]
legacy-patterns: ["lazy_static!", "once_cell::sync", "static mut", "ctor::ctor"]
category: std
status: curated
---

# Lazy static initialization in std

## When this applies

`static` values that need runtime computation (regex, lookup tables, config read once), or one-time global state set during init.

- `LazyLock<T>` — `static` with implicit first-deref init (**1.80**)
- `OnceLock<T>` — `static` with explicit `set`/`get_or_init` (**1.70**)
- `LazyCell` (**1.80**) / `OnceCell` (**1.70**) — the `!Sync` twins for `thread_local!`/single-threaded use

## Modern pattern

```rust
use std::collections::HashMap;
use std::sync::{LazyLock, OnceLock};

// Implicit init on first deref — closest to lazy_static!.
static ROUTES: LazyLock<HashMap<&'static str, u32>> =
    LazyLock::new(|| HashMap::from([("/", 0), ("/health", 1)]));

// Explicit one-time init — closest to once_cell.
static CONFIG: OnceLock<String> = OnceLock::new();

fn init() {
    CONFIG.get_or_init(|| std::env::var("MODE").unwrap_or("dev".into()));
    let home = ROUTES.get("/"); // initializes ROUTES here
    let _ = home;
}
```

## Legacy pattern to avoid

```rust,ignore
// lazy_static! { static ref ROUTES: HashMap<...> = ...; }
// once_cell::sync::Lazy<...> / once_cell::sync::OnceCell
// static mut CONFIG: Option<String> = None; // unsafe AND wrong
```

`lazy_static` and `once_cell` are complete in std — do not add either as a dependency in new code.

## Fallback for older Rust (< 1.70)

`once_cell` crate (std types are its direct descendants). On 1.70–1.79 use `OnceLock`; `LazyLock` lands at 1.80.

## Gotchas

- **`static LazyLock` can't capture**: `LazyLock::new` in `static` position needs a concrete `F` — unnameable closure types force the default `fn() -> T`, so only non-capturing closures/fn items work there. For captured init, use `OnceLock::get_or_init` inside a function where inference can name the type.
- `OnceLock` is set-once: a second `set` returns `Err`. `get_or_init` races are resolved internally (winner's value is kept); `get_or_try_init` is still unstable — roll `match` manually.
- 1.94 added non-initializing access/mutation: `LazyLock::get`/`LazyCell::get` return `Option<&T>` without forcing init, and `get_mut`/`force_mut` cover exclusive-access phases. 1.96 added `From<T>` for already-computed values.
- `LazyLock` initializer panics poison the instance: the panic propagates, and every later access panics with “previously been poisoned” instead of retrying. Don't panic in initializers for recoverable global state.
- Still prefer `const` when the value is const-computable — lazy init allocates at first use, `const` costs nothing.
