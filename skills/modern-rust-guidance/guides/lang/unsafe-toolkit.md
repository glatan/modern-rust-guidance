---
id: unsafe-toolkit
title: "Modern unsafe surface: &raw, NonNull, MaybeUninit, UnsafeCell, provenance"
since: "1.100"
edition: any
keywords: [unsafe, &raw, addr_of, NonNull, NonNull::new, NonNull::from_ref, NonNull::from_mut, NonNull::expose_provenance, MaybeUninit, UnsafeCell, UnsafeCell::replace, strict provenance, exposed, without_provenance, assume_init, as_ref_unchecked, as_mut_unchecked, size_of_val_raw, align_of_val_raw, swap_nonoverlapping, Box::as_ptr, as_mut_ptr, as_array, as_mut_array, offset_from_unsigned, byte_offset_from_unsigned, with_exposed_provenance, ptr::with_exposed_provenance_mut]
supersedes: [&x as *const, mem::uninitialized, ptr::read_unaligned on aligned data]
legacy-patterns: ["mem::uninitialized", "&x as *const T", "ptr as usize", "assume_init("]
category: lang
status: curated
---

# `unsafe` — the 1.100-era toolkit

## When this applies

Real `unsafe` — FFI, intrusive structures, performance kernels. (Not "I can't figure out the borrow checker" — restructure first.)

## The modern surface

```rust
use std::mem::MaybeUninit;
use std::ptr::NonNull;

fn raw_ops(x: &mut u32, init: &mut MaybeUninit<[u32; 4]>) {
    let p: *mut u32 = &raw mut *x; // 1.82 — no &mut materialized (addr_of! twin)
    unsafe {
        p.write(1); // raw ptr writes don't need a reference
    }
    let nn = NonNull::new(p).unwrap();
    unsafe {
        // strict provenance (1.84): pointer<->int only via the explicit APIs
        let addr = nn.expose_provenance(); // NonNull -> usize
        let _back = NonNull::<u32>::without_provenance(addr); // usize -> NonNull
    }
    unsafe {
        // MaybeUninit element init — addr_of_mut! projects through, no &mut
        std::ptr::addr_of_mut!((*init.as_mut_ptr())[0]).write(5);
    }
}
```

`UnsafeCell::replace`/`as_ref_unchecked`/`as_mut_unchecked` (1.100) — the only legal `&mut`-from-`&UnsafeCell` paths.

## The rules that matter

- **`&raw const`/`&raw mut`** or `ptr::addr_of!` — never `&x as *const` for projections (unaligned/uninit fields make `&` instant UB). See `addr-of`.
- **`MaybeUninit<T>`** for uninitialized — `mem::uninitialized()` was UB (deprecated); `assume_init()` requires full init.
- **`NonNull<T>`** over `*mut T` for "never null" — enables `Option<NonNull>` niche; `NonNull::dangling()` for empty. Since 1.89 prefer `NonNull::from_ref`/`from_mut` when the input is already a reference, rather than `new(ptr).unwrap()`.
- **Provenance**: `ptr.with_exposed_provenance(addr)`/`without_provenance`/`expose_provenance` (1.84) — int-ptr round-trips lose provenance; `map_addr`/`wrapping_add` on pointers keep it.
- `(*const T).as_ref_unchecked()`/`(*mut T).as_mut_unchecked()` (1.95) — `&*ptr` spelled as a method, still `unsafe`.
- `Box::as_ptr`/`Box::as_mut_ptr` (1.98) — raw pointer out of a `Box` **without** consuming it; `into_raw` remains the consuming version. For memory later reclaimed, prefer `Box::into_non_null` (1.99)/`into_raw` over `Box::leak`; `leak` is for program-lifetime leaks, not round-trip ownership.
- `mem::size_of_val_raw`/`align_of_val_raw` (1.99) — DST metadata questions (`size_of_val` needs `&T`; `_raw` works on raw pointees).
- `ptr::swap_nonoverlapping(x, y, n)` (1.27, `const` 1.88) — typed `ptr::swap` for `n` elements; `copy_nonoverlapping` stays the memcpy.
- **`UnsafeCell`** is the only legal interior-mut-through-`&` — `Cell`/`RefCell`/`Mutex` wrap it; `UnsafeCell::as_mut_unchecked` (1.100) replaces `&mut *cell.get()`.
- **`unsafe_op_in_unsafe_fn`** (edition 2024: **warn-by-default**): `unsafe fn` bodies still need `unsafe {}` blocks — the lint separates "unsafe signature" from "unsafe operations".
- **Valid references**: `&T`/`&mut T` are *always* aliasing-promises — a `&mut` derived from a pointer that aliases another `&` is UB regardless of use.

## Legacy pattern to avoid

```rust,ignore
let p = &x as *const _;               // ref materialized — UB on packed/uninit
let x: T = mem::uninitialized();      // UB immediately
let p2 = (p as usize + 4) as *mut _;  // provenance lost through the int
```

## Gotchas

- `unsafe` blocks don't make broken code work — they unlock APIs; the *proof obligation* is on you.
- `unsafe_op_in_unsafe_fn` fires (warn) in edition 2024 — wrap each unsafe op in `unsafe {}` inside `unsafe fn` bodies; keep blocks tight so safe code can't hide in them.
- `MaybeUninit` on arrays: `uninit_array`/`write_slice`/`assume_init_read` family — `spare_capacity_mut` (1.60) hands you `&mut [MaybeUninit<T>]` on Vec.
- Miri (`cargo miri test`) runs the UB checker — run it on `unsafe` code paths; the sanitizers (`-Zsanitizer`) are nightly-only.
- `std::ptr` free functions (`read`/`write`/`read_unaligned`/`swap`) operate on raw pointers directly — no `&` materialization.
- FFI `extern` is a separate guide (`cstr`); `#[unsafe(no_mangle)]` is in `edition-2024-details`.

## Fallback for older Rust (< 1.100)

For pre-1.84 provenance APIs (`ptr::without_provenance`/`with_exposed_provenance`) → the plain `as` cast (it keeps *exposed* provenance — sound, just more permissive than needed; only a problem if you later deref a pointer you claimed was opaque). `&raw const`/`&raw mut` (1.82) → `addr_of!`/`addr_of_mut!` (1.51). `MaybeUninit`/`spare_capacity_mut` (1.60) → `set_len` after manual init — document why the write can't be observed mid-way. Everything else is older than these floors.
