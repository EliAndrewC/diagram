// THE TIES OF THE FACTORY TO THE PROJECT IT WORKS ON THAT CAME ONTO `develop` SINCE THE LOOK BEFORE (F532): a change that no builder hands in does not meet
// the step of `make builder-checks` that refuses one, so the look asks the same code of all that landed, and files one task, first in the queue,
// that names each with its commit. The ties are those of the whole stretch, so one added and taken out again within it is none.
//
// A look keeps the tip it read to in its row, and the next begins there; the first begins at `develop` as it stood when its hours do. The row is
// written after the filing, so a look cut off between the two is read again from the same commit: the filing is known by that commit, and the
// second one takes the first one's place.
// PROCESS: MAP_DECISIONS_MARKED_APART.new_tie_refused

use std::collections::BTreeMap;
use std::path::Path;

use karo_base::diff::{Reader, Row};
use karo_gate_split::added::{change, found, Added};
use karo_gate_split::sides::DIR;
use karo_gate_split::source::Source;
use karo_lane_facts::watch_filing::Filing;
use serde_json::{json, Value};

use super::git;

// What a look without this input is said to lack.
pub const INPUT: &str =
    "the factory's new ties to the project (develop's changes, by .settings/split/)";
// What a commit's line opens with in the log asked for below, which no line of a diff does.
const COMMIT: &str = "commit ";

// The ties added to `develop` since the last of the looks `before`, or since the time `since` where none of them read any: the tip read to, and a line each with its commit; null where the clone has no
// `develop`.
//
// # Errors
// Git or the lists of the two sides could not be read.
pub fn read(common: &Path, before: &[Value], since: &str) -> Result<Value, String> {
    let tip = git(common, &["rev-parse", "-q", "--verify", "develop^{commit}"]);
    let Ok(to) = tip.map(|t| t.trim().to_owned()) else {
        return Ok(Value::Null);
    };
    let last = before.iter().rev().find_map(|r| r["ties"]["to"].as_str());
    let from = match last {
        Some(last) => last.to_owned(),
        None => stood(common, since)?,
    };
    let source = Source::Commit(common.to_owned(), to.clone());
    // a project that tells no sides apart has none to tie
    let sided = || source.text(&format!("{DIR}/sides.json")).is_some();
    let new = match from.as_str() {
        from if !from.is_empty() && from != to && sided() => {
            let changed = change(common, &[from.to_owned(), to.clone()]);
            let changed = changed.ok_or_else(|| format!("git cannot compare {from} and {to}"))?;
            let added = found(common, from, &changed, &source)?;
            with_commits(common, &format!("{from}..{to}"), &added, &source)?
        }
        _ => Vec::new(),
    };
    Ok(json!({"from": from, "to": to, "new": new}))
}

// The commit that `develop` stood at when the time `since` came; "" where it held none yet.
fn stood(common: &Path, since: &str) -> Result<String, String> {
    let before = format!("--before={since}");
    let said = git(
        common,
        &["rev-list", "-1", "--first-parent", &before, "develop"],
    )?;
    Ok(said.trim().to_owned())
}

// The lines of `added`, each with the last commit of `range` that wrote it.
fn with_commits(
    common: &Path,
    range: &str,
    added: &Added,
    source: &Source,
) -> Result<Vec<String>, String> {
    let ties = added.ties.iter().map(|(path, tie)| (path, tie.line));
    // a file on no side is named by its first line's commit
    let asked: Vec<(&String, usize)> = ties.chain(added.unplaced.iter().map(|p| (p, 1))).collect();
    if asked.is_empty() {
        return Ok(Vec::new());
    }
    let mut words = vec![
        "-c",
        "core.quotePath=false",
        "log",
        "--format=commit %H",
        "-p",
    ];
    words.extend(["-U0", "--no-renames", range, "--"]);
    words.extend(asked.iter().map(|(path, _)| path.as_str()));
    let log = git(common, &words)?;
    // the newest first, so the first that added a line is the one that wrote it as it stands
    let mut wrote: BTreeMap<(&str, &str), &str> = BTreeMap::new();
    let (mut diff, mut commit, mut file) = (Reader::default(), "", "");
    for line in log.lines() {
        match diff.read(line) {
            Row::New(path) => file = path.unwrap_or_default(),
            Row::Added(_, text) => drop(wrote.entry((file, text)).or_insert(commit)),
            Row::Other(said) => commit = said.strip_prefix(COMMIT).unwrap_or(commit),
            _ => {}
        }
    }
    let by = |(path, line): &(&String, usize)| {
        let text = source.text(path).unwrap_or_default();
        let line = text.lines().nth(line - 1).unwrap_or_default();
        let commit = wrote.get(&(path.as_str(), line));
        commit.map_or_else(|| "by a merge".to_owned(), |c| format!("by {c}"))
    };
    let lines = added.lines();
    Ok(lines
        .iter()
        .zip(&asked)
        .map(|(l, at)| format!("{l}, {}", by(at)))
        .collect())
}

// Files one task for the new ties of the look `row`, where it has any.
//
// # Errors
// The filing could not be written.
pub fn file(common: &Path, row: &Value) -> Result<(), String> {
    let ties = &row["ties"];
    let new: Vec<&str> = ties["new"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    if new.is_empty() {
        return Ok(());
    }
    let word = |k: &str| ties[k].as_str().unwrap_or_default();
    let filing = Filing {
        key: format!("pace-new-ties-{}", word("from")),
        mark: "new ties of the factory to the project it works on".to_owned(),
        title: format!("{} new tie(s) of the factory's code to the project it works on came onto develop past the check of make builder-checks (F532): take each out, by its line and commit below", new.len()),
        note: format!("new between {} and {}: {}", word("from"), word("to"), new.join("; ")),
        asks: format!("It is done when none of them stands: the name read from the project's settings, the code on the project's side, or a wrong side or word put right in {DIR}/ with its reason."),
        first: true,
        ..Filing::default()
    };
    let kept = filing.keep(common);
    kept.map_err(|e| format!("a filing could not be written: {e}"))
}

// The new ties on the line of the look `row`; none where it read none.
#[must_use]
pub fn line(row: &Value) -> Option<String> {
    let new = row["ties"]["new"].as_array()?;
    Some(format!("new-ties {}", new.len()))
}
