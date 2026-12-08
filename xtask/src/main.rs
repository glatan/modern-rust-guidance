//! Maintenance automation for modern-rust-guidance.
//!
//! Commands:
//!   lint                              validate guide frontmatter & INDEX.md freshness
//!   index [--check]                   regenerate skills/modern-rust-guidance/INDEX.md
//!   verify [--toolchain T] [--strict] compile-check ```rust blocks in guides
//!   sync [--since V] [--file P] [--scaffold] [--check]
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
         \x20 sync [--since V] [--file P] [--scaffold] [--check]\n\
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

fn unescape_double(inner: &str) -> Result<String, String> {
    let mut out = String::new();
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        let Some(esc) = chars.next() else {
            return Err("unterminated escape in double-quoted scalar".into());
        };
        match esc {
            '0' => out.push('\0'),
            'a' => out.push('\x07'),
            'b' => out.push('\x08'),
            't' => out.push('\t'),
            'n' => out.push('\n'),
            'v' => out.push('\x0b'),
            'f' => out.push('\x0c'),
            'r' => out.push('\r'),
            'e' => out.push('\x1b'),
            '"' => out.push('"'),
            '/' => out.push('/'),
            '\\' => out.push('\\'),
            ' ' => out.push(' '),
            'N' => out.push('\u{85}'),
            '_' => out.push('\u{a0}'),
            'L' => out.push('\u{2028}'),
            'P' => out.push('\u{2029}'),
            'x' | 'u' | 'U' => {
                let digits = match esc {
                    'x' => 2,
                    'u' => 4,
                    _ => 8,
                };
                let mut value = 0u32;
                for _ in 0..digits {
                    let Some(h) = chars.next() else {
                        return Err("short unicode escape in double-quoted scalar".into());
                    };
                    let Some(d) = h.to_digit(16) else {
                        return Err(format!("invalid hex digit `{h}` in unicode escape"));
                    };
                    value = value * 16 + d;
                }
                let Some(ch) = char::from_u32(value) else {
                    return Err(format!("invalid unicode scalar U+{value:X}"));
                };
                out.push(ch);
            }
            other => {
                return Err(format!(
                    "unsupported escape `\\{other}` in double-quoted scalar"
                ));
            }
        }
    }
    Ok(out)
}

fn double_quoted(v: &str) -> Result<String, String> {
    let rest = v.strip_prefix('"').unwrap_or(v);
    let bytes = rest.as_bytes();
    let mut escaped = false;
    for i in 0..bytes.len() {
        if escaped {
            escaped = false;
        } else if bytes[i] == b'\\' {
            escaped = true;
        } else if bytes[i] == b'"' {
            if rest[i + 1..].trim().is_empty() {
                return unescape_double(&rest[..i]);
            }
            return Err("trailing characters after double-quoted scalar".into());
        }
    }
    Err("unterminated double-quoted scalar".into())
}

fn single_quoted(v: &str) -> Result<String, String> {
    let rest = v.strip_prefix('\'').unwrap_or(v);
    let bytes = rest.as_bytes();
    let mut out = String::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'\'' {
            let ch = rest[i..].chars().next().ok_or("invalid utf-8 boundary")?;
            out.push(ch);
            i += ch.len_utf8();
            continue;
        }
        if bytes.get(i + 1) == Some(&b'\'') {
            out.push('\'');
            i += 2;
            continue;
        }
        if rest[i + 1..].trim().is_empty() {
            return Ok(out);
        }
        return Err("trailing characters after single-quoted scalar".into());
    }
    Err("unterminated single-quoted scalar".into())
}

fn scalar(v: &str) -> Result<String, String> {
    let v = v.trim();
    if v.starts_with('"') {
        double_quoted(v)
    } else if v.starts_with('\'') {
        single_quoted(v)
    } else {
        Ok(v.to_string())
    }
}

fn list(v: &str) -> Result<Vec<String>, String> {
    let v = v.trim();
    if !v.starts_with('[') || !v.ends_with(']') {
        return Err("expected a flow list `[item, ...]`".into());
    }
    let inner = &v[1..v.len() - 1];
    let bytes = inner.as_bytes();
    let mut out = vec![];
    let mut i = 0;
    while i < bytes.len() {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i == bytes.len() {
            break;
        }
        let item = if bytes[i] == b'"' {
            let start = i + 1;
            let mut j = start;
            let mut escaped = false;
            let mut close = None;
            while j < bytes.len() {
                if escaped {
                    escaped = false;
                } else if bytes[j] == b'\\' {
                    escaped = true;
                } else if bytes[j] == b'"' {
                    close = Some(j);
                    break;
                }
                j += 1;
            }
            let Some(close) = close else {
                return Err("unterminated double-quoted list item".into());
            };
            let item = unescape_double(&inner[start..close])?;
            i = close + 1;
            item
        } else if bytes[i] == b'\'' {
            let start = i + 1;
            let mut j = start;
            let mut item = String::new();
            let mut close = None;
            while j < bytes.len() {
                if bytes[j] == b'\'' {
                    if bytes.get(j + 1) == Some(&b'\'') {
                        item.push('\'');
                        j += 2;
                        continue;
                    }
                    close = Some(j);
                    break;
                }
                let ch = inner[j..].chars().next().ok_or("invalid utf-8 boundary")?;
                item.push(ch);
                j += ch.len_utf8();
            }
            let Some(close) = close else {
                return Err("unterminated single-quoted list item".into());
            };
            let _ = start;
            i = close + 1;
            item
        } else {
            let start = i;
            while i < bytes.len() && bytes[i] != b',' {
                i += 1;
            }
            inner[start..i].trim().to_string()
        };
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i < bytes.len() {
            if bytes[i] != b',' {
                return Err(format!("expected `,` after list item at byte {i}"));
            }
            i += 1;
        }
        if item.is_empty() {
            return Err("empty list item".into());
        }
        out.push(item);
    }
    Ok(out)
}

fn parse_meta(fm: &str, path: &Path) -> Result<Meta, String> {
    let mut meta = Meta::default();
    for (i, line) in fm.lines().enumerate() {
        let line = line.trim_end();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with(char::is_whitespace) {
            return Err(format!(
                "{}: frontmatter line {}: indented continuations/block lists are not supported; use flow lists",
                path.display(),
                i + 1
            ));
        }
        let Some((key, value)) = line.split_once(':') else {
            return Err(format!(
                "{}: frontmatter line {}: expected `key: value`, got `{line}`",
                path.display(),
                i + 1
            ));
        };
        let at = |e: String| format!("{}: frontmatter line {}: {e}", path.display(), i + 1);
        match key.trim() {
            "id" => meta.id = scalar(value).map_err(at)?,
            "title" => meta.title = scalar(value).map_err(at)?,
            "since" => {
                meta.since_raw = scalar(value).map_err(at)?;
                meta.since = Version::parse(&meta.since_raw);
            }
            "edition" => meta.edition = scalar(value).map_err(at)?,
            "category" => meta.category = scalar(value).map_err(at)?,
            "status" => meta.status = scalar(value).map_err(at)?,
            "keywords" => meta.keywords = list(value).map_err(at)?,
            "supersedes" => meta.supersedes = list(value).map_err(at)?,
            "legacy-patterns" => meta.legacy_patterns = list(value).map_err(at)?,
            _ => {} // forward-compatible: ignore unknown keys
        }
    }
    Ok(meta)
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
    let meta = parse_meta(fm, path)?;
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
        if let Err(e) = extract_blocks(g) {
            problems.push(e);
        }
        for pat in &m.legacy_patterns {
            if pat.contains("//") && !pat.contains("://") {
                problems.push(format!(
                    "{}: legacy-pattern `{pat}` contains a comment; keep patterns grep-able",
                    at()
                ));
            }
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

fn md_cell(s: &str) -> String {
    s.replace('|', "\\|")
}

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
                title = md_cell(&m.title),
                since = m.since_raw,
                edition = m.edition,
                kw = md_cell(&m.keywords.join(", "))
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

fn extract_blocks(g: &Guide) -> Result<Vec<Block>, String> {
    let mut blocks = vec![];
    let mut errors = vec![];
    // (fence char, fence length, info string, code, start line) — a fence only
    // closes on a >= length run of the same char with no trailing info, per CommonMark.
    let mut cur: Option<(char, usize, String, String, usize)> = None;
    for (i, line) in g.body.lines().enumerate() {
        let lineno = g.body_start_line + i;
        let trimmed = line.trim_start();
        let marker = match trimmed.chars().next() {
            Some('`') => '`',
            Some('~') => '~',
            _ => '\0',
        };
        let marker_len = trimmed.chars().take_while(|&c| c == marker).count();
        if cur.is_none() {
            if marker_len >= 3 {
                let info = trimmed[marker_len..].trim().to_string();
                cur = Some((marker, marker_len, info, String::new(), lineno));
            }
            continue;
        }
        let closing = marker == cur.as_ref().unwrap().0
            && marker_len >= cur.as_ref().unwrap().1
            && trimmed[marker_len..].trim().is_empty();
        if !closing {
            cur.as_mut().unwrap().3.push_str(line);
            cur.as_mut().unwrap().3.push('\n');
            continue;
        }
        let (_, _, info, code, start) = cur.take().unwrap();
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
                        errors.push(format!(
                            "{}: unrecognized edition token `{tok}` in fence at line {start}",
                            g.path.display()
                        ));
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
    if let Some((_, _, info, _, start)) = &cur {
        errors.push(format!(
            "{}: unclosed fence at line {start} (info `{info}`)",
            g.path.display()
        ));
    }
    if errors.is_empty() {
        Ok(blocks)
    } else {
        Err(errors.join("\n"))
    }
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

struct VerifyTempDir(PathBuf);

impl Drop for VerifyTempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct VerifyJob {
    guide_id: String,
    guide_path: String,
    block_line: usize,
    block_index: usize,
    code: String,
    edition: String,
    expect_fail: bool,
}

fn run_verify_job(job: &VerifyJob, tmp: &Path, toolchain: Option<&str>) -> Result<(), String> {
    let file = tmp.join(format!("{}-{}.rs", job.guide_id, job.block_index));
    fs::write(&file, &job.code).map_err(|e| e.to_string())?;
    let out = rustc_cmd(toolchain)
        .args(["--edition", &job.edition])
        .args([
            "--crate-type",
            "lib",
            "--emit",
            "metadata",
            "--cap-lints",
            "allow",
        ])
        .arg("--out-dir")
        .arg(tmp)
        .arg(&file)
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() == !job.expect_fail {
        return Ok(());
    }
    let at = format!(
        "{}:{} ({}-{})",
        job.guide_path, job.block_line, job.guide_id, job.block_index
    );
    if job.expect_fail {
        Err(format!("{at}: marked compile_fail but compiled"))
    } else {
        let stderr = String::from_utf8_lossy(&out.stderr);
        Err(format!(
            "{at}\n{}",
            stderr.lines().take(15).collect::<Vec<_>>().join("\n")
        ))
    }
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

    // per-process dir: parallel `cargo xtask verify` runs don't race; Drop removes it.
    let tmp = out_dir().join(format!("verify-{}", std::process::id()));
    if tmp.exists() {
        fs::remove_dir_all(&tmp).map_err(|e| e.to_string())?;
    }
    fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
    let _tmp_guard = VerifyTempDir(tmp.clone());

    let guides = discover_guides()?;
    let (mut skipped_guides, mut skipped_blocks) = (0usize, 0usize);
    let mut jobs = vec![];
    let mut failed = vec![];
    for g in &guides {
        let Some(since) = g.meta.since else { continue };
        if tc_version < since {
            skipped_guides += 1;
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
        for (n, b) in extract_blocks(g)?.iter().enumerate() {
            if b.skipped {
                skipped_blocks += 1;
                continue;
            }
            jobs.push(VerifyJob {
                guide_id: g.meta.id.clone(),
                guide_path: g.path.display().to_string(),
                block_line: b.line,
                block_index: n,
                code: b.code.clone(),
                edition: b.edition.as_deref().unwrap_or(guide_edition).to_string(),
                expect_fail: b.expect_fail,
            });
        }
    }

    let workers = std::thread::available_parallelism()
        .map_or(4, |n| n.get())
        .min(jobs.len().max(1));
    let chunk_len = jobs.len().div_ceil(workers).max(1);
    let joined = std::thread::scope(|scope| {
        let mut handles = vec![];
        for chunk in jobs.chunks(chunk_len) {
            handles.push(scope.spawn(|| {
                chunk
                    .iter()
                    .map(|job| run_verify_job(job, &tmp, toolchain))
                    .collect::<Vec<_>>()
            }));
        }
        handles.into_iter().map(|h| h.join()).collect::<Vec<_>>()
    });
    let mut checked = 0usize;
    for thread_result in joined {
        let outcomes = thread_result.map_err(|_| "verify worker thread panicked".to_string())?;
        for outcome in outcomes {
            match outcome {
                Ok(()) => checked += 1,
                Err(e) => failed.push(e),
            }
        }
    }
    println!(
        "verify: {checked} block(s) checked, {skipped_blocks} block(s) skipped, {skipped_guides} guide(s) skipped"
    );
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
    let mut check = false;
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
            "--check" => check = true,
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
        let coverage = coverage_tokens(bullet);
        // Coverage check BEFORE the ignore filter — an item matching a guide
        // keyword is reported covered even if an ignore token also hits.
        if corpus.iter().any(|kw| guide_kw_matches(kw, &coverage)) {
            println!("[covered] {version} {section}: {}", short(bullet));
            continue;
        }
        if ignore.iter().any(|kw| ignore_kw_matches(kw, &coverage)) {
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
    if check && !uncovered.is_empty() {
        return Err(format!("{} uncovered item(s)", uncovered.len()));
    }
    Ok(())
}

/// Remove Markdown link destinations before tokenizing. Otherwise every docs
/// URL contributes low-signal tokens such as `std`, `macro`, or a type name
/// from `struct.LazyLock.html`, which defeats precise coverage matching.
fn coverage_text(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = String::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'(' && i > 0 && bytes[i - 1] == b']' {
            i += 1;
            while i < bytes.len() && bytes[i] != b')' {
                i += 1;
            }
            i = (i + 1).min(bytes.len());
            continue;
        }
        let ch = s[i..]
            .chars()
            .next()
            .ok_or("invalid utf-8 boundary")
            .unwrap_or('\u{fffd}');
        out.push(ch);
        i += ch.len_utf8();
    }
    out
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

/// Does either chain name the other as a terminal `::` segment?
/// `mem::swap` matches `std::mem::swap`, and `push_mut` matches
/// `Vec::push_mut`; importantly, `LazyLock` does not match `LazyLock::get`,
/// and a bare `std` token does not match every `std::*` API.
fn is_suffix_chain(keyword: &str, token: &str) -> bool {
    if keyword == token {
        return true;
    }
    // A guide may name an API less fully than the release note
    // (`mem::swap` covers `std::mem::swap`), but not the reverse: a qualified
    // keyword must never match a shorter bare prose token such as `error`.
    if keyword.len() < 3 || token.len() < 3 {
        return false;
    }
    if token.ends_with(&format!("::{keyword}")) {
        return true;
    }
    // RELEASES.md writes `AtomicIn`/`AtomicUn` as placeholders for the signed
    // and unsigned atomic integer families. Treat the concrete guide spelling
    // (`AtomicIsize`/`AtomicUsize`) as coverage of those template entries.
    let aliased = if let Some(rest) = token.strip_prefix("atomicin::") {
        format!("atomicisize::{rest}")
    } else if let Some(rest) = token.strip_prefix("atomicun::") {
        format!("atomicusize::{rest}")
    } else {
        return false;
    };
    aliased == keyword || aliased.ends_with(&format!("::{keyword}"))
}

struct CoverageTokens {
    /// Tokens from the visible prose, with Markdown link destinations removed.
    text: Vec<String>,
    /// Tokens inside each inline code span. Hyphens are preserved here so a
    /// flag such as `--manifest-path` does not degenerate into the broad word
    /// `path`.
    code_spans: Vec<Vec<String>>,
}

/// Tokenize an inline code span. Unlike prose tokenization, `-` is retained:
/// in code it is often part of a flag or placeholder rather than whitespace.
fn norm_code_tokens(s: &str) -> Vec<String> {
    s.to_lowercase()
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == ':' || c == '_' || c == '-'))
        .map(|t| t.trim_matches([':', '_', '*', '-']))
        .filter(|t| !t.is_empty())
        .map(str::to_string)
        .collect()
}

fn coverage_tokens(s: &str) -> CoverageTokens {
    let text = coverage_text(s);
    let code_spans = text
        .split('`')
        .enumerate()
        .filter(|(i, _)| i % 2 == 1)
        .map(|(_, span)| norm_code_tokens(span))
        .filter(|span| !span.is_empty())
        .collect();
    CoverageTokens {
        text: norm_tokens(&text),
        code_spans,
    }
}

fn window_matches(kw: &[String], toks: &[String]) -> bool {
    toks.windows(kw.len()).any(|w| w == kw)
}

/// Guide coverage is deliberately stricter than ignore-list matching: a
/// single-word guide keyword only counts when it appears in inline code/API
/// surface. Ordinary prose uses of `Path`, `From`, `error`, `macro`, and
/// similar broad words are not evidence that a guide covers the release item.
fn guide_kw_matches(kw: &[String], coverage: &CoverageTokens) -> bool {
    if kw.is_empty() {
        return false;
    }
    if kw.len() > 1 {
        return window_matches(kw, &coverage.text)
            || coverage
                .code_spans
                .iter()
                .any(|span| window_matches(kw, span));
    }
    let k = &kw[0];
    coverage.code_spans.iter().flatten().any(|t| {
        if k.ends_with(':') {
            t.starts_with(k.as_str())
        } else {
            is_suffix_chain(k, t)
        }
    }) || (k.contains('_') && k.len() >= 8 && coverage.text.iter().any(|t| t == k))
}

/// Ignore patterns are explicit human dispositions, so plain English words may
/// match prose. API-shaped patterns containing `::` remain code-span-only so
/// `Layout::extend` does not ignore an unrelated bullet about the `Extend`
/// trait.
fn ignore_kw_matches(kw: &[String], coverage: &CoverageTokens) -> bool {
    if kw.is_empty() {
        return false;
    }
    if kw.len() > 1 {
        return window_matches(kw, &coverage.text);
    }
    let k = &kw[0];
    if k.ends_with(':') {
        return coverage.text.iter().any(|t| t.starts_with(k.as_str()));
    }
    if k.contains("::") {
        return coverage
            .code_spans
            .iter()
            .flatten()
            .any(|t| is_suffix_chain(k, t));
    }
    if coverage
        .text
        .iter()
        .any(|t| t == k || (k.len() >= 4 && t.starts_with(k.as_str())))
    {
        return true;
    }
    coverage
        .code_spans
        .iter()
        .flatten()
        .any(|t| is_suffix_chain(k, t))
}

/// `sync-ignore.txt` at repo root: one pattern per line. Plain words match
/// prose tokens; API-shaped `::` patterns are confined to inline code spans;
/// matching RELEASES.md bullets are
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
            last_item = None;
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
        if let Some(bullet) = line.strip_prefix("- ") {
            if !section.is_empty() {
                items.push((version, section.clone(), bullet.trim().to_string()));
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scalar_unescapes_double_quotes() {
        assert_eq!(
            scalar(r#""c\"...\" literals""#).unwrap(),
            "c\"...\" literals"
        );
        assert_eq!(
            scalar(r#""concat!(\"str\", \"\\0\")""#).unwrap(),
            "concat!(\"str\", \"\\0\")"
        );
    }

    #[test]
    fn list_keeps_commas_inside_quotes() {
        let got = list(r#"["fetch_add(1, SeqCst)", "sort_by(|a,b|", 'x,y']"#).unwrap();
        assert_eq!(got, vec!["fetch_add(1, SeqCst)", "sort_by(|a,b|", "x,y"]);
    }

    #[test]
    fn list_rejects_unterminated_quotes() {
        assert!(list(r#"["abc]"#).is_err());
    }

    #[test]
    fn parse_meta_rejects_block_lists() {
        let fm = "id: x\n  - abc\nkeywords: [x]\n";
        let err = match parse_meta(fm, Path::new("x.md")) {
            Err(e) => e,
            Ok(_) => panic!("block list unexpectedly accepted"),
        };
        assert!(err.contains("block lists are not supported"));
    }

    #[test]
    fn extract_blocks_rejects_bad_edition_and_unclosed_fence() {
        let g = Guide {
            path: PathBuf::from("guide.md"),
            meta: Meta::default(),
            body: "```rust,edition-2027\nfn x() {}\n```\n```rust\nfn y() {}\n".into(),
            body_start_line: 10,
        };
        let err = match extract_blocks(&g) {
            Err(e) => e,
            Ok(_) => panic!("invalid fences unexpectedly accepted"),
        };
        assert!(err.contains("unrecognized edition token"));
        assert!(err.contains("unclosed fence"));
    }

    #[test]
    fn qualified_segments_match_but_bare_segments_do_not() {
        let swap = coverage_tokens(
            "[`std::mem::swap`](https://doc.rust-lang.org/stable/std/mem/fn.swap.html)",
        );
        assert!(guide_kw_matches(&norm_tokens("mem::swap"), &swap));
        let lazy = coverage_tokens(
            "[`LazyLock::get`](https://doc.rust-lang.org/stable/std/sync/struct.LazyLock.html#method.get)",
        );
        assert!(!guide_kw_matches(&norm_tokens("std::error::Error"), &lazy));
        assert!(!guide_kw_matches(&norm_tokens("LazyLock"), &lazy));
        assert!(guide_kw_matches(&norm_tokens("LazyLock::get"), &lazy));
    }

    #[test]
    fn prose_uses_of_broad_keywords_do_not_count_as_coverage() {
        let flag =
            coverage_tokens("[Add `-m` shorthand for `--manifest-path`](https://example.test)");
        assert!(!guide_kw_matches(&norm_tokens("Path"), &flag));
        let curl = coverage_tokens(
            "[Remove `curl` dependency from `crates-io` crate](https://example.test)",
        );
        assert!(!guide_kw_matches(&norm_tokens("From"), &curl));
        let api = coverage_tokens("[`Vec::push_mut`](https://example.test)");
        assert!(guide_kw_matches(&norm_tokens("push_mut"), &api));
    }

    #[test]
    fn md_cell_escapes_pipes() {
        assert_eq!(md_cell("a|b"), "a\\|b");
    }

    #[test]
    fn parse_releases_reads_sections_and_continuations() {
        let text = "Version 1.100.0 (2026-11-12)\n==========================\n\nLanguage\n--------\n\n- Stabilize `cfg_select!`\n  with continuation\n\nCargo\n-----\n\n- Add build.warnings\n";
        let items = parse_releases(text, Version(1, 100, 0));
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].1, "lang");
        assert!(items[0].2.contains("with continuation"));
        assert_eq!(items[1].1, "cargo");
    }

    #[test]
    fn parse_releases_folds_nested_bullets_into_parent() {
        let text = "Version 1.100.0 (2026-11-12)
==========================

Language
--------

- Parent lint
    - nested detail
";
        let items = parse_releases(text, Version(1, 100, 0));
        assert_eq!(items.len(), 1);
        assert!(items[0].2.contains("nested detail"));
    }
}
