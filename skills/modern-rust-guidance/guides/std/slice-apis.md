---
id: slice-apis
title: "Slice APIs: first_chunk, chunks_exact, split — the typed-subset toolkit"
since: "1.77"
edition: any
keywords: [slice, first_chunk, split_first_chunk, chunks_exact, windows, split_at, array_chunks, rchunks]
supersedes: [manual len checks + indexing, itertools chunks]
legacy-patterns: ["&s[0..4]", "s.split_at(4)", "itertools::Itertools::chunks"]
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

`windows(n)` for overlapping slides, `rchunks`/`rchunks_exact` from the back, `split`/`split_at`/`split_first`/`split_last` for partitioning.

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

- `first_chunk::<N>`/split variants give `&[T; N]` — array refs: `.len()` const, `TryFrom` not needed.
- `chunks_exact` silently **drops the tail** — grab `.remainder()` or use `chunks` for the partial last group.
- `array_chunks`/`map_windows`/`iter::next_chunk` are still unstable as of 1.100 — don't emit them; `chunks_exact` + `try_into()` or `windows` cover it.
- `split_at` panics past len — `split_at_checked` (1.80)/`split_first` for fallible.
- `flatten()` on `&[&[T]]` needs element `Borrow<[T]>` (e.g. `Vec<Vec<T>>` → `[T]`); `concat`/`join` for owned.
