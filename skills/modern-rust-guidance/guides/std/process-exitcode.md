---
id: process-exitcode
title: "process::ExitCode / Termination — typed exits, no process::exit sprinkling"
since: "1.61"
edition: any
keywords: [ExitCode, Termination, main return, process::exit, exit status, Command, env_clear, exit_ok]
supersedes: [std::process::exit(n) calls, returning () and printing errors]
legacy-patterns: ["process::exit(1)", "fn main() { } // + exit() calls", "std::os::unix::process::ExitStatusExt"]
category: std
status: curated
---

# `std::process::ExitCode`

## When this applies

`main` should report an exit status — `process::exit(n)` mid-code skips destructors; returning `ExitCode` unwinds normally.

## Modern pattern

```rust
use std::process::ExitCode;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    Ok(())
}
```

`ExitCode::from(n: u8)` for explicit codes; `exit_ok()`/`code()` on `ExitStatus` for spawned children.

```rust
fn child() -> std::io::Result<bool> {
    let out = std::process::Command::new("git")
        .args(["status", "--porcelain"])
        .env_clear() // scrub inherited env when it matters
        .output()?;
    Ok(out.status.success())
}
```

## Legacy pattern to avoid

```rust,ignore
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1); // destructors skipped — temp files, guards leak
    }
}
```

## Fallback for older Rust (< 1.61)

`process::exit` — or return `Result<(), E>` from `main` (prints `Debug` on `Err`, exits 1).

## Gotchas

- `main() -> Result<(), E: Debug>` prints the `Debug` repr and exits `FAILURE` — fine for CLIs, and `anyhow::Error` prints the whole cause chain.
- `Termination` is the trait — `ExitCode`, `Result<(),E>`, `!`, `Infallible` all implement it; your own types can too.
- `process::exit` still has its place: atexit-style bailouts, after-fork, panic hooks — but it's `libc::_exit`-adjacent: buffers flush, **destructors don't run**.
- `ExitStatus::exit_ok()` is `success()` + code extraction in one; `ExitStatus::code()` is `Option<i32>` (`None` = killed by signal on Unix).
- `Command` hygiene: `env_clear` + explicit `env` vars, `arg`/`args` never shell-string interpolation (`Command` never goes through a shell — `sh -c` explicitly if you need one).
