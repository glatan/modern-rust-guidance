---
id: format-args-capture
title: "Inline format args: {x} instead of format!(\"{}\", x)"
since: "1.58"
edition: any
keywords: [format, format_args, println, panic, format string, named args, captured identifiers]
supersedes: [positional format args]
legacy-patterns: ["format!(\"{}", "println!(\"{}", "eprintln!(\"{}", "write!(\"{}", "panic!(\"{}"]
category: lang
status: curated
---

# Inline format args

## When this applies

Any `format!`, `print!`, `println!`, `eprint!`, `eprintln!`, `write!`, `writeln!`, `format_args!`, `panic!`, or the format message in `assert!`-family macros.

## Modern pattern

Since Rust 1.58, bare identifiers inside `{...}` are captured from scope:

```rust
fn describe(name: &str, port: u16) -> String {
    let kind = "service";
    format!("{kind} {name} on port {port}") // no positional args
}
```

```rust
fn run(config_path: &str) -> Result<(), std::io::Error> {
    eprintln!("loading {config_path}");
    panic!("unreachable state in {config_path}");
}
```

Format specifiers still work: `{x:?}`, `{x:#?}`, `{x:>10}`, `{x:.3}`, `{x:04}`.

## Legacy pattern to avoid

```rust,ignore
fn describe(name: &str, port: u16) -> String {
    let kind = "service";
    format!("{} {} on port {}", kind, name, port) // order coupling, noise
}
```

Positional args are not *wrong*, but detached arguments make long strings error-prone and reviews harder.

## Fallback for older Rust (< 1.58)

Positional and explicit named args are the only option: `format!("{name}", name = name)`.

## Gotchas

- Storing `format_args!()` in a variable is allowed since 1.89, but the value still borrows its arguments and cannot escape their lifetimes; capture identifiers do not make the arguments owned.
- **Only bare identifiers capture.** `{self.x}`, `{x.field}`, `{x[0]}`, `{x.len()}` are all compile errors — bind a local first (`let field = x.field;`) or pass positionally.
- `expect`/`unwrap_err` messages are plain `&str`, **not** format strings: `.expect("{e}")` prints literally. Use `.unwrap_or_else(|e| panic!("{e}"))` if you need interpolation — though usually `?` or `.expect("static message")` is clearer.
- Captured identifiers resolve in the surrounding scope, so `format!("{s}", s = "x")` (explicit named arg) still wins over capture — no breakage mixing both styles.
- Implicit captures do not extend lifetimes or consume non-Copy values — `{x}` behaves exactly like passing `x`.
