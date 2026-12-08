---
id: min-publish-age
title: "Cargo dependency cooldowns: global-min-publish-age"
since: "1.100"
edition: any
keywords: [min-publish-age, pubtime, pubtime field, cooldown, supply chain, cargo update, registry, security]
supersedes: [manual pinning after supply-chain scares]
legacy-patterns: []
category: cargo
status: curated
---

# Dependency cooldowns (`global-min-publish-age`)

## When this applies

Malicious crate versions are typically caught within hours or days of publishing. Cooldowns tell Cargo to ignore versions published more recently than a window — supply-chain hygiene for CI and shared dev environments, without pinning by hand.

## Modern pattern

```toml,ignore
# .cargo/config.toml  (project or global)
[registry]
global-min-publish-age = "3 days"
```

Resolution then holds back too-fresh versions and says so:

```text
$ cargo update
     Locking 2 packages to highest compatible version as of min-publish-age
      Adding cc v1.11.0 (available: v1.18.0, published 3 hours ago)
```

One-off override when you genuinely need a fresh version:

```text
$ CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow cargo update clap --precise 4.6.9
```

The newer version lands in `Cargo.lock` and is kept from then on.

## Legacy pattern to avoid

Freezing on ancient versions forever, or `cargo update` on every CI run with no freshness gate — the two poles this feature sits between.

## Fallback for older Rust (< 1.100)

Manual pinning (`=x.y.z` requirements or careful `Cargo.lock` review); renovate/dependabot cooldown settings as a partial equivalent.

## Gotchas

- It's a **resolver-level** filter, not a per-dep setting — `global-min-publish-age` applies to registry deps; per-source config exists but keep it simple.
- Version-skipping only matters at resolve/update time — existing `Cargo.lock` entries are respected.
- Don't set it and then `--precise`-update everything: the lockfile is where overrides should live, one crate at a time.
- Private registries: publish-date metadata (`pubtime`, stabilized in the index in 1.94) must be served by the registry; crates.io provides it, mirrors may lag.
