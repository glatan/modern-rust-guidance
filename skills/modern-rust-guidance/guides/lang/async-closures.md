---
id: async-closures
title: "async closures and the AsyncFn* traits"
since: "1.85"
edition: any
keywords: [async closure, AsyncFn, AsyncFnMut, AsyncFnOnce, async fn trait, callback]
supersedes: [closure returning boxed future, |x| async move workarounds]
legacy-patterns: ["-> Pin<Box<dyn Future", "Fn() -> Fut where Fut: Future"]
category: lang
status: curated
---

# Async closures

## When this applies

Passing an async operation as a value: retry loops, `StreamExt::then`, `and_then`-style combinators, callbacks that `.await`, storing a "do X later" operation.

## Modern pattern

```rust
async fn fetch(id: u32) -> u32 { id }

async fn retry<F>(mut op: F) -> u32
where
    F: for<'a> AsyncFnMut(&'a u32) -> u32,
{
    let mut n = 0;
    op(&n).await + op(&n).await
}

async fn demo() -> u32 {
    let base = 1u32;
    let op = async move |x: &u32| fetch(base + *x).await; // captures `base`
    op(&2).await + op(&3).await
}
```

`async |args| body` creates a closure implementing the new `std::ops::{AsyncFn, AsyncFnMut, AsyncFnOnce}` traits — all in the prelude since 1.85, all editions.

## Legacy pattern to avoid

```rust,ignore
// Old workaround: plain closure returning a future.
// Fails to express futures that borrow captured environment —
// required Box<dyn Future> + manual 'static workarounds.
let op = |x: &u32| async move { fetch(*x).await };
```

The workaround still compiles and remains fine for non-capturing cases, but bounds written as `F: Fn(A) -> Fut, Fut: Future<Output = T>` cannot express *lending* async fns.

## Fallback for older Rust (< 1.85)

`F: Fn(A) -> Fut + Send, Fut: Future<Output = T>` bounds; box the future when the closure must borrow: `move |x| Box::pin(async move { ... })` (needs `async` boxing or `async_trait` for trait methods).

## Gotchas

- The returned future **borrows the closure** (lending) — this is the feature. `AsyncFn` is a supertrait-style bound over `Fn`, so an `async` closure also satisfies `Fn(A) -> impl Future`-shaped bounds that don't need lending.
- `AsyncFnOnce` = `asyncFnOnce`, consumes captures via `async move`.
- Generic bound spelling: `F: AsyncFn(A) -> T` desugars to `AsyncFn(A, Output = T)`; write `for<'a> AsyncFn(&'a A)` when args are borrowed.
- In trait position, an `async fn` method + `#[async_trait]` is still the compat story; prefer `AsyncFn*` bounds for closures and `impl AsyncFn` args over `async_trait` where possible.
