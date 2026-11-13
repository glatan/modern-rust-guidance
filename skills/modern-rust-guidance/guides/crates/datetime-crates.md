---
id: datetime-crates
title: "Datetime crates: jiff vs chrono vs time — and when std is enough"
since: "1.100"
edition: any
keywords: [jiff, chrono, time crate, SystemTime, Instant, Duration, timezone, datetime]
supersedes: [chrono as the default pick]
legacy-patterns: ["chrono::", "time::", "SystemTime::now() // for calendar math"]
category: crates
status: curated
---

# Datetime crate selection (2025+)

## The decision

| Crate | Use when |
|---|---|
| `std::time` (`Instant`, `Duration`, `SystemTime`) | elapsed time, timeouts, file mtimes — no calendar math |
| `jiff` | real civil time: zones, DST, calendar arithmetic — **the modern default** |
| `chrono` | legacy codebases / when a dep already forces it |
| `time` | smaller API surface than jiff; still maintained, fewer features |

## Why jiff

`jiff` (BurntSushi, 0.2 in 2025) fixes the footguns: timezone-aware types by default, no panicking on ambiguous/unambiguous local times without explicit disambiguation, `Timestamp`/`Zoned`/`civil` type split that mirrors Temporal. `chrono` has years of "naive vs aware" confusion; `time` is lean but re-invents parsing ergonomics less polishedly.

```rust,ignore
use jiff::{Timestamp, tz::TimeZone};

let now = Timestamp::now();
let zoned = now.to_zoned(TimeZone::system());
let tomorrow = zoned.tomorrow()?; // DST-aware calendar op
```

## Legacy pattern to avoid

- `chrono::NaiveDateTime` for anything zone-relevant — naive types pretend zones don't exist.
- `SystemTime::now() + Duration` for "tomorrow at 9am" — wall-clock math needs calendar types (jiff `Zoned` + `Span`), not duration adds.
- `time` for new large projects unless bundle size rules — jiff's API is the better bet long-term.

## Gotchas

- `std::time::Instant` is monotonic — NEVER for wall-clock; `SystemTime` can jump backwards (NTP).
- jiff MSRV and `std`-gating: `jiff` core features work `no_std`-ish; tzdb features pull OS data — check crate features for your platform (esp. `wasm`/embedded).
- Parsing: jiff's `strptime`/`fmt` syntax differs from chrono — don't mix specifiers; ISO-8601/RFC-2822 builtins cover most cases.
- `chrono` 0.4 is still actively fine — the guidance is "default to jiff for new code", not "migrate everything".
- `Duration` ops: `div_f64`/`mul_f64`, `try_from_secs_f64` — std Duration arithmetic is richer than agents remember; you often don't need a crate for elapsed time.
