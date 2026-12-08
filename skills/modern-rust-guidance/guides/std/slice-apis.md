---
id: slice-apis
title: "Slice APIs: first_chunk, chunks_exact, split — the typed-subset toolkit"
since: "1.88"
edition: any
keywords: [slice, first_chunk, split_first_chunk, chunks_exact, windows, array_windows, subslice_range, split_at, array_chunks, each_ref, each_mut, as_mut_slice, as_chunks, as_chunks_mut, as_chunks_unchecked, as_chunks_unchecked_mut, as_rchunks, as_rchunks_mut, rchunks]
supersedes: [manual len checks + indexing, itertools chunks]
legacy-patterns: ["&s[0..4]", "s.split_at(4)", "itertools::Itertools::chunks", "lane * ", " * 4.."]
category: std
status: curated
---

# Slice APIs (current set)

## When this applies

Parsing fixed headers, batching, sliding windows — typed access without index math.

## Modern pattern

```rust
fn parse(pkt: &[u8]) -> Option<([u8; 4], &[u8])> {
    let (magic, rest): (&[u8; 4], &[u8]) = pkt.split_first_chunk()?; // 1.77
    Some((*magic, rest))
}

fn header(s: &[u8]) -> Option<&[u8; 16]> {
    s.first_chunk() // typed array ref, None if short
}

fn batches(s: &[u8]) -> impl Iterator<Item = &[u8]> {
    s.chunks_exact(4) // whole chunks; .remainder() for the tail
}
```

`windows(n)` for overlapping slides, `array_windows::<N>()` (1.94) for overlapping slides with typed `&[T; N]` items, `rchunks`/`rchunks_exact` from the back, and `split`/`split_at`/`split_first`/`split_last` for partitioning. `slice::subslice_range` (1.98) recovers the `Range<usize>` of a subslice without pointer subtraction.

On **arrays** (`[T; N]`, not slices), `as_chunks::<K>()`/`as_chunks_mut::<K>()` (1.88) return a `(&[[T; K]], &[T])` / `(&mut [[T; K]], &mut [T])` pair — typed chunks with no `try_into()`, remainder in `.1`:

```rust
fn copy_as_chunks() {
    let bytes = [0u8; 16];
    let mut out = [0u8; 16];
    for (src, dst) in bytes.as_chunks::<4>().0.iter().zip(out.as_chunks_mut::<4>().0.iter_mut()) {
        let v = i32::from_le_bytes(*src); // *src is [u8; 4] — no try_into().unwrap()
        *dst = v.to_le_bytes();
    }
}
```

Pick by receiver type: `&[T]` (unknown length) → `chunks_exact(K)` yields `&[T]` chunks + `.remainder()`; `[T; N]` → `as_chunks::<K>().0` yields `&[[T; K]]` chunks + `.1` tail. Element-level lanes (`a[i]`, `out[i]`) → plain `.iter()`/`.iter_mut()` zips, not 1-chunks.

## Legacy pattern to avoid

```rust,ignore
if pkt.len() >= 4 {
    let magic = &pkt[0..4]; // untyped slice, manual bounds ceremony
    let rest = &pkt[4..];
}
```

## Fallback for older Rust (< 1.77)

`split_first_chunk` → `split_at(N)` + `try_into()` for the array view; `first_chunk` → `s.get(..N).and_then(TryInto::try_into)` or `slice::array_chunks` — wait, `array_chunks` (the `[u8; N]` iterator) is **unstable**; `try_into().ok()` on `&s[..N]` is the stable path.

## Gotchas

- `first_chunk::<N>`/split variants give `&[T; N]` — array refs: `.len()` const, `TryFrom` not needed. Arrays also have `each_ref`/`each_mut` (1.91) for elementwise reference projection and `as_mut_slice` for mutable array-to-slice viewing.
- `chunks_exact` silently **drops the tail** — grab `.remainder()` or use `chunks` for the partial last group.
- `array_chunks`/`map_windows`/`iter::next_chunk` are still unstable as of 1.100 — don't emit them; `chunks_exact` + `try_into()` on slices, or `as_chunks` on arrays, cover it.
- `as_chunks`/`as_chunks_mut` are `[T]` methods — call them through auto-deref on arrays, `Vec`, or slices. Their advantage over `chunks_exact` is typed `&[T; K]` chunks rather than receiver exclusivity. The result is a `(chunks, remainder)` **pair**, not an iterator — `.0.iter()` for the common case.
- Rewriting the `s[i * W .. i * W + W]` lane idiom is **codemod-scale**, not a sed: bind sources vs destinations to distinct names, remember `for` pattern names don't auto-deref (`*elem.method()` derefs the method result — write `elem.method()`), and check every zip's pairing + bound against the original loop.
- `array_windows` often infers `N` from destructuring: `.array_windows().any(|[a, b]| a == b)`; use `.windows(n)` when the length is runtime data.
- `subslice_range`/`str::substr_range` (1.98) return `Option<Range<usize>>` — replace `unsafe` pointer arithmetic when mapping a borrowed part back to the parent.
- `split_at` panics past len — `split_at_checked` (1.80)/`split_first` for fallible.
- `flatten()` on `&[&[T]]` needs element `Borrow<[T]>` (e.g. `Vec<Vec<T>>` → `[T]`); `concat`/`join` for owned.
