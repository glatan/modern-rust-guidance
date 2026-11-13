# modern-rust-guidance

Keep your coding agent up to date with **modern Rust** — an agent-skill port of
[GoogleChrome/modern-web-guidance](https://github.com/GoogleChrome/modern-web-guidance)
for the Rust toolchain. Coverage: **stable Rust ≤ 1.100.0** (explicit cutoff; nightly excluded).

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
    ├── lang/           # never-type, let-chains, let-else, format-args-capture, ...
    ├── std/            # lazy-init, dropguard, allocator-api, conjure-zst
    ├── edition/        # edition-2024 migration map
    ├── cargo/          # [lints] tables, min-publish-age
    └── crates/         # legacy crate → std/modern replacement map
xtask/                  # maintenance pipeline (zero-dep, edition 2024)
```

## Install

```sh
./install.sh
```

Links `skills/modern-rust-guidance` into `~/.agents/skills` and `~/.config/devin/skills`
(plus `~/.claude/skills` if present), and copies it into Devin Desktop's Windows
`%APPDATA%\devin\skills`. Re-run after corpus updates to refresh the copies.

Or drop `skills/modern-rust-guidance/` into any project's `.devin/skills/`,
`.agents/skills/`, or `.claude/skills/` — it's a standard Agent Skills package.

## Maintenance pipeline

```sh
cargo xtask lint      # validate guide frontmatter + INDEX freshness
cargo xtask index     # regenerate INDEX.md
cargo xtask verify    # compile-check every ```rust block against rustc
cargo xtask verify --toolchain 1.85.0   # gate by an older toolchain
cargo xtask sync      # diff RELEASES.md vs corpus: what's missing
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
