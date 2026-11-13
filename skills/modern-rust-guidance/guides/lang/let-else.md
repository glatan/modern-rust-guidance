---
id: let-else
title: "let-else for refutable bindings"
since: "1.65"
edition: any
keywords: [let else, refutable pattern, early return, guard, Option, Result, destructuring]
supersedes: [match for early return, unwrap after is_none check]
legacy-patterns: [".unwrap(); // after", "None => return", "is_none() { return"]
category: lang
status: curated
---

# let-else

## When this applies

Binding a value out of a refutable pattern (`Option`, `Result`, enum variant) where the non-matching case should bail out of the function — the "guard clause" shape.

## Modern pattern

```rust
struct User {
    tier: Option<Tier>,
}
struct Tier;
impl Tier {
    fn price(&self) -> Result<u32, ()> {
        Ok(100)
    }
}

fn discount(user: &User) -> u32 {
    let Some(tier) = &user.tier else { return 0 };
    let Ok(price) = tier.price() else { return 0 };
    price / 10
}
```

The `else` block must diverge — `return`, `break`, `continue`, `panic!()`, `todo!()`, `unreachable!()`, or an infinite `loop`. Bound names are usable *after* the statement, in the same scope:

```rust
fn first_digit(s: &str) -> Option<u32> {
    let Some(c) = s.chars().next() else { return None };
    c.to_digit(10) // `c` stays in scope here
}
```

## Legacy pattern to avoid

```rust
struct User {
    tier: Option<Tier>,
}
struct Tier;
impl Tier {
    fn price(&self) -> Result<u32, ()> {
        Ok(100)
    }
}

fn discount_legacy(user: &User) -> u32 {
    let tier = match &user.tier {
        Some(t) => t,
        None => return 0,
    };
    if tier.price().is_err() {
        return 0;
    }
    tier.price().unwrap() / 10 // checked above, still reads as fallible
}
```

## Fallback for older Rust (< 1.65)

The `match`/`if let` early-return pattern above — same semantics, more lines.

## Gotchas

- **`else` cannot use `?`** — the block must evaluate to `!`. `else { return Err(e) }` works; `else { Err(e)? }` does not.
- Pattern must be *refutable*: `let x = 5 else { ... }` is an error.
- The `else` sees the *outer* scope, not the failed bindings — `let Some(x) = opt else { println!("{x}") }` cannot reference `x`.
- In loops, `else { break; }`/`continue` replaces `match`-arm bail-outs; combine with `while let` when the whole body depends on the pattern.
- `let ... else` is not allowed in `const`/`static` initializers.
