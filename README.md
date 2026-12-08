# modern-rust-guidance

Keep your coding agent up to date with **modern Rust** — an agent-skill port of
[GoogleChrome/modern-web-guidance](https://github.com/GoogleChrome/modern-web-guidance)
for the Rust toolchain. Coverage: **stable Rust ≤ 1.100.0** (explicit cutoff; nightly excluded).

Release-note coverage is maintained as an explicit ledger for **1.85 → 1.100**:
`cargo xtask sync --check` requires every item either to match a curated guide or to
have an explicit entry in `sync-ignore.txt` classifying it as non-guidance. Matching is
token/boundary-aware and based on terminal API chains, not raw substrings. Treat the
result as a curated coverage audit, not as semantic proof that prose alone implements
every API detail. Older versions are curated
only where they remain mistake-prone (`let-else`, `Cow`, entry API, …) — we do not
backfill release notes systematically; add older guides when you observe an agent
actually getting them wrong.

The skill steers agents away from legacy patterns (`lazy_static`, `#[allow]` rot, nested
if-let pyramids, crate soup) and toward stabilized capabilities (`!`, `LazyLock`,
`DropGuard`, `Allocator`, `let`-chains, `[lints.cargo]`, …), gated by the project's actual
MSRV and edition.

## Layout

```
skills/modern-rust-guidance/
├── SKILL.md            # workflow: detect MSRV/edition → pick from INDEX → apply → disclose
├── INDEX.md            # generated table: id | title | since | edition | keywords
└── guides/
    ├── lang/           # never-type, let-chains, RPITIT, matches!, unsafe-toolkit, ...
    ├── std/            # lazy-init, iterator-toolkit, range-module, atomics, cells, ...
    ├── edition/        # edition-2024 map + hard-error details (unsafe attrs, env)
    ├── cargo/          # lints tables, workspace inheritance, features, build.rs, profiles
    └── crates/         # selection: thiserror/anyhow, rand 0.9, tokio, channels, testing
xtask/                  # maintenance pipeline (zero-dep, edition 2024)
```

## Install

```sh
./install.sh
```

Links `skills/modern-rust-guidance` into `~/.agents/skills`. In automatic mode it
also links/copies into Devin, Claude, and Windows Devin skill directories only when
their parent directories already exist; use `--target devin`, `--target claude`,
`--target windows`, or `--target all` to request a target explicitly. Re-run after
corpus updates to refresh copied locations.

Or drop `skills/modern-rust-guidance/` into any project's `.devin/skills/`,
`.agents/skills/`, or `.claude/skills/` — it's a standard Agent Skills package.

## Maintenance pipeline

```sh
cargo xtask lint      # validate guide frontmatter + INDEX freshness
cargo xtask index     # regenerate INDEX.md
cargo xtask verify    # compile-check every ```rust block against rustc
cargo xtask verify --toolchain 1.85.0   # gate by an older toolchain
cargo xtask index --check     # diff-only freshness check (also run by lint)
cargo xtask sync      # diff RELEASES.md vs corpus: what's missing
cargo xtask sync --check  # fail if any release item lacks coverage/an explicit ignore
cargo xtask sync --since 1.85 --file target/xtask/RELEASES.md  # local file, floor
cargo xtask sync --scaffold   # write _staging skeletons for missing items
```

Guide frontmatter: `id`, `title`, `since` (first stable release), `edition`
(`any`/`2024`/…), `keywords`, `supersedes`, `legacy-patterns` (grep hooks for a
future scan), `category`, `status`.

Code blocks compile-check under the guide's edition; mark fragments with
` ```rust,ignore `. `xtask verify` skips blocks whose `since` exceeds the active
toolchain (`--strict` makes that an error).

## Workflow for new Rust releases (every ~6 weeks)

1. `rustup update stable`
2. `cargo xtask sync --since <prev>` → review missing items
3. Write/curate guides for agent-relevant items (skip internal/compiler churn)
4. `cargo xtask lint && cargo xtask index && cargo xtask verify`
5. Commit.

## License

MIT OR Apache-2.0.
