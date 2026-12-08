---
id: allocator-api
title: "std::alloc::Allocator — custom allocators for Vec/Box"
since: "1.100"
edition: any
keywords: [allocator, Allocator, Global, System, Box::new_in, Vec::new_in, with_capacity_in, from_raw_in, from_non_null_in, into_raw_with_allocator, into_non_null_with_allocator, from_raw_parts_in, from_parts_in, into_raw_parts_with_allocator, into_parts_with_allocator, custom allocator, custom allocators, arena, alloc, Layout::for_value, core::alloc::Layout::for_value_raw, Layout::align_to, Layout::pad_to_align, Layout::extend, Layout::repeat, Layout::repeat_packed, Layout::extend_packed, Layout::dangling_ptr]
supersedes: [allocator_api2 crate, #[global_allocator] for per-object allocation]
legacy-patterns: ["allocator_api2::", "#[global_allocator]"]
category: std
status: curated
---

# `std::alloc::Allocator`

## When this applies

Per-container allocator selection: arenas, bump allocators, tracking/instrumented heaps, embedded fixed pools. Foundation of the "Allocators" roadmap — the trait and `Vec`/`Box` integration are stable; more collections follow later.

## Modern pattern

```rust
use std::alloc::{Allocator, Global, Layout, System};

// Two stable built-in allocators:
fn demo() {
    let v: Vec<u8> = Vec::new_in(Global); // routes through #[global_allocator]
    let b = Box::new_in(42u64, System); // direct OS malloc, bypasses #[global_allocator]
    let _ = (v, b);
}

// Custom allocator: unsafe impl with allocate/deallocate.
struct Counting;
unsafe impl Allocator for Counting {
    fn allocate(&self, layout: Layout) -> Result<std::ptr::NonNull<[u8]>, std::alloc::AllocError> {
        System.allocate(layout)
    }
    unsafe fn deallocate(&self, ptr: std::ptr::NonNull<u8>, layout: Layout) {
        unsafe { System.deallocate(ptr, layout) }
    }
}

fn make() -> Vec<u32, Counting> {
    Vec::with_capacity_in(8, Counting)
}
```

`Rc<T, A>`/`Arc<T, A>` themselves implement `Allocator` — sub-allocations can share a smart pointer's allocator.

## Legacy pattern to avoid

```rust,ignore
// allocator_api2::Allocator        // polyfill crate — obsolete
// #[global_allocator] switched per subsystem? Wrong tool —
// global_allocator is process-wide; *_in constructors are per-object.
```

## Fallback for older Rust (< 1.100)

`allocator-api2` crate (same API surface), or `bumpalo`/`typed-arena` for arena use cases — both still fine when you need their extra features.

## Gotchas

- **Only `Vec` and `Box` take `*_in` today** (`Vec::new_in`, `with_capacity_in`, `from_raw_parts_in`; `Box::new_in`, `from_raw_in`, …). `HashMap`/`BTreeMap`/etc. lack stable `_in` constructors — check before designing around them.
- `unsafe impl Allocator` contract: memory stays valid until `deallocate` with the *same* `Layout`; handle alignment and zero-size edge cases; `allocate_zeroed`, `grow`, `shrink` have provided methods.
- `Global` vs `System`: `Global` forwards to whatever `#[global_allocator]` is installed (default `System`); `System` always talks to the OS allocator directly.
- `Allocator: Clone`-friendly by convention — allocators are handles, not owners; don't put per-allocation state inside them.
- `Layout` has safe constructors/helpers for the arithmetic: `for_value`/`for_value_raw`, `align_to`, `pad_to_align`, `extend`/`extend_packed`, `repeat`/`repeat_packed`, and `dangling_ptr`. Use them instead of open-coding size/align calculations when building allocator backends.
