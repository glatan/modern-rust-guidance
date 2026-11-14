---
name: modern-rust-guidance
description: |
  Modern Rust best practices through Rust 1.100.0 — language, std, Cargo, Clippy, and edition 2024. MANDATORY: Consult FIRST for all Rust work. Training data contains outdated Rust patterns; this skill steers you toward stabilized capabilities and away from legacy idioms.
  Trigger for: writing or modifying .rs files, Cargo.toml/Cargo.lock, rust-toolchain.toml, clippy/lint config, unsafe code, async code, error handling design, trait/API design, workspace setup, MSRV or edition decisions, crate selection, dependency upgrades.
  DO NOT trigger for: non-Rust tasks, trivial renames/moves, reading Rust code for explanation, or when the project pins nightly and the user explicitly asks for an unstable feature.
---

# Modern Rust Guidance

Curated, version-pinned guides for writing Rust the way the current stable toolchain intends. Each guide is a small file under `guides/` with a `since:` version and an `edition:` gate; most pattern-guides also carry Modern/Legacy/Fallback sections, while roundups label each item's version inline instead.

## Primary Workflow

### Step 1. Detect the project baseline FIRST

Before suggesting anything, read the project's toolchain floor:

- `Cargo.toml` (and workspace root `Cargo.toml`): `rust-version` (MSRV), `edition`
- `rust-toolchain.toml`: `channel`, `components`
- No `rust-version` declared → check secondary signals before assuming: `Cargo.lock`'s `version` field, CI toolchain pins (workflows, `.github`, containers), the newest API already used in the code. If nothing narrows it, assume current stable — but say so once, since an undeclared MSRV often means an old codebase, not a new one.

Rules that follow from the baseline:

- A guide's `since` is the first stable release that covers **everything in it** — roundup guides label each item's version inline. If `since` > project MSRV, apply only the items labeled ≤ your MSRV and use the **Fallback** section for the rest; if there is no Fallback, the older pattern is just what the item supersedes. Never emit an API newer than the project's MSRV without saying so.
- A guide with `edition: 2024` only applies to edition-2024 crates. On edition ≤ 2021, use its fallback — even when rustc is new. (`let-chains` is the canonical example: needs both ≥1.88 AND edition 2024.)
- Never suggest nightly/unstable features. The corpus cutoff is Rust 1.100.0; do not hallucinate newer APIs.

### Step 2. Pick guides from INDEX.md

`INDEX.md` (next to this file) is a table of `id | title | since | edition | keywords`. Select only the guides matching your task (usually 1–5) and read them at `guides/<category>/<id>.md`. Do not read the whole guides tree.

Categories: `lang` (syntax/semantics), `std` (library APIs), `edition` (edition-2024 migration), `cargo` (manifest/tooling), `crates` (dependency selection).

### Step 3. Apply, then let the toolchain arbitrate

Apply the guide's modern pattern (or its fallback per Step 1). After editing, prefer `cargo clippy --all-targets` / `cargo check` over self-review — rustc and Clippy already know many of these rules; the guides exist to get it right *before* the lints fire, not to replace them. If a guide and the compiler disagree, the compiler wins; report the discrepancy.

For multi-target crates (SIMD/ISA wrappers, `cfg(target_arch)` modules), the host target type-checks only part of the code — run `cargo check --target <t>` per installed target. Expect missing `rust-src`/linker/component failures from nested builds; treat those as environment issues and separate them from real source errors rather than claiming the target passes.

### Step 4. Disclose usage

When guides shaped your code, end the response with a `### Modern Rust Guidance` section: one bullet per applied `<id>` (≤75 words) naming the non-obvious choice it forced and the pitfall avoided. If you consulted guides but none applied, say which topics you checked and why they didn't fit.

## Alternative flow: modernize an existing crate

For open-ended "modernize this codebase" work (not for targeted fixes), scan for `legacy-patterns` — each guide lists grep-able strings. Verify each finding against the guide's context before rewriting, apply the modern pattern, then `cargo clippy` the result.

Some rewrites are codemod-scale, not spot edits (a `for`-indexed idiom → chunk-zip conversion across hundreds of sites is the canonical case). If you transform loops mechanically, then review the generated code before calling it done: pattern names that shadow or collide (`for (chunk, chunk)`), `*x.method()` dereferencing the method result instead of the item, iterator bounds (`take(0)`, dropped loop limits), and read/write buffer pairing in multi-buffer zips. Then cross-check every touched target with `cargo check`.

## Choosing dependencies

Before adding a crate, check `guides/crates/` — many legacy crates are superseded by std (`lazy_static`, `once_cell`, `scopeguard`, `num_cpus`) or renamed (`dotenv`→`dotenvy`, `structopt`→`clap`). Prefer std when it covers the need; justify any new dependency briefly.

## Safety

`unsafe` guidance lives in `guides/lang/` (`unsafe-toolkit`), `guides/std/` (`addr-of`, `cell-types`, `dropguard`), and `guides/edition/` (`unsafe_op_in_unsafe_fn`, `#[unsafe(...)]` attrs). Never suppress an unsafe-related lint without noting the invariant it protected.
