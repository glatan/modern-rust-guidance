---
id: let-chains
title: "let-chains: if let A && let B (edition 2024 only)"
since: "1.88"
edition: "2024"
keywords: [let_chains, let chains, if let, while let, nested if let, refutable, guard]
supersedes: [nested if-let pyramids, matches! compositions]
legacy-patterns: ["if let Some", "} else if let"]
category: lang
status: curated
---

# let-chains

## When this applies

Multiple refutable conditions combined with boolean tests in `if`/`while` — the "nested if-let pyramid" shape.

**Edition gate: requires edition 2024 AND rustc ≥ 1.88.** Do not emit this in edition ≤ 2021 crates regardless of compiler version — it is a hard error there, not a style issue.

## Modern pattern

```rust,edition-2024
struct Msg {
    dest: Option<Addr>,
}
struct Addr;
impl Addr {
    fn port(&self) -> Result<u16, std::io::Error> {
        Ok(8080)
    }
}

fn route(msg: &Msg) -> bool {
    if let Some(addr) = &msg.dest
        && let Ok(port) = addr.port()
        && port > 1024
    {
        return true;
    }
    false
}
```

```rust,edition-2024
fn drain(ch: &std::sync::mpsc::Receiver<u32>, budget: &mut u32) {
    while let Ok(v) = ch.try_recv()
        && *budget > 0
    {
        *budget -= v;
    }
}
```

`let` sub-expressions may be irrefutable or refutable and mix freely with plain booleans at the same conjunction level.

## Legacy pattern to avoid

```rust,ignore
fn route(msg: &Msg) -> bool {
    if let Some(addr) = msg.dest {
        if let Ok(port) = addr.port() {
            if port > 1024 {
                return true;
            }
        }
    }
    false
}
```

## Fallback (edition ≤ 2021, or rustc < 1.88)

- Nested `if let` (above), or a `match` on a tuple: `match (msg.dest, addr.port()) { ... }`.
- All-`Option`/`Result` chains can sometimes use combinators instead: `a.and_then(|_| b).map_or(false, |x| x > 0)`.

## Gotchas

- **Only `&&`** — `||` is not allowed between `let`s; restructure into separate `if`s or a `match`.
- `let`s must appear at the top conjunction level; `if let A && (let B || c)` is invalid.
- Bindings scope left-to-right: later `let`s and boolean terms can use earlier bindings; `else` cannot.
- Migrating an existing crate? `cargo fix --edition` handles most of 2021→2024; see `edition-2024`.
