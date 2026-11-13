---
id: hashmap-entry
title: "HashMap entry API — single-lookup mutation patterns"
since: "1.42"
edition: any
keywords: [HashMap, BTreeMap, entry, or_default, and_modify, or_insert, Entry, contains_key, insert_entry, VacantEntry, with_hasher]
supersedes: [contains_key + insert double lookups]
legacy-patterns: ["contains_key(", "map.get_mut(&k).unwrap()", "if !map.contains_key"]
category: std
status: curated
---

# `HashMap`/`BTreeMap` entry API

## When this applies

"Insert if absent, then mutate" / "increment or init" — the double-lookup patterns `contains_key` + `insert` + `get_mut`.

## Modern pattern

```rust
use std::collections::HashMap;

fn counts<'a>(words: &[&'a str]) -> HashMap<&'a str, u32> {
    let mut m = HashMap::new();
    for &w in words {
        *m.entry(w).or_insert(0) += 1; // one hash lookup
    }
    m
}

fn merge(m: &mut HashMap<String, u32>, k: String, v: u32) {
    m.entry(k)
        .and_modify(|e| *e += v) // 1.26 — mutate-if-present
        .or_insert(v); // else insert
}
```

`or_default()` when the value implements `Default`; `or_insert_with(f)` for lazy expensive defaults; `entry().key()` to get back the stored key.

## Legacy pattern to avoid

```rust,ignore
if !m.contains_key(&k) {
    m.insert(k.clone(), 0);
}
*m.get_mut(&k).unwrap() += 1; // two lookups + an unwrap
```

## Fallback

The `entry` API is ancient (`HashMap` 1.0-era; `BTreeMap::entry` 1.42); `and_modify` needs 1.26 — before that, match on `Entry::Occupied`/`Vacant`.

## Gotchas

- `entry(k)` **takes the key by value** — `k.clone()` only when you still need it; `entry_ref` is hashbrown-crate-only (std never got it).
- `or_insert(default)` evaluates eagerly — `or_insert_with(expensive)` for computed defaults.
- Returned `&mut V` borrows the map — you can't touch `m` again until done with it (NLL handles the common cases).
- `Entry::and_modify` chains *before* `or_insert` — order matters: `.and_modify(f).or_insert(d)`.
- `BTreeMap` has the same API; use it when you need ordered iteration — don't default to `HashMap` everywhere.
- For "group by" patterns `itertools::into_group_map`/`fold` into `entry` — pick whichever reads better; `entry` is the std answer.
