---
id: addr-of
title: "ptr::addr_of! / addr_of_mut! — raw pointers without &T"
since: "1.51"
edition: any
keywords: [addr_of, raw pointer, unsafe, packed, uninitialized, field offset, strict provenance]
supersedes: [&x as *const _, &mut x as *mut _ for projection]
legacy-patterns: ["as *const", "as *mut", "&x as *const"]
category: std
status: curated
---

# `addr_of!` / `addr_of_mut!`

## When this applies

Building a raw pointer to a *place expression* — struct fields, array elements, `(*ptr).field` projections — where creating an intermediate `&T` would be unsound or UB: `repr(packed)` fields, `MaybeUninit` fields, not-yet-valid memory.

## Modern pattern

```rust
#[repr(packed)]
struct P {
    a: u8,
    b: u32,
}

fn addr_of_field(p: &P) -> *const u32 {
    // &p.b would create an unaligned reference — instant UB.
    std::ptr::addr_of!(p.b)
}
```

```rust
fn write_field(base: *mut [u32; 4]) {
    unsafe {
        // Project through the raw pointer without ever making &T.
        let slot = std::ptr::addr_of_mut!((*base)[1]);
        slot.write(7);
    }
}
```

`&raw const x` / `&raw mut x` (1.82) is the newer *operator* spelling — equivalent; `addr_of!` remains fine and reads better in macros.

## Legacy pattern to avoid

```rust,ignore
let raw = &p.b as *const u32;         // unaligned &u32 → UB on packed
let raw = &(*base)[1] as *const _;    // &MaybeUninit<[u32;4]> field: UB-ish
```

## Fallback for older Rust (< 1.51)

`&x as *const T` — only sound when the place is initialized, aligned, and the reference is genuinely allowed.

## Gotchas

- The macro returns a **raw pointer directly** — no `&` is materialized, which is the entire soundness argument. `&raw` operators do the same.
- `addr_of!` accepts *place expressions*: `x`, `x.f`, `x[i]`, `*p`, `(*p).f` — not arbitrary value expressions.
- Provenance: the result keeps `x`'s provenance — pointer-arithmetic uses `ptr.add`/`offset`, never round-trip through `usize` unless you must (`without_provenance`/`with_exposed_provenance` since 1.84 for the strict-provenance APIs).
- For `packed` structs prefer `read_unaligned`/`write_unaligned` on the field pointer — `addr_of!` gets you the pointer, alignment rules still apply when dereferencing.
