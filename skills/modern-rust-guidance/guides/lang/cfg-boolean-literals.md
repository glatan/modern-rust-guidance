---
id: cfg-boolean-literals
title: "cfg(true) / cfg(false) — explicit always-on and always-off configuration"
since: "1.88"
edition: any
keywords: [cfg(true), cfg(false), boolean literals, cfg boolean, conditional compilation]
supersedes: [cfg(all()), cfg(any())]
legacy-patterns: ["cfg(all())", "cfg(any())", "#[cfg(all())]", "#[cfg(any())]"]
category: lang
status: curated
---

# Boolean `cfg` predicates (1.88)

## When this applies

Temporarily forcing a configuration arm on/off, writing tests for conditional compilation, or expressing an intentionally unconditional target in Cargo configuration.

## Modern pattern

```rust
#[cfg(true)]
fn enabled() {}

#[cfg(false)]
fn disabled() {}

fn value() -> bool {
    cfg!(true) // literal boolean config, not a platform probe
}
```

Cargo accepts the same predicates in target tables:

```toml,ignore
# .cargo/config.toml — apply rustflags unconditionally
[target.'cfg(true)']
rustflags = ["--cfg", "project_instrumented"]
```

## Legacy pattern to avoid

```rust,ignore
#[cfg(all())]  // always true — easy to misread as "all features"
#[cfg(any())]  // always false — easy to misread as "any feature"
```

The empty forms were the old idiom because there was no boolean literal in the cfg predicate language. Their meaning is implicit and commonly inverted by agents.

## Fallback for older Rust (< 1.88)

`cfg(all())` / `cfg(any())` remain the compatible spellings. Use them when the crate MSRV is below 1.88.

## Gotchas

- `cfg!(true)` evaluates to the boolean `true`; it is not a feature named `true`.
- `cfg(false)` items are still parsed as items but not compiled — useful for keeping an alternative implementation syntactically checked only when its real cfg is enabled.
- In Cargo, `[target.'cfg(false)'.dependencies]` is a way to keep a template dependency stanza inert; prefer removing dead stanzas instead.
- `#[cfg_attr(false, attr)]` never applies `attr`; `#[cfg_attr(true, attr)]` always does.
