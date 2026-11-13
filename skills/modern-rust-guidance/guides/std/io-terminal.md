---
id: io-terminal
title: "IsTerminal + stdin().lines() — interactive I/O without crates"
since: "1.70"
edition: any
keywords: [IsTerminal, is_terminal, stdin lines, atty, TTY, interactive, ErrorKind, io::pipe, PipeReader, PipeWriter, anonymous pipe]
supersedes: [atty crate, libc::isatty, BufReader on stdin for line input]
legacy-patterns: ["atty::is(", "isatty", "extern \"C\" fn isatty"]
category: std
status: curated
---

# `std::io::IsTerminal`

## When this applies

Branching on TTY-ness — color output, progress bars, `prompt-or-pipe` CLI behavior — without the `atty` crate.

## Modern pattern

```rust
use std::io::IsTerminal;

fn paint(msg: &str) {
    if std::io::stdout().is_terminal() {
        println!("\x1b[32m{msg}\x1b[0m"); // ANSI only when a human is watching
    } else {
        println!("{msg}");
    }
}

fn piped_input() {
    if std::io::stdin().is_terminal() {
        eprintln!("usage: feed data on stdin");
    }
}
```

Line reading without locking boilerplate:

```rust
use std::io::BufRead;

fn lines() -> impl Iterator<Item = std::io::Result<String>> {
    std::io::stdin().lines() // Stdin implements BufRead since 1.62
}
```

## Legacy pattern to avoid

```rust,ignore
if atty::is(atty::Stream::Stdout) { } // std::io::IsTerminal replaces atty
```

## Fallback for older Rust (< 1.70)

`atty` crate (same semantics; `is_terminal` is its upstreamed successor). `< 1.62` for `stdin().lines()`: `io::stdin().lock().lines()`.

## Gotchas

- `is_terminal()` on `stdin`/`stdout`/`stderr`/`File`/`StdoutLock` — `StdoutLock::is_terminal` lets you check inside locked writers.
- It answers "is this fd a console" — NOT "should I emit color" (that's `NO_COLOR` + is_terminal + `CLICOLOR` logic; `anstyle`/`supports-color` handle it).
- `stdin().lines()` returns `io::Result<String>` per line — map/unwrap deliberately; EOF ends iteration.
- `stderr` is separate — a piped stdout + terminal stderr is the classic "progress goes to stderr" pattern.
- `std::io::pipe()` (1.87) gives an anonymous `(PipeReader, PipeWriter)` pair for parent/child IPC — `Command::stdin(Stdio::piped())` covers the common case; `io::pipe` is for custom wiring.
- `ErrorKind` keeps growing (`QuotaExceeded`/`CrossesDevices` 1.85, `Deadlock` 1.83, ENOTSUP→`Unsupported` mapping refined in 1.100) — match with a wildcard arm and `io::Error::other` for the rest (see `io-error-other`).
