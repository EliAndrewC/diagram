// The hand-ins `make how-sure` compares, from the pool's log: when each was, how long its builder held the tree, and whether it changed
// compiled code. The log is some 50 MB, so it is read a line at a time and only the lines of a tree's life are parsed.

use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader};
use std::path::Path;

use l7r_gate_core::record::repo::git_out;
use l7r_os::iso::epoch;
use l7r_text::names::POOL_LOG;
use serde_json::Value;

#[derive(Debug, Clone, PartialEq)]
pub struct HandIn {
    pub at: f64,
    pub commit: String,
    // From the tree's take to the hand-in; none where the log holds no take.
    pub minutes: Option<f64>,
    pub compiled: bool,
}

// The event of a log line, read without parsing the rest.
fn event(line: &str) -> &str {
    line.split_once("\"event\":\"")
        .and_then(|(_, rest)| rest.split_once('"'))
        .map_or("", |(e, _)| e)
}

// Every hand-in of the log's lines, whether it is compiled left to [`mark`].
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
                compiled: false,
            });
        }
    }
    out
}

// The hand-ins of the pool's log under the git directory `common`.
//
// # Errors
//
// The log does not open.
pub fn read(common: &Path) -> Result<Vec<HandIn>, String> {
    let path = common.join(POOL_LOG);
    let file = std::fs::File::open(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(hand_ins(
        BufReader::new(file)
            .split(b'\n')
            .map_while(Result::ok)
            .map(|l| String::from_utf8_lossy(&l).into_owned()),
    ))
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

// Says of each hand-in whether it changed compiled code, by one call of git for them all. A commit git no longer holds counts as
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
        h.compiled = found.contains(&h.commit);
    }
}
