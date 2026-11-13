//! Maintenance automation for modern-rust-guidance.
//!
//! Commands:
//!   lint                              validate guide frontmatter & INDEX.md freshness
//!   index [--check]                   regenerate skills/modern-rust-guidance/INDEX.md
//!   verify [--toolchain T] [--strict] compile-check ```rust blocks in guides
//!   sync [--since V] [--file P] [--scaffold]
//!                                     list stabilized RELEASES.md items lacking guides

use std::collections::BTreeMap;
use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const SKILL_DIR: &str = "skills/modern-rust-guidance";
const CUTOFF: Version = Version(1, 100, 0);
const CATEGORIES: &[&str] = &["lang", "std", "edition", "cargo", "crates"];
const EDITIONS: &[&str] = &["any", "2015", "2018", "2021", "2024"];
const STATUSES: &[&str] = &["curated", "generated"];
const RELEASES_URL: &str = "https://raw.githubusercontent.com/rust-lang/rust/master/RELEASES.md";

/// Repo root — `cargo run` keeps the *caller's* cwd, so anchor everything to
/// the manifest dir's parent instead of assuming cwd = repo root.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
}

fn skill_dir() -> PathBuf {
    root().join(SKILL_DIR)
}

fn out_dir() -> PathBuf {
    root().join("target/xtask")
}

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let Some(cmd) = args.next() else {
        usage();
        return ExitCode::FAILURE;
    };
    let rest: Vec<String> = args.collect();
    let result = match cmd.as_str() {
        "lint" => cmd_lint(),
        "index" => match rest.iter().find(|a| a.as_str() != "--check") {
            Some(a) => Err(format!("unknown index flag `{a}`")),
            None => cmd_index(rest.iter().any(|a| a == "--check")),
        },
        "verify" => cmd_verify(&rest),
        "sync" => cmd_sync(&rest),
        _ => {
            usage();
            Err(format!("unknown command `{cmd}`"))
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn usage() {
    eprintln!(
        "usage: cargo xtask <command>\n\
         \n\
         commands:\n\
         \x20 lint                              validate guide frontmatter & INDEX.md freshness\n\
         \x20 index [--check]                   regenerate INDEX.md (--check: diff only)\n\
         \x20 verify [--toolchain T] [--strict] compile-check guide code blocks\n\
         \x20 sync [--since V] [--file P] [--scaffold]\n\
         \x20                                    list stabilized items lacking guides"
    );
}

// ---------- version ----------

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Version(u32, u32, u32);

impl Version {
    fn parse(s: &str) -> Option<Self> {
        let mut it = s.trim().trim_matches('"').trim_matches('\'').split('.');
        let major = it.next()?.parse().ok()?;
        let minor = it.next()?.parse().ok()?;
        let patch = match it.next() {
            Some(p) => p.parse().ok()?,
            None => 0,
        };
        if it.next().is_some() {
            return None;
        }
        Some(Self(major, minor, patch))
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

// ---------- guide model ----------

#[derive(Default)]
struct Meta {
    id: String,
    title: String,
    since: Option<Version>,
    since_raw: String,
    edition: String,
    keywords: Vec<String>,
    supersedes: Vec<String>,
    legacy_patterns: Vec<String>,
    category: String,
    status: String,
}

struct Guide {
    path: PathBuf,
    meta: Meta,
    body: String,
    body_start_line: usize,
}

fn scalar(v: &str) -> String {
    v.trim().trim_matches('"').trim_matches('\'').to_string()
}

fn list(v: &str) -> Vec<String> {
    let v = v.trim();
    let Some(inner) = v.strip_prefix('[').and_then(|s| s.strip_suffix(']')) else {
        return vec![];
    };
    inner
        .split(',')
        .map(scalar)
        .filter(|s| !s.is_empty())
        .collect()
}

fn parse_guide(path: &Path) -> Result<Guide, String> {
    let text = fs::read_to_string(path)
        .map_err(|e| format!("{}: {e}", path.display()))?
        .replace("\r\n", "\n");
    let Some(rest) = text.strip_prefix("---\n") else {
        return Err(format!(
            "{}: missing frontmatter opening `---`",
            path.display()
        ));
    };
    let Some(end) = rest.find("\n---") else {
        return Err(format!(
            "{}: missing frontmatter closing `---`",
            path.display()
        ));
    };
    let (fm, body) = (&rest[..end], &rest[end + 4..]);
    let mut meta = Meta::default();
    for (i, line) in fm.lines().enumerate() {
        let line = line.trim_end();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with(char::is_whitespace) {
            continue; // indented continuation of a previous value (block-list items)
        }
        let Some((key, value)) = line.split_once(':') else {
            return Err(format!(
                "{}: frontmatter line {}: expected `key: value`, got `{line}`",
                path.display(),
                i + 1
            ));
        };
        match key.trim() {
            "id" => meta.id = scalar(value),
            "title" => meta.title = scalar(value),
            "since" => {
                meta.since_raw = scalar(value);
                meta.since = Version::parse(&meta.since_raw);
            }
            "edition" => meta.edition = scalar(value),
            "category" => meta.category = scalar(value),
            "status" => meta.status = scalar(value),
            "keywords" => meta.keywords = list(value),
            "supersedes" => meta.supersedes = list(value),
            "legacy-patterns" => meta.legacy_patterns = list(value),
            _ => {} // forward-compatible: ignore unknown keys
        }
    }
    // body starts after "---\n" (line 1) + fm lines + closing "---" line:
    // body.lines()[0] is the tail of the closing `---` line → line N+2.
    let body_start_line = fm.lines().count() + 2;
    Ok(Guide {
        path: path.to_path_buf(),
        meta,
        body: body.to_string(),
        body_start_line,
    })
}

fn discover_guides() -> Result<Vec<Guide>, String> {
    let dir = skill_dir().join("guides");
    let mut guides = vec![];
    let entries = fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| e.to_string())?;
        if !entry.file_type().map_err(|e| e.to_string())?.is_dir() {
            continue;
        }
        let category = entry.file_name().to_string_lossy().to_string();
        if category.starts_with('_') {
            continue; // e.g. _staging
        }
        for file in fs::read_dir(entry.path()).map_err(|e| e.to_string())? {
            let file = file.map_err(|e| e.to_string())?;
            let path = file.path();
            if path.extension().is_some_and(|e| e == "md") {
                guides.push(parse_guide(&path)?);
            }
        }
    }
    guides.sort_by(|a, b| {
        cat_rank(&a.meta.category)
            .cmp(&cat_rank(&b.meta.category))
            .then(b.meta.since.cmp(&a.meta.since))
            .then(a.meta.id.cmp(&b.meta.id))
    });
    Ok(guides)
}

fn cat_rank(c: &str) -> usize {
    CATEGORIES
        .iter()
        .position(|&x| x == c)
        .unwrap_or(usize::MAX)
}

// ---------- lint ----------

fn cmd_lint() -> Result<(), String> {
    let guides = discover_guides()?;
    let mut problems = vec![];
    for g in &guides {
        let f = &g.path;
        let stem = f.file_stem().unwrap_or_default().to_string_lossy();
        let dir = f
            .parent()
            .and_then(|p| p.file_name())
            .unwrap_or_default()
            .to_string_lossy();
        let m = &g.meta;
        let at = || f.display().to_string();
        if m.id.is_empty() {
            problems.push(format!("{}: missing `id`", at()));
        } else if m.id != stem {
            problems.push(format!(
                "{}: id `{id}` != filename `{stem}`",
                at(),
                id = m.id
            ));
        }
        if m.title.is_empty() {
            problems.push(format!("{}: missing `title`", at()));
        }
        if m.since_raw.is_empty() {
            problems.push(format!("{}: missing `since`", at()));
        } else if m.since.is_none() {
            problems.push(format!("{}: `since: {}` is not X.Y[.Z]", at(), m.since_raw));
        }
        if let Some(s) = m.since
            && s > CUTOFF
        {
            problems.push(format!("{}: `since: {s}` exceeds cutoff {CUTOFF}", at()));
        }
        if m.edition.is_empty() {
            problems.push(format!(
                "{}: missing `edition` (use `any` if edition-agnostic)",
                at()
            ));
        } else if !EDITIONS.contains(&m.edition.as_str()) {
            problems.push(format!("{}: bad `edition: {}`", at(), m.edition));
        }
        if !CATEGORIES.contains(&dir.as_ref()) {
            problems.push(format!(
                "{}: directory `{dir}` is not a known category",
                at()
            ));
        }
        if m.category != dir {
            problems.push(format!(
                "{}: `category: {}` != directory `{dir}`",
                at(),
                m.category
            ));
        }
        if m.keywords.is_empty() {
            problems.push(format!("{}: `keywords` must be a non-empty list", at()));
        }
        if m.status.is_empty() {
            problems.push(format!("{}: missing `status` (curated|generated)", at()));
        } else if !STATUSES.contains(&m.status.as_str()) {
            problems.push(format!(
                "{}: bad `status: {}` (curated|generated)",
                at(),
                m.status
            ));
        }
        if g.body.trim().is_empty() {
            problems.push(format!("{}: empty body", at()));
        }
    }
    let mut seen = std::collections::BTreeSet::new();
    for g in &guides {
        if !seen.insert(g.meta.id.as_str()) {
            problems.push(format!(
                "{}: duplicate id `{}` (must be unique across categories)",
                g.path.display(),
                g.meta.id
            ));
        }
    }
    // INDEX.md freshness is part of lint.
    if let Err(e) = index_check() {
        problems.push(format!("INDEX.md: {e}"));
    }
    if problems.is_empty() {
        println!("lint ok: {} guides", guides.len());
        Ok(())
    } else {
        Err(format!(
            "{} problem(s)\n  - {}",
            problems.len(),
            problems.join("\n  - ")
        ))
    }
}

// ---------- index ----------

fn render_index(guides: &[Guide]) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "<!-- GENERATED by `cargo xtask index` — do not edit by hand -->"
    );
    let _ = writeln!(out, "# Modern Rust Guidance — Guide Index\n");
    let _ = writeln!(
        out,
        "Coverage: stable Rust <= {CUTOFF} (explicit cutoff; nightly/unstable excluded).\n\
         Guides live at `guides/<category>/<id>.md`.\n"
    );
    let mut by_cat: BTreeMap<&str, Vec<&Guide>> = BTreeMap::new();
    for g in guides {
        by_cat.entry(g.meta.category.as_str()).or_default().push(g);
    }
    let mut cats: Vec<&&str> = by_cat.keys().collect();
    cats.sort_by_key(|c| cat_rank(c));
    for cat in cats {
        let _ = writeln!(out, "## {cat}\n");
        let _ = writeln!(out, "| id | title | since | edition | keywords |");
        let _ = writeln!(out, "|---|---|---|---|---|");
        for g in &by_cat[cat] {
            let m = &g.meta;
            let _ = writeln!(
                out,
                "| [{id}](guides/{cat}/{id}.md) | {title} | {since} | {edition} | {kw} |",
                id = m.id,
                title = m.title,
                since = m.since_raw,
                edition = m.edition,
                kw = m.keywords.join(", ")
            );
        }
        let _ = writeln!(out);
    }
    out
}

fn index_path() -> PathBuf {
    skill_dir().join("INDEX.md")
}

fn index_check() -> Result<(), String> {
    let guides = discover_guides()?;
    let want = render_index(&guides);
    let path = index_path();
    let have = fs::read_to_string(&path)
        .map_err(|e| format!("{e} (run `cargo xtask index`)"))?
        .replace("\r\n", "\n");
    if have == want {
        Ok(())
    } else {
        Err("stale — run `cargo xtask index`".into())
    }
}

fn cmd_index(check: bool) -> Result<(), String> {
    let guides = discover_guides()?;
    if check {
        return index_check().map(|()| println!("INDEX.md up to date"));
    }
    let out = render_index(&guides);
    fs::write(index_path(), out).map_err(|e| e.to_string())?;
    println!("wrote {} ({} guides)", index_path().display(), guides.len());
    Ok(())
}

// ---------- verify ----------

struct Block {
    code: String,
    edition: Option<String>,
    line: usize,
    skipped: bool,
    expect_fail: bool,
}

fn extract_blocks(g: &Guide) -> Vec<Block> {
    let mut blocks = vec![];
    // (fence length, info string, code, start line) — a fence only closes on a
    // >= length run of the same char with no trailing info, per CommonMark.
    let mut cur: Option<(usize, String, String, usize)> = None;
    for (i, line) in g.body.lines().enumerate() {
        let lineno = g.body_start_line + i;
        let trimmed = line.trim_start();
        let marker_len = trimmed.chars().take_while(|&c| c == '`').count();
        if cur.is_none() {
            if marker_len >= 3 {
                let info = trimmed[marker_len..].trim().to_string();
                cur = Some((marker_len, info, String::new(), lineno));
            }
            continue;
        }
        let closing =
            marker_len >= cur.as_ref().unwrap().0 && trimmed[marker_len..].trim().is_empty();
        if !closing {
            cur.as_mut().unwrap().2.push_str(line);
            cur.as_mut().unwrap().2.push('\n');
            continue;
        }
        let (_, info, code, start) = cur.take().unwrap();
        let mut rust = false;
        let mut edition = None;
        let mut skipped = false;
        let mut expect_fail = false;
        for (j, tok) in info
            .split([',', ' ', '\t'])
            .filter(|t| !t.is_empty())
            .enumerate()
        {
            let lt = tok.to_ascii_lowercase();
            match (j == 0, lt.as_str()) {
                (true, "rust" | "rs") => rust = true,
                (_, "ignore" | "fragment" | "no-compile") => skipped = true,
                (_, "compile_fail") => expect_fail = true,
                (_, e) if e.starts_with("edition") => {
                    let v = e
                        .trim_start_matches("edition")
                        .trim_start_matches(['-', ':']);
                    if EDITIONS.contains(&v) {
                        edition = Some(v.to_string());
                    } else {
                        eprintln!(
                            "{}: unrecognized edition token `{tok}` in fence at line {start}",
                            g.path.display()
                        );
                    }
                }
                _ => {}
            }
        }
        if rust {
            blocks.push(Block {
                code,
                edition,
                line: start,
                skipped,
                expect_fail,
            });
        }
    }
    if let Some((_, info, _, start)) = &cur {
        eprintln!(
            "{}: unclosed fence at line {start} (info `{info}`)",
            g.path.display()
        );
    }
    blocks
}

fn rustc_cmd(toolchain: Option<&str>) -> Command {
    match toolchain {
        Some(t) => {
            let mut c = Command::new("rustup");
            c.args(["run", t, "rustc"]);
            c
        }
        None => Command::new("rustc"),
    }
}

fn rustc_version(toolchain: Option<&str>) -> Result<Version, String> {
    let out = rustc_cmd(toolchain)
        .arg("--version")
        .output()
        .map_err(|e| format!("failed to run rustc: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "rustc --version failed: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    let stdout = String::from_utf8_lossy(&out.stdout);
    let v = stdout
        .split_whitespace()
        .nth(1)
        .and_then(|s| Version::parse(s.split('-').next().unwrap_or(s)))
        .ok_or_else(|| format!("unparseable rustc --version: {stdout}"))?;
    Ok(v)
}

fn cmd_verify(args: &[String]) -> Result<(), String> {
    let mut toolchain = None;
    let mut strict = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--toolchain" => {
                toolchain = Some(
                    args.get(i + 1)
                        .ok_or("--toolchain needs a toolchain name (e.g. 1.85.0)")?
                        .as_str(),
                );
                i += 1;
            }
            "--strict" => strict = true,
            a => return Err(format!("unknown verify flag `{a}`")),
        }
        i += 1;
    }
    let tc_version = rustc_version(toolchain)?;
    let tc_name = toolchain.unwrap_or("default");
    println!("verify: rustc {tc_version} (toolchain `{tc_name}`)");

    // per-process dir: parallel `cargo xtask verify` runs don't race
    let tmp = out_dir().join(format!("verify-{}", std::process::id()));
    if tmp.exists() {
        fs::remove_dir_all(&tmp).map_err(|e| e.to_string())?;
    }
    fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;

    let guides = discover_guides()?;
    let (mut checked, mut skipped, mut failed) = (0usize, 0usize, vec![]);
    for g in &guides {
        let Some(since) = g.meta.since else { continue };
        if tc_version < since {
            skipped += 1;
            println!("skip {} (since {since} > rustc {tc_version})", g.meta.id);
            if strict {
                failed.push(format!(
                    "{}: toolchain {tc_version} < since {since}",
                    g.meta.id
                ));
            }
            continue;
        }
        let guide_edition = if g.meta.edition == "any" {
            "2021"
        } else {
            g.meta.edition.as_str()
        };
        for (n, b) in extract_blocks(g).iter().enumerate() {
            if b.skipped {
                skipped += 1;
                continue;
            }
            let edition = b.edition.as_deref().unwrap_or(guide_edition);
            let file = tmp.join(format!("{}-{n}.rs", g.meta.id));
            fs::write(&file, &b.code).map_err(|e| e.to_string())?;
            let out = rustc_cmd(toolchain)
                .args(["--edition", edition])
                .args([
                    "--crate-type",
                    "lib",
                    "--emit",
                    "metadata",
                    "--cap-lints",
                    "allow",
                ])
                .arg("--out-dir")
                .arg(&tmp)
                .arg(&file)
                .output()
                .map_err(|e| e.to_string())?;
            if out.status.success() == !b.expect_fail {
                checked += 1;
            } else if b.expect_fail {
                failed.push(format!(
                    "{}:{} ({}-{}): marked compile_fail but compiled",
                    g.path.display(),
                    b.line,
                    g.meta.id,
                    n
                ));
            } else {
                let stderr = String::from_utf8_lossy(&out.stderr);
                failed.push(format!(
                    "{}:{} ({}-{})\n{}",
                    g.path.display(),
                    b.line,
                    g.meta.id,
                    n,
                    stderr.lines().take(15).collect::<Vec<_>>().join("\n")
                ));
            }
        }
    }
    println!("verify: {checked} block(s) checked, {skipped} skipped");
    if failed.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "{} block(s) failed\n{}",
            failed.len(),
            failed.join("\n\n")
        ))
    }
}

// ---------- sync ----------

const SYNC_SECTIONS: &[(&str, &str)] = &[
    ("Language", "lang"),
    ("Libraries", "std"),
    ("Stabilized APIs", "std-api"),
    ("Cargo", "cargo"),
    ("Compiler", "compiler"),
    ("Rustdoc", "rustdoc"),
];

fn cmd_sync(args: &[String]) -> Result<(), String> {
    let mut since = Version(1, 85, 0);
    let mut file = None;
    let mut scaffold = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--since" => {
                let v = args
                    .get(i + 1)
                    .and_then(|s| Version::parse(s))
                    .ok_or("--since needs X.Y[.Z]")?;
                since = v;
                i += 1;
            }
            "--file" => {
                file = Some(PathBuf::from(args.get(i + 1).ok_or("--file needs a path")?));
                i += 1;
            }
            "--scaffold" => scaffold = true,
            a => return Err(format!("unknown sync flag `{a}`")),
        }
        i += 1;
    }
    let path = match file {
        Some(p) => p,
        None => fetch_releases()?,
    };
    let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let items = parse_releases(&text, since);

    let guides = discover_guides()?;
    let corpus: Vec<Vec<String>> = guides
        .iter()
        .flat_map(|g| {
            let mut v = vec![g.meta.id.clone(), g.meta.title.clone()];
            v.extend(g.meta.keywords.clone());
            v.extend(g.meta.supersedes.clone());
            v
        })
        .map(|s| norm_tokens(&s))
        .filter(|t| !t.is_empty())
        .collect();

    let ignore = load_sync_ignore();

    let mut uncovered = vec![];
    let mut ignored = 0usize;
    for (version, section, bullet) in &items {
        // The corpus has no rustdoc category by design — rustdoc tooling churn
        // is out of scope for code-writing agents.
        if section == "rustdoc" {
            ignored += 1;
            continue;
        }
        let toks = norm_tokens(bullet);
        // Coverage check BEFORE the ignore filter — an item matching a guide
        // keyword is reported covered even if an ignore token also hits.
        if corpus.iter().any(|kw| kw_matches(kw, &toks, false)) {
            println!("[covered] {version} {section}: {}", short(bullet));
            continue;
        }
        if ignore.iter().any(|kw| kw_matches(kw, &toks, true)) {
            ignored += 1;
            continue;
        }
        println!("[missing] {version} {section}: {}", short(bullet));
        uncovered.push((version, section, bullet));
    }
    println!(
        "\nsync: {} item(s) since {since}, {} uncovered, {} ignored",
        items.len(),
        uncovered.len(),
        ignored
    );
    if scaffold {
        write_skeletons(&uncovered)?;
    }
    Ok(())
}

/// Tokenize for coverage matching: lowercase, `-`/`/` become spaces, then
/// split on anything that isn't alphanumeric, `:` or `_` (so `Vec::from_fn`,
/// `dep:foo`, `cargo::`, `env::home_dir` stay single tokens).
fn norm_tokens(s: &str) -> Vec<String> {
    s.to_lowercase()
        .replace(['-', '/'], " ")
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == ':' || c == '_'))
        .map(|t| t.trim_start_matches([':', '_', '*']))
        .filter(|t| !t.is_empty())
        .map(str::to_string)
        .collect()
}

/// Does `seg` occur inside `tok` as a whole `::`-delimited chain?
/// "from_fn" ∈ "vec::from_fn"; "mem::swap" ∈ "std::mem::swap" — but "str" ∉
/// "abstract" and a 2-char `!` never matches "assert!".
fn is_segment(seg: &str, tok: &str) -> bool {
    seg.len() >= 3
        && (tok == seg
            || tok.starts_with(&format!("{seg}::"))
            || tok.ends_with(&format!("::{seg}"))
            || tok.contains(&format!("::{seg}::")))
}

/// Does a guide keyword (or ignore line) cover a release bullet's tokens?
/// Multi-token keywords match as a contiguous token window ("let else" covers
/// "let-else"). Single tokens: exact match, `::`-segment match in either
/// direction ("from_fn" covers `Vec::from_fn` and vice versa), or — for
/// keywords ending in `:` like `dep:`/`cargo::` — a token prefix.
/// `prefix` additionally allows plain token prefixes ("socketaddrv" ⊂
/// "socketaddrv4::set_ip"); only the ignore list opts in — guide keywords
/// must name the API precisely.
fn kw_matches(kw: &[String], toks: &[String], prefix: bool) -> bool {
    if kw.is_empty() {
        return false;
    }
    if kw.len() == 1 {
        let k = &kw[0];
        if k.ends_with(':') {
            return toks.iter().any(|t| t.starts_with(k.as_str()));
        }
        return toks.iter().any(|t| {
            t == k
                || is_segment(k, t)
                || is_segment(t, k)
                || (prefix && k.len() >= 4 && t.starts_with(k.as_str()))
        });
    }
    toks.windows(kw.len()).any(|w| w == kw)
}

/// `sync-ignore.txt` at repo root: one pattern per line, matched with the
/// same token rules as guide keywords; matching RELEASES.md bullets are
/// dropped from sync output (intentionally-uncovered items: intrinsics,
/// compat notes, platform churn, etc.).
fn load_sync_ignore() -> Vec<Vec<String>> {
    match fs::read_to_string(root().join("sync-ignore.txt")) {
        Ok(s) => s
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .map(norm_tokens)
            .filter(|t| !t.is_empty())
            .collect(),
        Err(e) => {
            eprintln!("sync-ignore.txt: {e} — ignore filter not applied");
            vec![]
        }
    }
}

fn fetch_releases() -> Result<PathBuf, String> {
    let out_path = out_dir().join("RELEASES.md");
    fs::create_dir_all(out_dir()).map_err(|e| e.to_string())?;
    let status = Command::new("curl")
        .args(["-fsSL", RELEASES_URL, "-o"])
        .arg(&out_path)
        .status()
        .map_err(|e| format!("curl: {e}"))?;
    if !status.success() {
        return Err(format!("curl exited with {status}"));
    }
    Ok(out_path)
}

fn is_setext_underline(t: &str) -> bool {
    !t.is_empty() && (t.chars().all(|c| c == '=') || t.chars().all(|c| c == '-'))
}

fn parse_releases(text: &str, since: Version) -> Vec<(Version, String, String)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut items = vec![];
    let mut version = Version(0, 0, 0);
    let mut section = String::new();
    // index of the item a wrapped continuation line should append to
    let mut last_item: Option<usize> = None;
    for (i, line) in lines.iter().enumerate() {
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        if is_setext_underline(t) {
            continue; // the line above it was a header
        }
        let stripped = t.trim_start_matches('#').trim();
        if let Some(v) = stripped
            .strip_prefix("Version ")
            .and_then(|s| s.split([' ', '(']).next())
            .and_then(Version::parse)
        {
            version = v;
            section.clear();
            last_item = None;
            continue;
        }
        if version < since || version > CUTOFF {
            continue;
        }
        if let Some((_, tag)) = SYNC_SECTIONS
            .iter()
            .find(|(name, _)| stripped.eq_ignore_ascii_case(name))
        {
            section = (*tag).to_string();
            last_item = None;
            continue;
        }
        // Any other heading — ATX (`## Misc`) or setext (`Misc` + `-----` on
        // the next line) — resets the tracked section so its bullets aren't
        // attributed to the previous section.
        let next_is_underline = lines
            .get(i + 1)
            .map(|n| is_setext_underline(n.trim()))
            .unwrap_or(false);
        if t.starts_with('#') || (next_is_underline && !t.starts_with('-')) {
            section.clear();
            last_item = None;
            continue;
        }
        if let Some(bullet) = t.strip_prefix("- ") {
            if !section.is_empty() {
                items.push((version, section.clone(), bullet.to_string()));
                last_item = Some(items.len() - 1);
            }
        } else if let Some(idx) = last_item {
            // wrapped continuation of a bullet: fold into the item text
            items[idx].2.push(' ');
            items[idx].2.push_str(t);
        }
    }
    items
}

fn short(bullet: &str) -> String {
    let bullet = bullet.trim_end_matches('.');
    if bullet.len() <= 100 {
        return bullet.to_string();
    }
    let end = bullet
        .char_indices()
        .map(|(i, _)| i)
        .take_while(|&i| i <= 100)
        .last()
        .unwrap_or(0);
    format!("{}…", &bullet[..end])
}

fn slug(bullet: &str) -> String {
    // Prefer a backticked identifier; else first few words.
    let core = bullet
        .split('`')
        .nth(1)
        .map(|s| s.to_string())
        .unwrap_or_else(|| {
            bullet
                .split_whitespace()
                .take(5)
                .collect::<Vec<_>>()
                .join("-")
        });
    core.to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .take(6)
        .collect::<Vec<_>>()
        .join("-")
}

fn write_skeletons(uncovered: &[(&Version, &String, &String)]) -> Result<(), String> {
    let dir = skill_dir().join("guides/_staging");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    for (version, section, bullet) in uncovered {
        if !matches!(section.as_str(), "lang" | "std" | "std-api" | "cargo") {
            continue;
        }
        let category = if section.as_str() == "std-api" {
            "std"
        } else {
            section.as_str()
        };
        let path = dir.join(format!("{}.md", slug(bullet)));
        if path.exists() {
            eprintln!("scaffold: slug collision, skipped {}", path.display());
            continue;
        }
        let id = path.file_stem().unwrap().to_string_lossy();
        let content = format!(
            "---\n\
             id: {id}\n\
             title: \"TODO: {title}\"\n\
             since: \"{version}\"\n\
             edition: any\n\
             keywords: [TODO]\n\
             supersedes: []\n\
             category: {category}\n\
             status: generated\n\
             ---\n\n\
             # TODO: {title}\n\n\
             > Source: RELEASES.md {version} — {bullet}\n\n\
             ## Modern pattern\n\nTODO\n\n\
             ## Legacy pattern to avoid\n\nTODO\n\n\
             ## Fallback for older Rust\n\nTODO\n",
            title = short(bullet).replace('"', "'"),
        );
        fs::write(&path, content).map_err(|e| e.to_string())?;
        println!("scaffolded {}", path.display());
    }
    Ok(())
}
