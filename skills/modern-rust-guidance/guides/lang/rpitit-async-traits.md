---
id: rpitit-async-traits
title: "async fn in traits (AFIT/RPITIT) vs #[async_trait]"
since: "1.75"
edition: any
keywords: [async fn trait, RPITIT, AFIT, async_trait, dyn Trait, Send bound, impl Trait]
supersedes: [async_trait crate for common cases]
legacy-patterns: ["#[async_trait]", "Pin<Box<dyn Future"]
category: lang
status: curated
---

# `async fn` directly in traits

## When this applies

Trait methods that are async. Since 1.75, `async fn` in trait definitions and impls is stable — `#[async_trait]` is no longer required for the common cases.

## Modern pattern

```rust
trait Store {
    async fn get(&self, key: &str) -> Option<String>;
    async fn put(&self, key: &str, value: String);
}

struct Mem;

impl Store for Mem {
    async fn get(&self, key: &str) -> Option<String> {
        Some(format!("v:{key}"))
    }
    async fn put(&self, _key: &str, _value: String) {}
}
```

Return-position `impl Trait` in trait position (RPITIT) works the same way — `fn get(&self) -> impl Future<Output = Option<String>>` is what `async fn` desugars to.

## Legacy pattern to avoid

```rust,ignore
// #[async_trait]
// trait Store { async fn get(&self, k: &str) -> Option<String>; }
// expands to -> Pin<Box<dyn Future<Output = _> + Send + 'async_trait>>
```

`#[async_trait]` still has legitimate uses (see gotchas) — but don't add it reflexively to new code.

## Fallback for older Rust (< 1.75)

`#[async_trait]` crate, or hand-rolled `fn -> Pin<Box<dyn Future<...> + Send>>`.

## Gotchas

- **`Send` is not implied.** `async_trait` made futures `Send` by default; `async fn` in a trait desugars to `impl Future` with no `Send`. Callers spawning the future (`tokio::spawn`) may need `Send` — write the bound explicitly:

```rust
use std::future::Future; // pre-2024 editions need this (Future is prelude only in 2024)

trait StoreSend {
    fn get(&self, key: &str) -> impl Future<Output = Option<String>> + Send;
}
```

- **Not dyn-compatible**: like all `impl Trait` returns, `async fn` in traits makes the trait non-object-safe. For `Arc<dyn Store>` you need `trait_variant::make` (generates a boxed-future variant) or explicit `Pin<Box<dyn Future>>` methods.
- `async fn` in traits works in `core`/`no_std` — no allocation is forced, unlike boxed futures.
- `trait_variant` crate (by the async working group) is the modern answer when you need both native async fn AND dyn compat — evaluate it before reaching back to `async_trait`.
