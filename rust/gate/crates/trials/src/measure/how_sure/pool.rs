// The tasks handed in that `make how-sure` and `make tasks-landed` count: when each was, how long it took, and its kind. A builder's is a
// `done` line of the pool's log, compiled or documentation by the files of its commit. A research session takes no pool tree, so its is
// the end of its session in the lane's log. The pool's log is some 50 MB, so both are read a line at a time and only the lines wanted are
// parsed.

use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader};
use std::path::Path;

use l7r_gate_core::record::repo::git_out;
use l7r_os::iso::epoch;
use l7r_text::builder_pool::is_light;
use l7r_text::names::POOL_LOG;
use serde_json::Value;

// The lane's log under the git common directory.
const LANE_LOG: &str = "l7r-lane/lane.jsonl";

// What a task's work was.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Compiled,
    Documentation,
    Research,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HandIn {
    pub at: f64,
    pub commit: String,
    // From the tree's take to the hand-in, or a research session's start to its end; none where the log holds no start.
    pub minutes: Option<f64>,
    pub kind: Kind,
    // Its tree was a light one.
    pub light: bool,
}

// The event of a log line, read without parsing the rest.
fn event(line: &str) -> &str {
    line.split_once("\"event\":\"")
        .and_then(|(_, rest)| rest.split_once('"'))
        .map_or("", |(e, _)| e)
}

// Every hand-in of the pool log's lines, whether it is compiled left to [`mark`].
pub fn hand_ins(lines: impl Iterator<Item = String>) -> Vec<HandIn> {
    let mut taken: HashMap<String, f64> = HashMap::new();
    let mut out = Vec::new();
    for line in lines {
        let kind = event(&line);
        if !matches!(kind, "take" | "done" | "release") {
            continue;
        }
        let Ok(v) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        let text = |k: &str| v[k].as_str().unwrap_or("").to_owned();
        let (at, tree) = (epoch(&text("utc")), text("tree"));
        if kind == "take" {
            taken.insert(tree, at);
        } else if let Some(minutes) = Some(taken.remove(&tree).map(|t| (at - t) / 60.0))
            .filter(|_| kind == "done" && at > 0.0)
        {
            out.push(HandIn {
                at,
                commit: text("commit"),
                minutes,
                kind: Kind::Documentation,
                light: is_light(Path::new(&tree)),
            });
        }
    }
    out
}

// The research tasks of the lane log's lines: each session the runner started on a named task, at its end. One started on a pages tree
// (`<tree> at <commit>`) finishes work an earlier session is counted for.
pub fn researched(lines: impl Iterator<Item = String>) -> Vec<HandIn> {
    lines
        .filter(|l| l.contains("\"research-ended\""))
        .filter_map(|l| serde_json::from_str::<Value>(&l).ok())
        .filter_map(|v| {
            let text = |k: &str| v[k].as_str().unwrap_or("");
            let (at, from) = (epoch(text("utc")), epoch(text("started")));
            (at > 0.0 && !text("work").contains(" at ")).then(|| HandIn {
                at,
                commit: String::new(),
                minutes: (from > 0.0).then(|| (at - from) / 60.0),
                kind: Kind::Research,
                light: false,
            })
        })
        .collect()
}

fn lines(file: std::fs::File) -> impl Iterator<Item = String> {
    BufReader::new(file)
        .split(b'\n')
        .map_while(Result::ok)
        .map(|l| String::from_utf8_lossy(&l).into_owned())
}

// The tasks handed in under the git directory `common`, by the pool's log and the lane's; a clone with no lane log has no research.
//
// # Errors
//
// The pool's log does not open.
pub fn read(common: &Path) -> Result<Vec<HandIn>, String> {
    let path = common.join(POOL_LOG);
    let file = std::fs::File::open(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut out = hand_ins(lines(file));
    if let Ok(lane) = std::fs::File::open(common.join(LANE_LOG)) {
        out.extend(researched(lines(lane)));
    }
    Ok(out)
}

// The commits that change a `.rs` or a Cargo file, of `git show`'s answer: a `commit <sha>` line, then the paths.
fn compiled(shown: &str) -> HashSet<String> {
    let mut out = HashSet::new();
    let mut commit = "";
    for line in shown.lines() {
        if let Some(sha) = line.strip_prefix("commit ") {
            commit = sha;
        } else if Path::new(line).extension().is_some_and(|e| e == "rs")
            || line.ends_with("Cargo.toml")
            || line.ends_with("Cargo.lock")
        {
            out.insert(commit.to_owned());
        }
    }
    out
}

// Says of each hand-in of a Rust builder's tree whether it changed compiled code, by one call of git for them all. A commit git no longer holds counts as
// documentation.
pub fn mark(root: &Path, hand_ins: &mut [HandIn]) {
    let mut args = vec![
        "show",
        "--ignore-missing",
        "--no-renames",
        "--name-only",
        "--format=commit %H",
    ];
    let plain = args.len();
    args.extend(
        hand_ins
            .iter()
            .map(|h| h.commit.as_str())
            .filter(|c| !c.is_empty()),
    );
    // with no commit named, git would show the tree's own
    let shown = if args.len() > plain {
        git_out(root, &args)
    } else {
        String::new()
    };
    let found = compiled(&shown);
    for h in hand_ins {
        if !h.light && found.contains(&h.commit) {
            h.kind = Kind::Compiled;
        }
    }
}
