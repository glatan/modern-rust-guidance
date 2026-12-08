---
id: result-option-combinators
title: "Option/Result combinator roundup — and the bool bridge"
since: "1.98"
edition: any
keywords: [Option, Result, combinators, is_some_and, is_none_or, inspect, ok_or_else, map_or, map_or_default, Result::flatten, bool, bool::toggle, bool::ok_or, bool::ok_or_else]
supersedes: [match arms for single transforms, is_some() + unwrap() pairs]
legacy-patterns: [".is_some() && ", ".unwrap()", "match x { Some", "Some(x) => x,"]
category: std
status: curated
---

# Option/Result combinators (current state of the art)

## When this applies

Single-step transforms/tests on `Option`/`Result` that agents still expand into `match` pyramids or `is_some() + unwrap()` pairs. Versions noted per method — the `since` above is the newest entry.

## The useful set

```rust
fn demo(opt: Option<u32>, name: Option<String>, res: Result<u32, String>, flag: bool) {
    // Boolean tests — no unwrap() (is_some_and 1.70, is_none_or 1.82,
    // is_ok_and/is_err_and 1.70):
    let _big = opt.is_some_and(|v| v > 100);
    let _ok_or_absent = opt.is_none_or(|v| v > 100); // None passes
    let _fine = res.as_ref().is_ok_and(|v| *v > 0); // as_ref: keep `res` for below

    // Lazy fallback / side-effect taps (inspect/inspect_err 1.76):
    let _ = res
        .as_ref()
        .copied() // Result<&u32,_> -> Result<u32,_>: keep `res` for below
        .inspect(|v| println!("got {v}"))
        .inspect_err(|e| eprintln!("err {e}"))
        .unwrap_or_else(|_| 0);

    // Shape changes:
    let _flat = opt.map(Some).flatten(); // Option<Option<T>> -> Option<T>; Result::flatten (1.89) is the Result analogue
    let _as_ref = name.as_deref(); // Option<String> -> Option<&str>
    let _pair = opt.zip(res.clone().ok()); // (Option, Option) -> Option<(a,b)>
}
```

```rust
fn bridge(flag: bool, v: u32) -> Option<u32> {
    // bool <-> Option (then 1.50 / then_some 1.62, ok_or 1.98):
    flag.then_some(v).filter(|v| *v > 0)
}

fn check(flag: bool) -> Result<(), &'static str> {
    flag.ok_or("not set")?; // bool::ok_or for the error path
    Ok(())
}
```

`bool::toggle` (1.100): `b.toggle()` flips in place — replaces `b = !b` noise. `map_or_default` (1.98) is the concise form of `map_or(Default::default(), f)` on both `Option` and `Result`.

## Legacy pattern to avoid

```rust,ignore
if opt.is_some() && opt.unwrap() > 100 { }  // -> opt.is_some_and(|v| v > 100)
match res { Ok(v) => v, Err(_) => fallback() } // -> unwrap_or_else
```

## Fallback

All named methods are pre-1.98 except the newest — check per-method versions in the table above and pick what the project MSRV allows.

## Gotchas

- `unwrap_or` vs `unwrap_or_else`: `unwrap_or(expensive())` **always** evaluates — use the `_else` form when the fallback costs anything (`read_default_file()`).
- `is_none_or` semantics trip people: `None` → `true` (predicate not consulted) — exactly what "validate if present" wants.
- `inspect*` returns the same wrapper — it observes, doesn't transform.
- `bool::ok_or`/`ok_or_else` need a `bool`, not `Option` — common confusion with `Option::ok_or`.
