---
id: testing-crates
title: "Testing crates: rstest, proptest, insta, criterion, mockall"
since: "1.100"
edition: any
keywords: [testing, rstest, proptest, insta, criterion, mockall, cargo test, snapshot, property testing, benchmark]
supersedes: [macro_rules-generated test tables, external test frameworks]
legacy-patterns: ["#[test] // copy-pasted tables", "extern crate test // nightly benches"]
category: crates
status: curated
---

# Testing crate selection

## The decision

| Need | Tool |
|---|---|
| Parameterized tables | `rstest` (`#[case]`/`#[fixture]`) — the test-table answer |
| Property/fuzz-lite | `proptest` — shrinking, strategies, regression files |
| Golden output | `insta` — snapshots + `cargo insta review` |
| Benchmarks | `criterion` — statistics, HTML reports, baseline diffing |
| Mocks | `mockall` — `#[automock]`/`mock!` for trait impls |
| Coverage/tooling | `cargo tarpaulin`/`cargo llvm-cov` — not crates, cargo plugins |

## Modern pattern

```toml
[dev-dependencies]
rstest = "0.24"
insta = "1"
criterion = "0.5"
```

```rust,ignore
use rstest::rstest;

#[rstest]
#[case("1+1", 2)]
#[case("2*3", 6)]
#[should_panic]
#[case("bad input", 0)]
fn eval(#[case] expr: &str, #[case] want: i64) {
    assert_eq!(parse_eval(expr).unwrap(), want);
}
```

`cargo insta test` → snapshot files under `tests/snapshots/`; `criterion` under `benches/` via `cargo bench`.

## Legacy pattern to avoid

- Nightly `#[bench]`/`test` crate — `criterion` is the stable answer.
- Hand-rolled case loops inside one `#[test]` — `rstest` reports per-case failures.
- `assert_eq!(output, read_fixture())` without a review workflow — `insta` gives diffs + accept tooling.

## Gotchas

- `rstest` + `#[tokio::test]`/`#[async_std::test]` compose — rstest's attribute order matters (`#[rstest]` outermost).
- `proptest` needs strategies — `proptest::prelude::*` + `prop_compose!`; regression cases auto-save under `proptest-regressions/`.
- `criterion` benches go in `benches/` + `[[bench]]`/`harness = false` — the `criterion_group!`/`criterion_main!` boilerplate is required.
- `insta` redactions (`with_settings!({sort_redactions => ...})`) for nondeterministic fields (timestamps, IDs).
- `#[should_panic(expected = "msg")]` — the msg substring-matches panic output; assert on *content*, not just "it panicked".
- `nextest` runner is a CLI (`cargo nextest`) not a crate — better parallelism + flaky detection; orthogonal to the test crates.
- `dev-dependencies` keep them out of consumers' trees — never `dependencies` for test-only crates.
