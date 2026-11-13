---
id: logging-crates
title: "Logging: log facade vs tracing — pick by audience"
since: "1.100"
edition: any
keywords: [log, tracing, env_logger, tracing-subscriber, logging, eprintln, println]
supersedes: [println! debugging in libraries]
legacy-patterns: ["println!(\"debug", "eprintln! // for progress", "log4rs"]
category: crates
status: curated
---

# Logging selection

## The decision

| Audience | Tool |
|---|---|
| **Library** emitting diagnostics | `log` facade (`log::debug!` etc.) — callers pick the sink |
| **Application** (plain) | `log` + `env_logger` / `simplelog` / `flexi_logger` |
| **Application** (async/concurrent, structured, spans) | `tracing` + `tracing-subscriber` |
| **Progress/UI** to a human | `eprintln!` or `indicatif`/`tracing-indicatif` — not log lines |

## The rule that matters

**Libraries never choose the sink.** Emit `log::`/`tracing::` records only — `env_logger::init` in a lib is a bug (it sets the global logger).

```rust,ignore
// library code — facade only:
log::debug!("parsed {} items", items.len());

// application main — install the subscriber:
env_logger::init();
// or:
tracing_subscriber::fmt::init();
```

## tracing vs log

`tracing` subsumes `log` (a `Log` adapter bridges it) — spans + structured fields + `#[instrument]` for async call trees. Cost: heavier API, subscriber complexity. Plain `log` is fine when you just need leveled prints.

```rust,ignore
#[tracing::instrument]
async fn handle(req: Request) -> Response { /* span auto-entered */ }
```

## Gotchas

- `log` levels are compile-filtered via features (`max_level_debug` etc.) — set in the *application's* Cargo.toml, not the lib's.
- `tracing` `Value` fields are typed/structured — `?var`/`%var` sigils for Debug/Display; learn them once.
- `log` vs `println!`: `println!` is for *output* (the program's product), `log` for *diagnostics* (stderr-ish). CLIs: stdout = data, stderr/logs = noise.
- `tracing` in a `log`-only world: install `tracing-log`'s adapter so `log` records surface in tracing subscribers.
- Fast paths: `log::log_enabled!`/`tracing::enabled!` guards expensive message building; `tracing`'s `skip`/`fields` on `#[instrument]` control arg capture.
- For tests: `tracing_subscriber::fmt().with_test_writer()`; `env_logger` has `is_test` init too.
