---
id: assoc-type-bounds
title: "Associated type bounds: T: Iterator<Item: Display>"
since: "1.79"
edition: any
keywords: [associated type bounds, trait bounds, where clause, generics, Item]
supersedes: [nested where clauses for associated types]
legacy-patterns: ["where T::Item:", "<T as Iterator>::Item"]
category: lang
status: curated
---

# Associated type bounds

## When this applies

Bounding an associated type inside the trait bound itself instead of adding a second where-clause.

## Modern pattern

```rust
fn print_all<I: Iterator<Item: std::fmt::Display>>(it: I) {
    for x in it {
        println!("{x}");
    }
}
```

```rust
fn total_len<I: Iterator<Item: AsRef<str>>>(it: I) -> usize {
    it.map(|s| s.as_ref().len()).sum()
}
```

Nests and composes: `T: Iterator<Item: Iterator<Item = u8>>`, RTN-style bounds too.

## Legacy pattern to avoid

```rust
fn print_all_old<I>(it: I)
where
    I: Iterator,
    <I as Iterator>::Item: std::fmt::Display,
{
    for x in it {
        println!("{x}");
    }
}
```

Both forms remain legal — prefer the bound form; it reads top-down and groups the requirement with the trait it constrains.

## Fallback for older Rust (< 1.79)

The two-clause `where` form above.

## Gotchas

- Mixing `=` and `:` in one bound is allowed: `Iterator<Item: Send + 'static>` vs `Iterator<Item = T>` — but you can't bound *and* pin the same assoc (`Item: Copy` and `Item = u8` conflict).
- The bound applies everywhere the bound is used — `Box<dyn Iterator<Item: Display>>` works too.
- Nested bounds bottom out at what the trait's generics allow — deeply nested `Item: X<Assoc: Y>` is fine but readability drops fast; split into a helper trait or where clause.
- Doesn't replace `where` clauses for *independent* constraints (`T: Send, U: Sync` stays in `where`).
