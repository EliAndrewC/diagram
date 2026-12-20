// `l7r-gate measure reads --rank` - which `.md` files every transcript of the window read most, how often, by which agent types and
// at what token cost, ranked (477 T113, replacing 477 T102's one-off `md_reads.py`; 461 T211: a repeat analysis is a `measure`
// subcommand).
//
// STREAMED (477 T113; T102's first script read each transcript whole and was killed at 6.8 GB): one transcript at a time, line by
// line, each record parsed and dropped; what a transcript keeps is a pending call's file names and its events' byte counts, never a
// result's text, and what the run keeps is counts by file, plus each line-matched file's lines as 64-bit hashes.
//
// THE METHOD is T102's (`docs/records/measurements/2026-12-07/477-t102-md-reads/results.md`): every `*.jsonl` transcript under a `-diagram*`
// project of `--projects`, a session or a subagent, with a record timestamped in [`--since`, `--until`) (a file last written
// before `--since` is not opened); a record timestamped outside it is skipped, one with no timestamp read. A READ OF A `.md` FILE
// is a Read whose `file_path` ends `.md`; a Grep whose path or glob names one; a Bash naming one and running cat, head, tail, sed,
// awk, less, grep, egrep, rg, wc or nl, its result split equally among the files it names; a Bash `make plan-section`, counted to
// `<plan.md via plan-section>`; and a `nested_memory` attachment (a folder `CLAUDE.md` attached when a file under it is read), its
// content's bytes. Paths are made repository-relative by stripping `/diagram/`, `/diagram/.worktrees/<tree>/` and
// `/diagram/.clones/<clone>/`. A Bash or Grep result's ENTRY bytes for a file `--root` (else the path itself) holds now are only
// its LINE-MATCHED bytes, by `measure reads`' own rule (`super::matched_by`) over that file's lines: a lower bound.
//
// COSTS (bytes are UTF-8 bytes of the text; tokens an ESTIMATE at 4 bytes a token): ENTRY tokens, what a read adds to the context
// once; CARRIED token-calls, entry tokens times the transcript's later model calls (distinct assistant message ids after it), each a
// cache read - an upper bound, since a compaction drops them. The AGENT TYPE is a subagent's `.meta.json` `agentType`; a transcript
// whose first prompt holds `BUILDER-BRIEF` is a builder - `builder`, `builder(<type>)` under another type, `builder(headless)` as a
// session - and any other session `session`.

use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::hash::{Hash, Hasher};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_gate_core::record::args::Parsed;
use l7r_gate_core::record::bundle::thousands;
use serde_json::Value;

use super::{every_transcript, matched_by, text_of};
use crate::measure::events::re;
use crate::measure::reply;
use crate::Reply;

static TREE: LazyLock<Regex> =
    LazyLock::new(|| re(r"^/diagram/(?:\.worktrees/[^/]+/|\.clones/[^/]+/)?"));
static MDPATH: LazyLock<Regex> =
    LazyLock::new(|| re(r#"(?:(?<=\s)|(?<=^)|(?<=['"=<]))([\w./@+-]*[\w-]\.md)\b"#));
static READERS: LazyLock<Regex> =
    LazyLock::new(|| re(r"\b(cat|head|tail|sed|awk|less|grep|egrep|rg|wc|nl)\b"));
static PLANSEC: LazyLock<Regex> = LazyLock::new(|| re(r"\bmake\s+plan-section\b"));

// What `make plan-section` is counted to: it prints plan.md's text without naming the file.
pub const PLAN_SECTION: &str = "<plan.md via plan-section>";

// The classes of files reported together: generated bundles and per-feature files (T102's).
const CLASSES: [(&str, &str); 8] = [
    (
        "lane tier-review bundles .git/l7r-lane/reviews/*.md",
        r"^\.git/l7r-lane/reviews/",
    ),
    (
        "check bundles /tmp/l7r-check/*/MANIFEST.md",
        r"^/tmp/l7r-check/.*MANIFEST\.md$",
    ),
    // a rolled-over tasks.md's parts read as it is (477 T330)
    (
        "specs/*/tasks.md",
        r"^specs/(?:(?:open|closed)/features/)?[^/]+/tasks(\.md|/[^/]+\.md)$",
    ),
    (
        "specs/*/plan.md read directly",
        r"^specs/(?:(?:open|closed)/features/)?[^/]+/plan\.md$",
    ),
    (
        "specs/*/spec.md",
        r"^specs/(?:(?:open|closed)/features/)?[^/]+/spec\.md$",
    ),
    (
        "specs/*/request.md",
        r"^specs/(?:(?:open|closed)/features/)?[^/]+/request\.md$",
    ),
    ("folder CLAUDE.md files", r"(^|/)CLAUDE\.md$"),
    (
        "scripts/container/**.md (builder rules)",
        r"^scripts/container/",
    ),
];

// A path made repository-relative.
#[must_use]
pub fn norm(p: &str) -> String {
    TREE.replace(p, "").into_owned()
}

fn md_paths(text: &str) -> Vec<String> {
    MDPATH
        .captures_iter(text)
        .map_while(Result::ok)
        .filter_map(|c| c.get(1).map(|m| norm(m.as_str())))
        .collect()
}

// The `.md` files a call reads, each getting an equal share of its result; empty where it reads none.
#[must_use]
pub fn targets(tool: &str, input: &Value) -> Vec<String> {
    let get = |k: &str| input.get(k).and_then(Value::as_str).unwrap_or_default();
    let hit = |r: &Regex, s: &str| r.is_match(s).unwrap_or(false);
    match tool {
        "Read"
            if Path::new(get("file_path"))
                .extension()
                .is_some_and(|e| e == "md") =>
        {
            vec![norm(get("file_path"))]
        }
        "Grep" => md_paths(&format!("{} {}", get("path"), get("glob"))),
        "Bash" if hit(&PLANSEC, get("command")) => vec![PLAN_SECTION.to_owned()],
        "Bash" if hit(&READERS, get("command")) => {
            let mut v = md_paths(get("command"));
            v.sort();
            v.dedup();
            v
        }
        _ => Vec::new(),
    }
}

// A transcript's agent type: its `.meta.json`'s beside it for a subagent, a builder by its first prompt.
#[must_use]
pub fn kind_of(path: &Path, first_prompt: &str) -> String {
    let brief = first_prompt.contains("BUILDER-BRIEF");
    if !path.to_string_lossy().contains("/subagents/") {
        return if brief {
            "builder(headless)"
        } else {
            "session"
        }
        .to_owned();
    }
    let meta = path.with_extension("meta.json");
    let t = std::fs::read(meta)
        .ok()
        .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
        .and_then(|v| {
            v.get("agentType")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .unwrap_or_else(|| "?".to_owned());
    if brief && t != "builder" {
        format!("builder({t})")
    } else {
        t
    }
}

fn hash(s: &str) -> u64 {
    let mut h = DefaultHasher::new();
    s.hash(&mut h);
    h.finish()
}

// Each line-matched file's lines as they are now, by hash, read once a run; none where neither `root` nor the path holds it.
pub struct Lines {
    root: PathBuf,
    cache: HashMap<String, Option<HashSet<u64>>>,
}

impl Lines {
    #[must_use]
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
            cache: HashMap::new(),
        }
    }

    fn of(&mut self, fp: &str) -> Option<&HashSet<u64>> {
        let root = &self.root;
        self.cache
            .entry(fp.to_owned())
            .or_insert_with(|| {
                let text = std::fs::read(root.join(fp))
                    .or_else(|_| std::fs::read(fp))
                    .ok()?;
                Some(String::from_utf8_lossy(&text).lines().map(hash).collect())
            })
            .as_ref()
    }
}

// One file's counts over the window.
#[derive(Default)]
pub struct File {
    pub reads: usize,
    // Entry bytes (line-matched for a Bash or Grep result of a file known).
    pub entry: usize,
    // Whole-output bytes, the upper bound.
    pub whole: usize,
    // Entry bytes times later model calls.
    pub carried: usize,
    pub max: usize,
    pub transcripts: usize,
    // Reads and entry bytes by agent type.
    pub kinds: BTreeMap<String, (usize, usize)>,
    pub tools: BTreeMap<String, usize>,
    // Reads and entry bytes by UTC day.
    pub days: BTreeMap<String, (usize, usize)>,
}

// The run's counts.
#[derive(Default)]
pub struct Tally {
    pub files: BTreeMap<String, File>,
    pub scanned: usize,
    pub events: usize,
    pub kinds: BTreeMap<String, (usize, usize)>,
}

// One file's share of a read: the file, its entry and whole bytes.
struct Share(String, usize, usize);

// A transcript's read, kept as counts until its later calls are known.
struct Event {
    shares: Vec<Share>,
    tool: String,
    at: usize,
    day: String,
}

// The window, `[since, until)`, of ISO times.
pub struct Window {
    pub since: String,
    pub until: String,
}

// The shares of a result `text` among `files`: a Bash or Grep result of a file known counts its line-matched bytes.
fn shares(text: &str, files: Vec<String>, tool: &str, lines: &mut Lines) -> Vec<Share> {
    let whole = text.len() / files.len().max(1);
    files
        .into_iter()
        .map(|fp| {
            let name = fp.rsplit('/').next().unwrap_or_default().to_owned();
            let entry = match (tool, lines.of(&fp)) {
                ("Bash" | "Grep", Some(set)) => matched_by(
                    text,
                    |l| set.contains(&hash(l)),
                    |h| h.contains(name.as_str()),
                ),
                _ => whole,
            };
            Share(fp, entry, whole)
        })
        .collect()
}

// A `nested_memory` attachment's path and content.
fn attachment(d: &Value) -> Option<(String, String)> {
    let a = d.get("attachment")?;
    (a.get("type").and_then(Value::as_str) == Some("nested_memory")).then_some(())?;
    let c = a.get("content").unwrap_or(&Value::Null);
    let text = c
        .get("content")
        .unwrap_or(c)
        .as_str()
        .unwrap_or_default()
        .to_owned();
    Some((
        norm(a.get("path").and_then(Value::as_str).unwrap_or_default()),
        text,
    ))
}

// The reads of one transcript, streamed line by line, added to `tally` where it has a record in the window.
pub fn scan(path: &Path, w: &Window, lines: &mut Lines, tally: &mut Tally) {
    let Ok(file) = std::fs::File::open(path) else {
        return;
    };
    let mut pending: HashMap<String, (Vec<String>, String)> = HashMap::new();
    let mut events: Vec<Event> = Vec::new();
    let mut calls: HashSet<String> = HashSet::new();
    let (mut first, mut inwin) = (None::<String>, false);
    for line in BufReader::new(file).split(b'\n').map_while(Result::ok) {
        let Ok(d) = serde_json::from_slice::<Value>(&line) else {
            continue;
        };
        let kind = d.get("type").and_then(Value::as_str).unwrap_or_default();
        let msg = d.get("message").unwrap_or(&Value::Null);
        if kind == "user" && first.is_none() {
            first = Some(text_of(msg.get("content").unwrap_or(&Value::Null)));
        }
        let ts = d
            .get("timestamp")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if !ts.is_empty() {
            if ts < w.since.as_str() || ts >= w.until.as_str() {
                continue;
            }
            inwin = true;
        }
        let day = ts.get(..10).unwrap_or_default().to_owned();
        let blocks = msg
            .get("content")
            .and_then(Value::as_array)
            .map_or(&[][..], Vec::as_slice);
        match kind {
            "assistant" => {
                if let Some(id) = msg.get("id").and_then(Value::as_str) {
                    calls.insert(id.to_owned());
                }
                for b in blocks
                    .iter()
                    .filter(|b| b.get("type").and_then(Value::as_str) == Some("tool_use"))
                {
                    let tool = b.get("name").and_then(Value::as_str).unwrap_or_default();
                    let files = targets(tool, b.get("input").unwrap_or(&Value::Null));
                    if !files.is_empty() {
                        let id = b.get("id").and_then(Value::as_str).unwrap_or_default();
                        pending.insert(id.to_owned(), (files, tool.to_owned()));
                    }
                }
            }
            "user" => {
                for b in blocks {
                    let id = b
                        .get("tool_use_id")
                        .and_then(Value::as_str)
                        .unwrap_or_default();
                    if let Some((files, tool)) = pending.remove(id) {
                        let text = text_of(b.get("content").unwrap_or(&Value::Null));
                        let shares = shares(&text, files, &tool, lines);
                        events.push(Event {
                            shares,
                            tool,
                            at: calls.len(),
                            day: day.clone(),
                        });
                    }
                }
            }
            "attachment" => {
                if let Some((fp, text)) = attachment(&d) {
                    let n = text.len();
                    let shares = vec![Share(fp, n, n)];
                    events.push(Event {
                        shares,
                        tool: "nested_memory".to_owned(),
                        at: calls.len(),
                        day,
                    });
                }
            }
            _ => {}
        }
    }
    if !inwin {
        return;
    }
    tally.scanned += 1;
    let who = kind_of(path, first.as_deref().unwrap_or_default());
    add(tally, &who, events, calls.len());
}

// A transcript's `events` added to `tally` under its agent type `who`, `calls` its model calls in all.
fn add(tally: &mut Tally, who: &str, events: Vec<Event>, calls: usize) {
    let mut seen: HashSet<String> = HashSet::new();
    for e in events {
        let later = calls - e.at;
        for Share(fp, entry, whole) in e.shares {
            tally.events += 1;
            let k = tally.kinds.entry(who.to_owned()).or_default();
            (k.0, k.1) = (k.0 + 1, k.1 + entry);
            let f = tally.files.entry(fp.clone()).or_default();
            f.reads += 1;
            f.entry += entry;
            f.whole += whole;
            f.carried += entry * later;
            f.max = f.max.max(entry);
            f.transcripts += usize::from(seen.insert(fp));
            let k = f.kinds.entry(who.to_owned()).or_default();
            (k.0, k.1) = (k.0 + 1, k.1 + entry);
            *f.tools.entry(e.tool.clone()).or_default() += 1;
            let d = f.days.entry(e.day.clone()).or_default();
            (d.0, d.1) = (d.0 + 1, d.1 + entry);
        }
    }
}

fn size_now(root: &Path, fp: &str) -> Option<u64> {
    [root.join(fp), PathBuf::from(fp)]
        .iter()
        .find_map(|p| std::fs::metadata(p).ok().filter(std::fs::Metadata::is_file))
        .map(|m| m.len())
}

fn k(bytes: usize) -> String {
    format!("{}k", thousands(bytes / 4000))
}

// The report: totals, the ranking of the files over `over` bytes, every file's top `top`, the classes, the top files by day and
// the agent types.
#[must_use]
pub fn report(t: &Tally, w: &Window, root: &Path, over: usize, top: usize) -> String {
    let (entry, carried) = t
        .files
        .values()
        .fold((0, 0), |(a, b), f| (a + f.entry, b + f.carried));
    let mut out = format!(
        "measure reads --rank: {} .. {} (UTC); {} transcripts with records in the window; {} .md read events; {} distinct files\nall .md reads: {} entry tokens; {} carried token-calls\nestimate only (about 4 bytes a token); a Bash or Grep read of a file known counts its line-matched bytes (a lower bound); carried is an upper bound\n",
        w.since, w.until, thousands(t.scanned), thousands(t.events), thousands(t.files.len()), thousands(entry / 4), thousands(carried / 4),
    );
    let mut ranked: Vec<(&String, &File)> = t.files.iter().collect();
    ranked.sort_by(|a, b| b.1.entry.cmp(&a.1.entry).then(a.0.cmp(b.0)));
    let size = |fp: &str| {
        size_now(root, fp).map_or_else(
            || "-".to_owned(),
            |s| thousands(usize::try_from(s).unwrap_or(usize::MAX)),
        )
    };
    let _ = writeln!(out, "\nthe files now over {} bytes, or with one read over it, and the `<...>` counts, by entry tokens:\n\n| rank | file | size now | reads | transcripts | entry tokens | whole-output tokens | carried token-calls | largest read (bytes) | by agent type (reads/entry tokens) | by tool |\n|---|---|---|---|---|---|---|---|---|---|---|", thousands(over));
    let big = ranked.iter().filter(|(fp, f)| {
        fp.starts_with('<')
            || f.max > over
            || size_now(root, fp).is_some_and(|s| usize::try_from(s).unwrap_or(usize::MAX) > over)
    });
    for (i, (fp, f)) in big.take(top).enumerate() {
        let mut kinds: Vec<_> = f.kinds.iter().collect();
        kinds.sort_by(|a, b| b.1 .0.cmp(&a.1 .0).then(a.0.cmp(b.0)));
        let kinds: Vec<String> = kinds
            .iter()
            .take(6)
            .map(|(n, (r, e))| format!("{n} {r}/{}", k(*e)))
            .collect();
        let tools: Vec<String> = f.tools.iter().map(|(n, c)| format!("{n} {c}")).collect();
        let _ = writeln!(
            out,
            "| {} | {fp} | {} | {} | {} | {} | {} | {} | {} | {} | {} |",
            i + 1,
            size(fp),
            thousands(f.reads),
            thousands(f.transcripts),
            thousands(f.entry / 4),
            thousands(f.whole / 4),
            thousands(f.carried / 4),
            thousands(f.max),
            kinds.join(", "),
            tools.join(", "),
        );
    }
    let _ = writeln!(out, "\nevery .md file, the top {top} by entry tokens:\n\n| rank | file | size now | reads | entry tokens | carried token-calls |\n|---|---|---|---|---|---|");
    for (i, (fp, f)) in ranked.iter().take(top).enumerate() {
        let _ = writeln!(
            out,
            "| {} | {fp} | {} | {} | {} | {} |",
            i + 1,
            size(fp),
            thousands(f.reads),
            thousands(f.entry / 4),
            thousands(f.carried / 4)
        );
    }
    out += "\nthe classes:\n\n| class | files | reads | entry tokens | carried token-calls |\n|---|---|---|---|---|\n";
    for (name, pattern) in CLASSES {
        let rx = re(pattern);
        let of: Vec<&File> = t
            .files
            .iter()
            .filter(|(fp, _)| rx.is_match(fp).unwrap_or(false))
            .map(|(_, f)| f)
            .collect();
        let sum = |g: fn(&File) -> usize| thousands(of.iter().map(|f| g(f)).sum::<usize>());
        let _ = writeln!(
            out,
            "| {name} | {} | {} | {} | {} |",
            of.len(),
            sum(|f| f.reads),
            sum(|f| f.entry / 4),
            sum(|f| f.carried / 4)
        );
    }
    out += "\nby UTC day, the top 8 files (reads/entry tokens):\n\n";
    for (fp, f) in ranked.iter().take(8) {
        let days: Vec<String> = f
            .days
            .iter()
            .map(|(d, (r, e))| format!("{} {r}/{}", d.get(5..).unwrap_or(d), k(*e)))
            .collect();
        let _ = writeln!(out, "- {fp}: {}", days.join(", "));
    }
    out += "\nby agent type:\n\n| type | reads | entry tokens |\n|---|---|---|\n";
    let mut kinds: Vec<_> = t.kinds.iter().collect();
    kinds.sort_by(|a, b| b.1 .1.cmp(&a.1 .1).then(a.0.cmp(b.0)));
    for (n, (r, e)) in kinds {
        let _ = writeln!(out, "| {n} | {} | {} |", thousands(*r), thousands(e / 4));
    }
    out
}

// `measure reads --rank --since ISO --until ISO [--over BYTES] [--top N] [--root DIR]`, over `projects`.
pub fn cli(p: &Parsed, projects: &Path, usage: impl Fn(&str) -> Reply) -> Reply {
    let (since, until) = (p.text("--since", ""), p.text("--until", ""));
    let Some(from) = l7r_base::iso::parse(since).filter(|_| l7r_base::iso::parse(until).is_some())
    else {
        return usage("--rank takes --since and --until, ISO times");
    };
    let (Ok(over), Ok(top)) = (
        p.text("--over", "20480").parse::<usize>(),
        p.text("--top", "60").parse::<usize>(),
    ) else {
        return usage("--over and --top take a number");
    };
    let w = Window {
        since: since.to_owned(),
        until: until.to_owned(),
    };
    let root = Path::new(p.text("--root", "."));
    let mut lines = Lines::new(root);
    let mut tally = Tally::default();
    let fresh = |path: &Path| {
        std::fs::metadata(path)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|m| m.duration_since(std::time::UNIX_EPOCH).ok())
            .is_some_and(|d| d.as_secs_f64() >= from)
    };
    for path in every_transcript(projects, fresh) {
        scan(&path, &w, &mut lines, &mut tally);
    }
    reply(report(&tally, &w, root, over, top), String::new(), 0)
}

#[cfg(test)]
mod tests;
