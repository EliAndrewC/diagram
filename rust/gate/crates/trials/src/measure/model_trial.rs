// Re-runs a review check on another model against a RECORDED run whose findings are known, so that the two replies can be compared.
//
// `prepare` builds a clone at the commit the recorded run read with the change then uncommitted applied to it, copies the CURRENT agent
// files in with the tested model (and `--effort`) written into the tested agent's copy, rewrites the paths of the prompt and of the
// frozen bundles to the case's own, and hands the case a built gate. A prompt naming a path outside the repository that no longer
// exists is reported MISSING, and one written to since is reported too: neither case is a fair re-run. A run is `claude -p` in that
// clone with every hook off.

mod case;
mod fair;
mod runs;

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::BufRead as _;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::{json, Value};

use super::{at, reply};
use crate::cohort::{int, text, truthy};

const SIGNALS: [&str; 16] = [
    "FAITHFUL",
    "CHANGES REQUIRED",
    "CLEAR",
    "BLOCKED",
    "NOT-REVIEWABLE",
    "IN-STEP",
    "DRIFTED",
    "NEEDS-RESEARCH",
    "MISLABELED",
    "CANNOT-TELL",
    "UNCLAIMED",
    "PASS",
    "FAIL",
    "OK",
    "ISSUE",
    "FINDING",
];
// The alias, which names the newest Sonnet; `usage` prints the version each run had.
// no setting: the model a trial tries where its words name none; `--model` names another for one run
const SONNET: &str = "sonnet";

fn compiled(pattern: &str) -> Regex {
    l7r_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

static WORDS: LazyLock<Vec<(&str, Regex)>> = LazyLock::new(|| {
    SIGNALS
        .iter()
        .map(|s| (*s, compiled(&format!(r"\b{}\b", fancy_regex::escape(s)))))
        .collect()
});
// A path outside every checkout: a bundle under `/tmp/`, or a git directory - the main checkout's, which every worktree shares, or that
// of a session clone (`/diagram/.clones/<name>`), which older recorded runs name.
static OUTSIDE: LazyLock<Regex> = LazyLock::new(|| {
    compiled(&format!(
        r#"(?:/tmp/|/diagram/(?:{}/[\w-]+/)?\.git/)[^\s`'")]+"#,
        fancy_regex::escape(l7r_text::layout::CLONES)
    ))
});
static REFLOG: LazyLock<Regex> = LazyLock::new(|| compiled(r"@\{(\d+)\}"));

// Where a trial looks and what it starts.
pub struct Trial {
    // This clone.
    pub clone: PathBuf,
    // `~/.claude/projects`.
    pub projects: PathBuf,
    // The program a run is.
    pub claude: String,
    // The shared builds, whose good gate a case is handed.
    pub tools: PathBuf,
}

// The recorded run: its agent, prompt, final reply, start and records.
pub struct Run {
    pub agent: String,
    pub prompt: String,
    pub reply: String,
    pub started: String,
    pub records: Vec<Value>,
}

#[must_use]
pub fn text_of(content: &Value) -> String {
    match content {
        Value::String(s) => s.clone(),
        Value::Array(blocks) => blocks
            .iter()
            .filter(|b| b["type"] == "text")
            .map(|b| b["text"].as_str().unwrap_or(""))
            .collect(),
        _ => String::new(),
    }
}

#[must_use]
pub fn records_of(transcript: &Path) -> Vec<Value> {
    String::from_utf8_lossy(&std::fs::read(transcript).unwrap_or_default())
        .lines()
        .filter(|l| l.trim_start().starts_with('{'))
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

pub fn read(transcript: &Path) -> Run {
    let records = records_of(transcript);
    let of_kind = |kind: &str, r: &Value| r["type"] == kind;
    let prompt = records
        .iter()
        .find(|r| of_kind("user", r))
        .map_or_else(String::new, |r| text_of(&r["message"]["content"]));
    let reply = records
        .iter()
        .rev()
        .filter(|r| of_kind("assistant", r))
        .map(|r| text_of(&r["message"]["content"]))
        .find(|t| !t.is_empty());
    let meta: Value = std::fs::read_to_string(transcript.with_extension("meta.json"))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_else(|| json!({}));
    let started = records
        .iter()
        .find_map(|r| r["timestamp"].as_str().filter(|s| !s.is_empty()))
        .unwrap_or("")
        .to_owned();
    // a headless session has no meta file: its own record names its agent
    let agent = meta["agentType"].as_str().or_else(|| {
        records
            .iter()
            .find(|r| of_kind("agent-setting", r))
            .and_then(|r| r["agentSetting"].as_str())
    });
    Run {
        agent: agent.unwrap_or("").to_owned(),
        prompt,
        reply: reply.unwrap_or_default(),
        started,
        records,
    }
}

pub fn signature(reply: &str) -> String {
    let counted = WORDS
        .iter()
        .map(|(s, re)| (*s, re.find_iter(reply).map_while(Result::ok).count()));
    counted
        .filter(|(_, n)| *n > 0)
        .map(|(s, n)| format!("{s}={n}"))
        .collect::<Vec<_>>()
        .join(" ")
}

// Paths a prompt names that no checkout holds, each once: a bundle under `/tmp/`, and a git directory, whose `review-snapshot/` holds the
// renders a glyph or building review judges.
pub fn outside_paths(prompt: &str) -> Vec<String> {
    let mut found: Vec<String> = OUTSIDE
        .find_iter(prompt)
        .map_while(Result::ok)
        .map(|m| {
            m.as_str()
                .trim_end_matches(['.', ',', ')', ':', ';', '`', '\'', '"'])
                .to_owned()
        })
        .collect();
    found.sort();
    found.dedup();
    found
}

// The newest file's time under `root`, or `root`'s own when it holds none.
#[must_use]
pub fn newest(root: &Path) -> f64 {
    let stamp = |p: &Path| {
        let modified = std::fs::metadata(p).and_then(|m| m.modified()).ok();
        modified
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0.0, |d| d.as_secs_f64())
    };
    let (mut best, mut todo): (Option<f64>, _) = (None, vec![root.to_path_buf()]);
    while let Some(at) = todo.pop() {
        for path in std::fs::read_dir(&at)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
        {
            if path.is_dir() {
                todo.push(path);
            } else {
                best = Some(best.map_or(stamp(&path), |b| b.max(stamp(&path))));
            }
        }
    }
    best.unwrap_or_else(|| stamp(root))
}

// The folder a path's freshness is judged by: the path if a directory, else its parent.
#[must_use]
pub fn bundle_root(src: &Path) -> &Path {
    if src.is_dir() {
        src
    } else {
        src.parent().unwrap_or(src)
    }
}

// Every path outside the repository the prompt names exists and was not written after the run started.
#[must_use]
pub fn replayable(run: &Run) -> bool {
    let started = at(&run.started);
    outside_paths(&run.prompt).iter().all(|p| {
        let src = Path::new(p);
        src.exists() && newest(bundle_root(src)) <= started
    })
}

#[must_use]
pub fn children(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();
    out.sort();
    out
}

#[must_use]
pub fn named(path: &Path, starts: &str, ends: &str) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.starts_with(starts) && n.ends_with(ends))
}

// Whether a session's own transcript is a headless run of `agent`: an `agent-setting` record among its first lines.
fn headless_run_of(transcript: &Path, agent: &str) -> bool {
    let Ok(file) = std::fs::File::open(transcript) else {
        return false;
    };
    std::io::BufReader::new(file)
        .lines()
        .take(5)
        .map_while(Result::ok)
        .filter_map(|l| serde_json::from_str::<Value>(&l).ok())
        .any(|r| r["type"] == "agent-setting" && r["agentSetting"] == agent)
}

impl Trial {
    // The transcripts of `agent`'s runs: a subagent's, and a headless session's own. A trial's own runs are left out, told by the folder
    // their clones stand in.
    fn transcripts_of(&self, agent: &str) -> Vec<PathBuf> {
        let mut found = Vec::new();
        let projects = children(&self.projects).into_iter().filter(|p| {
            named(p, "-diagram", "") && !p.to_string_lossy().contains("-l7r-tmp-kept-")
        });
        for entry in projects.flat_map(|p| children(&p)) {
            if named(&entry, "", ".jsonl") && headless_run_of(&entry, agent) {
                found.push(entry);
                continue;
            }
            for meta in children(&entry.join("subagents"))
                .into_iter()
                .filter(|p| named(p, "agent-", ".meta.json"))
            {
                let parsed: Value = std::fs::read_to_string(&meta)
                    .ok()
                    .and_then(|t| serde_json::from_str(&t).ok())
                    .unwrap_or_else(|| json!({}));
                let t = meta.with_file_name(
                    meta.file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .replace(".meta.json", ".jsonl"),
                );
                if parsed["agentType"] == agent && t.is_file() {
                    found.push(t);
                }
            }
        }
        found
    }

    // The recorded runs of a check, newest first, with their verdict words.
    fn catalog(&self, agent: &str, since: &str, only_replayable: bool) -> String {
        let mut rows = Vec::new();
        for t in self.transcripts_of(agent) {
            let run = read(&t);
            let day: String = run.started.chars().take(10).collect();
            if !run.reply.is_empty()
                && day.as_str() >= since
                && (!only_replayable || replayable(&run))
            {
                rows.push((t, run));
            }
        }
        rows.sort_by(|a, b| b.1.started.cmp(&a.1.started));
        let mut out = String::new();
        for (t, run) in rows {
            let flat: String = run
                .prompt
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .chars()
                .take(200)
                .collect();
            let _ = writeln!(
                out,
                "{}  {}\n    prompt={} reply={}  {}\n    {flat}",
                run.started.chars().take(16).collect::<String>(),
                t.display(),
                run.prompt.chars().count(),
                run.reply.chars().count(),
                signature(&run.reply)
            );
        }
        out
    }
}

// One run's totals: usage folded per message id as the per-field maximum, since a transcript writes one message as several records, then
// summed; `started` is the run's first timestamp, of any record. `measure agent-census` and other tools that report a run's totals call
// this too, so that they count alike.
pub fn fold_usage(records: &[Value]) -> Value {
    let mut per: BTreeMap<String, [i64; 4]> = BTreeMap::new();
    let mut models: Vec<(String, i64)> = Vec::new();
    for record in records.iter().filter(|r| r["type"] == "assistant") {
        let message = &record["message"];
        let usage = &message["usage"];
        if !usage.is_object() || !truthy(&message["id"]) {
            continue;
        }
        let row = [
            int(&usage["input_tokens"]) + int(&usage["cache_creation_input_tokens"]),
            int(&usage["cache_read_input_tokens"]),
            int(&usage["output_tokens"]),
            int(&usage["output_tokens_details"]["thinking_tokens"]),
        ];
        let id = text(message, "id");
        if !per.contains_key(&id) {
            let model = message["model"]
                .as_str()
                .filter(|m| !m.is_empty())
                .unwrap_or("unknown")
                .to_owned();
            match models.iter_mut().find(|(m, _)| *m == model) {
                Some(found) => found.1 += 1,
                None => models.push((model, 1)),
            }
        }
        let kept = per.entry(id).or_insert([0; 4]);
        for (old, new) in kept.iter_mut().zip(row) {
            *old = (*old).max(new);
        }
    }
    let sum = |i: usize| per.values().map(|r| r[i]).sum::<i64>();
    let top = models.iter().fold(None::<&(String, i64)>, |best, m| {
        if best.is_none_or(|b| m.1 > b.1) {
            Some(m)
        } else {
            best
        }
    });
    let started = records
        .iter()
        .find(|r| truthy(&r["timestamp"]))
        .map_or_else(String::new, |r| text(r, "timestamp"));
    json!({"fresh": sum(0), "cached": sum(1), "output": sum(2), "thinking": sum(3), "turns": per.len(), "model": top.map_or("none", |m| m.0.as_str()), "started": started})
}

// A verb's words: the plain ones, the flags that take a value and the bare flags.
pub struct Words<'a> {
    pub plain: Vec<&'a str>,
    pub valued: BTreeMap<&'a str, &'a str>,
    pub bare: Vec<&'a str>,
}

impl Words<'_> {
    fn get(&self, name: &str) -> Option<&str> {
        self.valued.get(name).copied()
    }

    fn number(&self, name: &str, default: usize) -> usize {
        self.get(name)
            .and_then(|n| n.parse().ok())
            .unwrap_or(default)
    }

    fn has(&self, name: &str) -> bool {
        self.bare.contains(&name)
    }
}

pub fn words(args: &[String]) -> Words<'_> {
    const VALUED: [&str; 8] = [
        "--since",
        "--model",
        "--omit-claude-md",
        "--at",
        "--runs",
        "--parallel",
        "--effort",
        "--change",
    ];
    let mut out = Words {
        plain: Vec::new(),
        valued: BTreeMap::new(),
        bare: Vec::new(),
    };
    let mut rest = args.iter().map(String::as_str);
    while let Some(word) = rest.next() {
        if VALUED.contains(&word) {
            out.valued.insert(word, rest.next().unwrap_or(""));
        } else if word.starts_with("--") {
            out.bare.push(word);
        } else {
            out.plain.push(word);
        }
    }
    out
}

const USAGE: &str =
    "usage: l7r-gate measure model-trial catalog <agent> [--since D] [--replayable] | prepare <transcript> <out> [--model M] [--effort E] [--change C|none] [--head] [--omit-claude-md yes|no] [--as-subagent] [--at C] | run <out> [--runs N] | usage <out> | run-all <root> [--runs N] [--parallel N] | snapshot <out> | collect <out>\n";

impl Trial {
    fn dispatch(&self, verb: &str, w: &Words) -> Result<(String, i32), String> {
        let first = Path::new(w.plain[0]);
        match verb {
            "catalog" => Ok((
                self.catalog(
                    w.plain[0],
                    w.get("--since").unwrap_or(""),
                    w.has("--replayable"),
                ),
                0,
            )),
            "prepare" if w.plain.len() == 2 => {
                self.prepare(first, Path::new(w.plain[1]), &case::Asked::from_words(w))
            }
            "run" => self.run_case(first, w.number("--runs", 3)).map(|o| (o, 0)),
            "usage" => runs::usage(first).map(|o| (o, 0)),
            "run-all" => self
                .run_all(first, w.number("--runs", 3), w.number("--parallel", 6))
                .map(|o| (o, 0)),
            "snapshot" => self.snapshot(first),
            "collect" => Ok(self.collect(first)),
            _ => Err(USAGE.trim_end().to_owned()),
        }
    }
}

// `l7r-gate measure model-trial ...`.
#[must_use]
pub fn cli(args: &[String], trial: &Trial) -> crate::Reply {
    let Some(verb) = args.first() else {
        return reply(String::new(), USAGE.to_owned(), 2);
    };
    let w = words(&args[1..]);
    if w.plain.is_empty() {
        return reply(String::new(), USAGE.to_owned(), 2);
    }
    match trial.dispatch(verb, &w) {
        Ok((out, code)) => reply(out, String::new(), code),
        Err(why) => reply(String::new(), why + "\n", 2),
    }
}

// The trial the live command runs: the user's own transcripts and the `claude` on the path.
#[must_use]
pub fn live(home: &Path, clone: &Path) -> Trial {
    Trial {
        clone: clone.to_owned(),
        projects: home.join(".claude/projects"),
        claude: "claude".to_owned(),
        tools: std::env::var_os("L7R_TOOLS_DIR")
            .map_or_else(|| home.join(".cache/l7r-tools"), PathBuf::from),
    }
}

#[cfg(test)]
mod tests;
