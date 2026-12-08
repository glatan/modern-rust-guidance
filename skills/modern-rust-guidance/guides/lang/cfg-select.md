---
id: cfg-select
title: "cfg_select! — std replacement for most cfg-if uses"
since: "1.95"
edition: any
keywords: [cfg_select, unreachable_cfg_select_predicates, cfg-if, conditional compilation, cfg, target_os, target_pointer_width]
supersedes: [cfg-if crate for new code, nested cfg attributes]
legacy-patterns: ["cfg_if::cfg_if!", "cfg-if ="]
category: lang
status: curated
---

# `std::cfg_select!` (1.95)

## When this applies

Choosing one implementation by compile-time configuration — OS/architecture fallbacks, feature-specific shims, or a final "unsupported platform" arm. Before 1.95 this usually meant the `cfg-if` crate or deeply nested `#[cfg]` items.

## Modern pattern

```rust
fn platform_name() -> &'static str {
    std::cfg_select! {
        windows => "windows",
        unix => "unix",
        _ => "other",
    }
}
```

Item position works too:

```rust
std::cfg_select! {
    target_pointer_width = "64" => {
        pub type Word = u64;
    }
    target_pointer_width = "32" => {
        pub type Word = u32;
    }
    _ => {
        compile_error!("unsupported pointer width");
    }
}
```

The first arm whose predicate is true is selected; `_` is the fallback arm. Unlike `cfg-if`, arms do **not** use a leading `#`/`=>` block macro shape learned from older examples — check the exact `cfg_select!` syntax.

## Legacy pattern to avoid

```rust,ignore
cfg_if::cfg_if! {
    if #[cfg(windows)] {
        fn name() -> &'static str { "windows" }
    } else {
        fn name() -> &'static str { "not windows" }
    }
}
```

## Fallback for older Rust (< 1.95)

Keep `cfg-if` or plain `#[cfg]`-annotated items. Do not replace nested `#[cfg]` mechanically when the cfg matrix is easier to audit as independent items.

## Gotchas

- `cfg_select!` is a **std macro**, not new syntax for `cfg`; predicates use the same language as `#[cfg(...)]`.
- A trailing `_` arm is required for fallbacks: if no predicate matches, expansion is a compile error (`none of the predicates ... evaluated to true`), not an empty expansion.
- `unreachable_cfg_select_predicates` (1.99) warns when an earlier arm makes a later one unreachable.
- `cfg-if` is not harmful in existing code; replace it when touching the cfg matrix or when avoiding a new dependency matters. See `crates/crate-replacements`.
