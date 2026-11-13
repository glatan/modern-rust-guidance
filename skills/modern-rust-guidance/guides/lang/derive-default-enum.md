---
id: derive-default-enum
title: "#[default] on enum variants for derive(Default)"
since: "1.62"
edition: any
keywords: [Default, derive, enum, default variant, #[default]]
supersedes: [manual impl Default for enums]
legacy-patterns: ["impl Default for", "fn default() -> Self"]
category: lang
status: curated
---

# `#[default]` enum variants

## When this applies

An enum needs `Default` — config modes, state machines, `mem::take`/`mem::replace` targets, `Option::unwrap_or_default` callers.

## Modern pattern

```rust
#[derive(Default, Debug)]
enum Mode {
    #[default]
    Dev,
    Staging,
    Prod,
}

fn take_mode(m: &mut Mode) -> Mode {
    std::mem::take(m) // needs Default
}
```

Unit structs still use `#[derive(Default)]` directly; fielded structs derive when all fields are `Default`.

## Legacy pattern to avoid

```rust
#[derive(Debug)]
enum ModeLegacy {
    Dev,
    Prod,
}
impl Default for ModeLegacy {
    fn default() -> Self {
        ModeLegacy::Dev
    }
}
```

Boilerplate `impl Default` for pick-one-variant enums — the whole reason for the feature.

## Fallback for older Rust (< 1.62)

The manual `impl Default` above.

## Gotchas

- `#[default]` marks **one** variant; duplicate attributes error.
- Only **unit variants** (no fields) are eligible pre-1.66-style; if the default variant carries data, write the impl by hand.
- `#[non_exhaustive]` enums can still derive — the attribute goes on the variant, orthogonal to exhaustiveness.
- Deriving `Default` on the enum doesn't imply `Default` for wrappers — `struct Cfg { mode: Mode }` derives cleanly since `Mode: Default`.
