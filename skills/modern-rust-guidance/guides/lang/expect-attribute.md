---
id: expect-attribute
title: "#[expect] over #[allow] for temporary lint suppressions"
since: "1.81"
edition: any
keywords: [expect, allow, lint, suppression, dead_code, clippy, unfulfilled_lint_expectations]
supersedes: [blanket #[allow]]
legacy-patterns: ["#[allow(dead_code)]", "#![allow(", "#[allow(clippy::"]
category: lang
status: curated
---

# `#[expect]` vs `#[allow]`

## When this applies

Suppressing a rustc or Clippy lint where you *expect* the lint to fire — feature-gated code, platform-specific code, temporarily unused items, work-in-progress APIs.

## Modern pattern

`#[expect(lint)]` behaves like `#[allow]` but emits `unfulfilled_lint_expectations` when the lint **stops firing** — so the suppression cleans itself up when the cause disappears:

```rust
#[expect(dead_code)] // used only under cfg(feature = "metrics")
fn record_metric(name: &str, value: u64) {
    let _ = (name, value);
}
```

If `record_metric` becomes used (feature enabled permanently, call site added), rustc warns that the `expect` is now unfulfilled — an `#[allow]` would rot silently forever.

```rust
#[expect(clippy::too_many_arguments)] // external callback signature, not our choice
fn register(a: u8, b: u8, c: u8, d: u8, e: u8, f: u8, g: u8, h: u8) {
    let _ = (a, b, c, d, e, f, g, h);
}
```

## Legacy pattern to avoid

Blanket `#[allow(dead_code)]` / `#![allow(unused)]` at crate root — suppressions accumulate and hide real findings.

## Fallback for older Rust (< 1.81)

`#[allow]` is the only option; add a comment noting why it exists.

## Gotchas

- **Wrong tool for permanent suppressions**: if the lint will legitimately fire forever (e.g. FFI-required signatures), `#[expect]` produces a perpetual warning — use `#[allow]` there.
- An unfulfilled expectation fires at compile end as `unfulfilled_lint_expectations`, not at the attribute site — search the lint name, not the line number.
- `#[expect]` on code inside a lint-suppressed *parent* may go unfulfilled. Since 1.100 this is relaxed for `#[expect(dead_code)]` under a dead-code parent diagnostic; other lints can still surprise.
- Prefer narrow scope: `#[expect]` on the single item, never `#![expect]` at crate root.
