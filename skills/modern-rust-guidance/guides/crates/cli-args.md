---
id: cli-args
title: "CLI arg parsing: clap (derive vs builder) vs the minimal parsers"
since: "1.100"
edition: any
keywords: [clap, arg parsing, CLI, argh, lexopt, pico-args, structopt, derive]
supersedes: [structopt crate, manual env::args parsing for non-trivial CLIs]
legacy-patterns: ["structopt", "std::env::args() // + manual flag parsing", "getopts"]
category: crates
status: curated
---

# CLI argument parsing

## The decision

| Tool | Use when |
|---|---|
| `clap` **derive** | default: declarative, help-gen, completions, error messages |
| `clap` **builder** | dynamic/computed args, or derive can't express it |
| `lexopt` / `pico-args` | tiny tools: no proc-macros, ~100KB, minimal features |
| `argh` | Google's minimal derive — between pico-args and clap |
| `std::env::args` | ≤2 positional args or truly trivial tools |

## Modern pattern — clap derive

```toml
[dependencies]
clap = { version = "4", features = ["derive"] }
```

```rust,ignore
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    /// input file
    #[arg(short, long)]
    input: Option<std::path::PathBuf>,

    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    Build { #[arg(long)] release: bool },
    Test { filter: Option<String> },
}

fn main() {
    let cli = Cli::parse();
}
```

## Legacy pattern to avoid

- `structopt` — **absorbed into clap 3+** as `#[derive(Parser)]`; migrate, don't add it.
- Manual `env::args` loops for anything with flags/subcommands — the help-text drift alone isn't worth it.
- clap 3 APIs — clap 4 is current (since 2022); `#[clap(...)]` → `#[arg(...)]`/`#[command(...)]`.

## Gotchas

- Feature-gate what you need: `derive` for proc-macro, `cargo` for `version!()`, `wrap_help` for terminals — default features pull `color`/`help`/`usage`.
- `Option<T>`/`bool`/`Vec<T>` map to optional/flag/repeatable automatically — `#[arg(default_value_t)]` for defaults, `value_parser` for custom.
- clap's binary cost is real (~500KB-1MB) — `lexopt`/`pico-args` for embedded/CLI-size-sensitive builds.
- `try_parse`/`try_parse_from` for tests; `Cli::parse()` exits the process on error/help — that's intended.
- Args that must be `OsString` paths: `PathBuf` over `String` (non-UTF8 args exist).
