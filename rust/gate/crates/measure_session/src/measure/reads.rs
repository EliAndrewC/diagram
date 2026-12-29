// `karo-gate measure reads`: the bytes that builders' tool calls return from named files, by day and window. With `--rank`, every
// transcript's reads of every `.md` file, ranked (`reads/rank.rs`). It is a subcommand because the analysis is asked for again and
// again, and a scratch script of it would only be copied each time.
//
// A builder is a subagent transcript under a `-karo*` project of `--projects` whose first prompt has a `BUILDER-BRIEF <feature>
// T<n>` line. It is counted where the UTC day of its first timestamp is one of `--day`'s (a comma list) and, with `--before`, where it
// started before that ISO time. A call counts when a Read's path, a Grep tool's path or glob, or a Bash's command matches a `--name`
// pattern, or a Bash's command matches `--also` (a command that prints the files' text without naming them, as `make plan-section`
// does). Each call has two counts:
// - WHOLE-OUTPUT: every byte of its result, an upper bound when one Bash also ran something else;
// - LINE-MATCHED: only the result's lines found in the named files: the tracked files at `--root` that a `--name` matches, as they are
//   now, and every line added to or removed from such a file since the UTC midnight that opens the window's first day (`git log --all
//   -p`), so a line read that day and changed since still counts. It is a lower bound: a line read from a tree on an older base, or
//   text moved in from another file, is in neither. A line of `LONE` characters or more counts when found (after a `grep -n` or Read
//   line-number prefix is stripped); a shorter or blank one only right after a line that counted; a `==> ` header counts where it names
//   a matched file.
//
// Bytes are UTF-8 bytes of the tool result's text; tokens are an estimate at about 4 bytes a token.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fmt::Write as _;
use std::hash::BuildHasher;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_base::diff::{rows, Row};
use karo_gate_core::record::args::{given_root, parse, Spec};
use karo_gate_core::record::bundle::thousands;
use serde_json::Value;

use super::events::re;
use super::reply;
use crate::Reply;

// A line this long or longer counts alone when found. A shorter one (`---`, `|---|`, a blank) is in every file, so it counts only right
// after a line that counted.
const LONE: usize = 20;

static BRIEF: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^BUILDER-BRIEF (\S+) ([ST]\d+[a-z]?)"));
// A Read's `cat -n` prefix (`   12\t` or `12→`) or a `grep -n` one (`path:12:`, `12-`).
static PREFIX: LazyLock<Regex> =
    LazyLock::new(|| re("^(\\s*\\d+[\\t\u{2192}]|[^\\s:]*:?\\d+[:-])"));
static GREP: LazyLock<Regex> = LazyLock::new(|| re(r"\b(rg|grep|egrep)\b"));
static SED: LazyLock<Regex> = LazyLock::new(|| re(r"\bsed\b"));
static AWK: LazyLock<Regex> = LazyLock::new(|| re(r"\bawk\b"));
static CAT: LazyLock<Regex> = LazyLock::new(|| re(r"\b(cat|head|tail)\b"));

// What is asked: the patterns, the window and who is left out.
pub struct Ask {
    pub names: Vec<Regex>,
    pub also: Option<Regex>,
    pub days: Vec<String>,
    pub before: Option<String>,
    // `<feature> T<n>` of builders left out (the measuring builder's own).
    pub skip: Vec<String>,
}

impl Ask {
    fn named(&self, text: &str) -> bool {
        self.names.iter().any(|r| r.is_match(text).unwrap_or(false))
    }

    // The call's shape, where it counts.
    fn shape(&self, tool: &str, input: &Value) -> Option<String> {
        let get = |k: &str| input.get(k).and_then(Value::as_str).unwrap_or_default();
        match tool {
            "Read" if self.named(get("file_path")) => {
                Some(
                    if input.get("offset").is_some_and(truthy)
                        || input.get("limit").is_some_and(truthy)
                    {
                        "Read with offset/limit"
                    } else {
                        "Read whole file"
                    }
                    .to_owned(),
                )
            }
            "Grep" if self.named(&format!("{} {}", get("path"), get("glob"))) => {
                Some("Grep tool".to_owned())
            }
            "Bash" => self.bash_shape(get("command")),
            _ => None,
        }
    }

    fn bash_shape(&self, cmd: &str) -> Option<String> {
        let named = self.named(cmd);
        let also = self
            .also
            .as_ref()
            .and_then(|r| r.find(cmd).ok().flatten())
            .map(|m| m.as_str().to_owned());
        let hit = |r: &Regex| r.is_match(cmd).unwrap_or(false);
        Some(match (also, named) {
            (Some(a), false) => a,
            (Some(a), true) => format!("{a} + named file"),
            (None, false) => return None,
            (None, true) if hit(&GREP) => "grep".to_owned(),
            (None, true) if hit(&SED) => "sed range".to_owned(),
            (None, true) if hit(&AWK) => "awk".to_owned(),
            (None, true) if hit(&CAT) => "cat/head/tail".to_owned(),
            (None, true) => "other bash".to_owned(),
        })
    }
}

fn truthy(v: &Value) -> bool {
    !matches!(v, Value::Null | Value::Bool(false)) && v.as_u64() != Some(0)
}

// One counted call: its shape, whole-output and line-matched bytes, and what it named.
pub struct Call {
    pub shape: String,
    pub whole: usize,
    pub matched: usize,
    pub what: String,
}

// One builder's transcript, counted.
pub struct Builder {
    pub task: String,
    pub ts: String,
    // Every tool result's bytes.
    pub total: usize,
    pub calls: Vec<Call>,
}

impl Builder {
    fn whole(&self) -> usize {
        self.calls.iter().map(|c| c.whole).sum()
    }

    fn matched(&self) -> usize {
        self.calls.iter().map(|c| c.matched).sum()
    }
}

// A tool result's (or a prompt's) text: a string, or its text blocks joined.
fn text_of(c: &Value) -> String {
    match c {
        Value::String(s) => s.clone(),
        Value::Array(blocks) => blocks
            .iter()
            .filter(|b| b.get("type").and_then(Value::as_str) == Some("text"))
            .filter_map(|b| b.get("text").and_then(Value::as_str))
            .collect(),
        _ => String::new(),
    }
}

// The bytes of `text` that are the named files' text (the module's LINE-MATCHED).
#[must_use]
pub fn matched<S: BuildHasher>(text: &str, lines: &HashSet<String, S>, ask: &Ask) -> usize {
    matched_by(text, |l| lines.contains(l), |h| ask.named(h))
}

// [`matched`]'s rule over any set of known lines (`known`) and any test of a `==> ` header (`header`), for `measure reads --rank`,
// which knows each file's lines by their hashes.
pub fn matched_by(
    text: &str,
    known: impl Fn(&str) -> bool,
    header: impl Fn(&str) -> bool,
) -> usize {
    let (mut total, mut prev) = (0, false);
    let mut segs = text.split('\n').peekable();
    while let Some(ln) = segs.next() {
        let body = PREFIX.replace(ln, "");
        let ok = if ln.starts_with("==> ") && header(ln) {
            true
        } else if body.trim().chars().count() >= LONE {
            known(body.as_ref()) || known(ln)
        } else {
            prev && (body.trim().is_empty() || known(body.as_ref()))
        };
        if ok {
            // a newline only where one follows: the last segment has none
            total += ln.len() + usize::from(segs.peek().is_some());
        }
        prev = ok;
    }
    total
}

// `git -C root <args>`'s output, read lossily; empty where it fails.
pub(super) fn git(root: &Path, args: &[&str]) -> String {
    karo_os::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(root)
            .args(args),
    )
    .ok()
    .filter(|o| o.status.success())
    .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
    .unwrap_or_default()
}

// Every line of the named files at `root` now, and every line added or removed in them since `since` (a `YYYY-MM-DD` day), from
// that day's UTC midnight. The hour and zone are given because git reads a bare date as that day at the current local time, and the
// bound would move with the run.
#[must_use]
pub fn known_lines(root: &Path, ask: &Ask, since: &str) -> HashSet<String> {
    let mut out = HashSet::new();
    for path in git(root, &["ls-files"]).lines().filter(|p| ask.named(p)) {
        let text = String::from_utf8_lossy(&std::fs::read(root.join(path)).unwrap_or_default())
            .into_owned();
        out.extend(text.lines().map(str::to_owned));
    }
    let since = format!("--since={since}T00:00:00+0000");
    let touched: BTreeSet<String> =
        git(root, &["log", "--all", &since, "--format=", "--name-only"])
            .lines()
            .filter(|p| !p.is_empty() && ask.named(p))
            .map(str::to_owned)
            .collect();
    if !touched.is_empty() {
        let mut args = vec!["log", "--all", &since, "--format=", "-p", "--"];
        args.extend(touched.iter().map(String::as_str));
        for row in rows(&git(root, &args)) {
            if let Row::Added(_, text) | Row::Removed(_, text) = row {
                out.insert(text.to_owned());
            }
        }
    }
    out
}

// Every subagent transcript under the `-karo*` projects of `projects`, one for each file name, in path order.
#[must_use]
pub fn transcripts(projects: &Path) -> Vec<PathBuf> {
    every_transcript(projects, |p| p.to_string_lossy().contains("/subagents/"))
}

// Every transcript under the `-karo*` projects of `projects` that `keep` keeps, one for each file name, in path order.
pub fn every_transcript(projects: &Path, keep: impl Fn(&Path) -> bool) -> Vec<PathBuf> {
    fn walk(dir: &Path, keep: &dyn Fn(&Path) -> bool, out: &mut Vec<PathBuf>) {
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, keep, out);
            } else if p.extension().is_some_and(|x| x == "jsonl") && keep(&p) {
                out.push(p);
            }
        }
    }
    let mut all = Vec::new();
    for e in std::fs::read_dir(projects).into_iter().flatten().flatten() {
        if e.file_name().to_string_lossy().starts_with("-karo") {
            walk(&e.path(), &keep, &mut all);
        }
    }
    all.sort();
    let mut seen = HashSet::new();
    all.retain(|p| seen.insert(p.file_name().map(std::ffi::OsStr::to_os_string)));
    all
}

// The builder of `path`, counted, where it is one in the asked window.
#[must_use]
pub fn builder<S: BuildHasher>(
    path: &Path,
    ask: &Ask,
    lines: &HashSet<String, S>,
) -> Option<Builder> {
    let file = std::fs::File::open(path).ok()?;
    let mut uses: BTreeMap<String, (String, Value)> = BTreeMap::new();
    let mut b: Option<Builder> = None;
    let mut ts0: Option<String> = None;
    for line in BufReader::new(file).split(b'\n').map_while(Result::ok) {
        let Ok(d) = serde_json::from_slice::<Value>(&line) else {
            continue;
        };
        if ts0.is_none() {
            ts0 = d
                .get("timestamp")
                .and_then(Value::as_str)
                .map(str::to_owned);
        }
        let Some(content) = d.get("message").and_then(|m| m.get("content")) else {
            continue;
        };
        if b.is_none() {
            if d.get("type").and_then(Value::as_str) != Some("user")
                || karo_base::harness::relayed(&text_of(content))
            {
                continue;
            }
            b = Some(first_prompt(&text_of(content), ts0.as_deref()?, ask)?);
        }
        let (Value::Array(blocks), Some(b)) = (content, b.as_mut()) else {
            continue;
        };
        for block in blocks {
            match block.get("type").and_then(Value::as_str) {
                Some("tool_use") => {
                    let id = block.get("id").and_then(Value::as_str).unwrap_or_default();
                    let name = block
                        .get("name")
                        .and_then(Value::as_str)
                        .unwrap_or_default();
                    let input = block.get("input").cloned().unwrap_or(Value::Null);
                    uses.insert(id.to_owned(), (name.to_owned(), input));
                }
                Some("tool_result") => {
                    let text = text_of(block.get("content").unwrap_or(&Value::Null));
                    b.total += text.len();
                    let id = block
                        .get("tool_use_id")
                        .and_then(Value::as_str)
                        .unwrap_or_default();
                    let Some((name, input)) = uses.get(id) else {
                        continue;
                    };
                    if let Some(shape) = ask.shape(name, input) {
                        let what = ["file_path", "path", "command"]
                            .iter()
                            .find_map(|k| input.get(*k).and_then(Value::as_str))
                            .unwrap_or_default();
                        b.calls.push(Call {
                            shape,
                            whole: text.len(),
                            matched: matched(&text, lines, ask),
                            what: what.chars().take(160).collect(),
                        });
                    }
                }
                _ => {}
            }
        }
    }
    b
}

// The builder a first prompt opens, where it is a brief's, in the window and not left out. The brief of a builder that a workflow
// started (a close-out's fix round) is read from behind the harness's frame (`karo_base::harness`).
fn first_prompt(prompt: &str, ts: &str, ask: &Ask) -> Option<Builder> {
    let task = karo_base::harness::task_text(prompt);
    let m = BRIEF.captures(&task).ok().flatten()?;
    let task = format!("{} {}", &m[1], &m[2]);
    let in_day = ask.days.iter().any(|d| ts.starts_with(d.as_str()));
    let early = ask.before.as_deref().is_none_or(|b| ts < b);
    (in_day && early && !ask.skip.contains(&task)).then(|| Builder {
        task,
        ts: ts.to_owned(),
        total: 0,
        calls: Vec::new(),
    })
}

fn median(sorted: &[usize]) -> usize {
    match sorted.len() {
        0 => 0,
        n if n % 2 == 1 => sorted[n / 2],
        n => sorted[n / 2 - 1].midpoint(sorted[n / 2]),
    }
}

// The quantile `tenths`/10 of a sorted list: the entry at `n * tenths / 10` rounded down, the last one at most.
fn quantile(sorted: &[usize], tenths: usize) -> usize {
    sorted
        .get((sorted.len() * tenths / 10).min(sorted.len().saturating_sub(1)))
        .copied()
        .unwrap_or(0)
}

fn pct(part: usize, whole: usize) -> String {
    #[expect(clippy::cast_precision_loss, reason = "byte counts far below 2^52")]
    let p = 100.0 * part as f64 / whole.max(1) as f64;
    format!("{p:.1}%")
}

// The report: the window's row, its shapes, its largest builders and calls.
#[must_use]
pub fn report(builders: &[Builder], ask: &Ask, known: usize, top: usize) -> String {
    let n = builders.len();
    let mut whole: Vec<usize> = builders.iter().map(Builder::whole).collect();
    let mut lm: Vec<usize> = builders.iter().map(Builder::matched).collect();
    whole.sort_unstable();
    lm.sort_unstable();
    let (ws, ms) = (whole.iter().sum::<usize>(), lm.iter().sum::<usize>());
    let total: usize = builders.iter().map(|b| b.total).sum();
    let names: Vec<&str> = ask.names.iter().map(Regex::as_str).collect();
    let mut out = format!(
        "measure reads: builders starting on {}{} (UTC){}; named {}{}; {} distinct lines known\n\n",
        ask.days.join(", "),
        ask.before
            .as_deref()
            .map(|b| format!(" before {b}"))
            .unwrap_or_default(),
        if ask.skip.is_empty() {
            String::new()
        } else {
            format!(", left out {}", ask.skip.join(", "))
        },
        names.join(" | "),
        ask.also
            .as_ref()
            .map(|a| format!("; also {}", a.as_str()))
            .unwrap_or_default(),
        thousands(known),
    );
    out += "| builders | reading any | whole-output mean | whole-output median | line-matched mean | line-matched median | line-matched p90 | line-matched sum | share of tool results (line-matched) |\n|---|---|---|---|---|---|---|---|---|\n";
    let _ = writeln!(
        out,
        "| {n} | {} | {} | {} | {} | {} | {} | {} | {} |",
        lm.iter().filter(|x| **x > 0).count(),
        thousands(ws / n.max(1)),
        thousands(median(&whole)),
        thousands(ms / n.max(1)),
        thousands(median(&lm)),
        thousands(quantile(&lm, 9)),
        thousands(ms),
        pct(ms, total),
    );
    let _ = writeln!(
        out,
        "\nline-matched is a lower bound (a line from a tree on an older base, or moved in, is not known)\nestimate only (about 4 bytes a token): {} line-matched tokens, {} a builder mean",
        thousands(ms / 4),
        thousands(ms / 4 / n.max(1)),
    );
    let mut shapes: BTreeMap<&str, [usize; 3]> = BTreeMap::new();
    for c in builders.iter().flat_map(|b| &b.calls) {
        let s = shapes.entry(&c.shape).or_default();
        s[0] += 1;
        s[1] += c.whole;
        s[2] += c.matched;
    }
    let mut shapes: Vec<_> = shapes.into_iter().collect();
    shapes.sort_by(|a, b| b.1[2].cmp(&a.1[2]).then(a.0.cmp(b.0)));
    out += "\n| shape | calls | whole-output bytes | line-matched bytes | share of line-matched |\n|---|---|---|---|---|\n";
    for (s, [calls, w, m]) in shapes {
        let _ = writeln!(
            out,
            "| {s} | {calls} | {} | {} | {} |",
            thousands(w),
            thousands(m),
            pct(m, ms)
        );
    }
    let mut by: Vec<&Builder> = builders.iter().collect();
    by.sort_by(|a, b| b.matched().cmp(&a.matched()).then(a.ts.cmp(&b.ts)));
    let _ = writeln!(out, "\nthe {top} largest builders, line-matched:\n\n| task | start | whole-output | line-matched | tool-result bytes | calls |\n|---|---|---|---|---|---|");
    for b in by.iter().take(top) {
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} | {} | {} |",
            b.task,
            b.ts.get(5..16).unwrap_or(&b.ts),
            thousands(b.whole()),
            thousands(b.matched()),
            thousands(b.total),
            b.calls.len(),
        );
    }
    let mut calls: Vec<&Call> = builders.iter().flat_map(|b| &b.calls).collect();
    calls.sort_by(|a, b| b.matched.cmp(&a.matched).then(b.whole.cmp(&a.whole)));
    let _ = writeln!(out, "\nthe {top} largest calls, line-matched:");
    for c in calls.iter().take(top) {
        let _ = writeln!(
            out,
            "- {} (whole {}) {}: {}",
            thousands(c.matched),
            thousands(c.whole),
            c.shape,
            c.what
        );
    }
    out
}

const USAGE: &str = "usage: karo-gate measure reads --name REGEX [--name REGEX ...] --day YYYY-MM-DD[,YYYY-MM-DD...] [--also REGEX] [--before ISO] [--skip \"<feature> T<n>\" ...] [--root DIR] [--projects DIR] [--top N]\n   or: karo-gate measure reads --rank --since ISO --until ISO [--over BYTES] [--top N] [--root DIR] [--projects DIR]\n";

fn usage(why: &str) -> Reply {
    reply(
        String::new(),
        format!("{USAGE}karo-gate measure reads: error: {why}\n"),
        2,
    )
}

// `karo-gate measure reads ...`; `home` holds `.claude/projects` unless `--projects` names another.
#[must_use]
pub fn cli(args: &[String], home: &Path) -> Reply {
    let specs = [
        Spec::value("--name"),
        Spec::value("--also"),
        Spec::value("--day"),
        Spec::value("--before"),
        Spec::value("--skip"),
        Spec::value("--root"),
        Spec::value("--projects"),
        Spec::value("--top"),
        Spec::flag("--rank"),
        Spec::value("--since"),
        Spec::value("--until"),
        Spec::value("--over"),
    ];
    let p = match parse(args, &specs) {
        Ok(p) => p,
        Err(why) => return usage(&why),
    };
    if let Err(said) = given_root(p.text("--root", ".")) {
        return said;
    }
    let projects = p
        .has("--projects")
        .then(|| PathBuf::from(p.text("--projects", "")));
    let projects = projects.unwrap_or_else(|| home.join(".claude/projects"));
    if p.on("--rank") {
        return rank::cli(&p, &projects, usage);
    }
    let build =
        |s: &str| karo_text::regex::build(s).map_err(|e| format!("not a pattern: {s}: {e}"));
    let names: Result<Vec<Regex>, String> = p.all("--name").into_iter().map(build).collect();
    let also = p
        .has("--also")
        .then(|| build(p.text("--also", "")))
        .transpose();
    let (names, also) = match (names, also) {
        (Ok(n), Ok(a)) => (n, a),
        (Err(why), _) | (_, Err(why)) => return usage(&why),
    };
    let mut days: Vec<String> = p
        .text("--day", "")
        .split(',')
        .filter(|d| !d.is_empty())
        .map(str::to_owned)
        .collect();
    days.sort();
    if names.is_empty() || days.is_empty() {
        return usage("--name and --day are required");
    }
    let Ok(top) = p.text("--top", "10").parse::<usize>() else {
        return usage("--top takes a number");
    };
    let ask = Ask {
        names,
        also,
        before: p.has("--before").then(|| p.text("--before", "").to_owned()),
        skip: p.all("--skip").into_iter().map(str::to_owned).collect(),
        days,
    };
    let lines = known_lines(Path::new(p.text("--root", ".")), &ask, &ask.days[0]);
    let mut builders: Vec<Builder> = transcripts(&projects)
        .iter()
        .filter_map(|t| builder(t, &ask, &lines))
        .collect();
    builders.sort_by(|a, b| a.ts.cmp(&b.ts));
    reply(report(&builders, &ask, lines.len(), top), String::new(), 0)
}

pub mod rank;

#[cfg(test)]
mod tests;
