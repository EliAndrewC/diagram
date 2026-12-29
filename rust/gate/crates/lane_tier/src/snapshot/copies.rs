// The files that repeat a page, as an agent file does a page of guidelines (`make agent-sync`), are written again on `staging`'s tip before the tier takes it. A
// builder edits a page and need not know that an agent file repeats it; the test that compares the two is read first here, and a red
// stopped every other change of the snapshot (four batches, 50.3 minutes, to 2026-12-25).
//
// What the sync changes is one commit of the runner's own on `staging`, taken with the snapshot and named on its line's `synced`. It is no
// change to place a red on or to eject (`red.rs`, `ejectable`): where the page's change is ejected, the next look writes the copy back.
//
// Which files those are and what they should hold the project says, by the line `agent-copies` of its list `.settings/project/landing.toml`;
// one that lists none has none. It is asked of `develop`'s kept build, whose rule of writing may be older than `staging`'s, so it answers with
// none where it cannot tell. Where it does, or gives no answer, which is said, or the commit is refused, or a copy
// would pass the bar of a `.md`'s size, the snapshot is taken as it stands, and the test says what is stale: the page's change is then the
// one at fault, and its builder makes the room.

use std::path::Path;

use karo_gate_land_base::branches::{advance, short, Swap, STAGING};
use karo_gate_land_carry::take_main::TAKE_TRIES;
use karo_project::listed::LANDING;
use serde_json::{Map, Value};

use crate::git::git;

// How the runner's own commit opens its subject, by which it is known on the chain; its files follow, then [`END`].
const OPENS: &str = "agent-sync by the promotion runner: ";
const END: &str = " written again from the pages they repeat";

// The tip to take: `s`, `staging`'s tip over `develop` `d`, or the runner's commit on it, `staging` moved there. A tip that moved meanwhile
// is asked again, [`TAKE_TRIES`] times at most, and then taken as it stands.
//
// # Errors
//
// `staging` that could not be moved though it stands at the tip.
// PROCESS: AGENT_SHARED_PROMPT_IN_FILE.copy_written_at_promotion
pub(super) fn synced(tree: &Path, d: &str, s: String) -> Result<String, String> {
    synced_by(tree, d, s, &|| {})
}

// [`synced`], `between` run before each swap (a test's other writer).
pub(super) fn synced_by(
    tree: &Path,
    d: &str,
    mut s: String,
    between: &dyn Fn(),
) -> Result<String, String> {
    for _ in 0..TAKE_TRIES {
        let Some(to) = written(tree, d, &s) else {
            break;
        };
        between();
        match advance(tree, STAGING, &to, &s)? {
            Swap::Moved => return Ok(to),
            Swap::Lost(stands) => s = stands,
        }
    }
    Ok(s)
}

// The commit on `s` that holds the stale files written again; none where nothing is stale, or it is not to be written or could not be
// (the module's doc).
fn written(tree: &Path, d: &str, s: &str) -> Option<String> {
    if d == s {
        return None;
    }
    let found = stale(tree, d, s).unwrap_or_else(|why| {
        eprintln!(
            "lane: whether a page's copies are stale could not be read, so none is written: {why}"
        );
        Value::Null
    });
    let files = found["files"].as_object().filter(|f| !f.is_empty())?;
    let changed: Vec<&str> = found["changed"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    git(tree, &["checkout", "-q", "--detach", s])?;
    let to = committed(tree, d, files, &changed);
    if to.is_none() {
        // a file written before a refusal, or whose commit was refused, does not stay in the tree
        let _ = git(tree, &["reset", "-q", "--hard", s]);
    }
    to
}

// The files stale at `s` over `d` as the project says them: `files`, each one's text by its path, and `changed`, what moved them. Null where it
// lists no such program, or its kept build is from before the verb and was left out in promotion's tree.
fn stale(tree: &Path, d: &str, s: &str) -> Result<Value, String> {
    let said = karo_os::listed::told(tree, (LANDING, "agent-copies"), &format!("{d} {s}\n"))?;
    match said.as_deref().unwrap_or_default() {
        "" => Ok(Value::Null),
        said => serde_json::from_str(said)
            .map_err(|e| format!("the project's `agent-copies` gave no answer that reads: {e}")),
    }
}

// The commit on the tree's HEAD of `files`, `changed` the paths that moved them since `d`; none where a step is refused or a copy is past
// the bar.
fn committed(tree: &Path, d: &str, files: &Map<String, Value>, changed: &[&str]) -> Option<String> {
    for (path, text) in files {
        std::fs::write(tree.join(path), text.as_str()?).ok()?;
    }
    let files: Vec<&str> = files.keys().map(String::as_str).collect();
    let message = format!(
        "{OPENS}{}{END}\n\nChanged since develop {}: {}. The same as `make agent-sync`.\n",
        files.join(", "),
        short(d),
        changed.join(", ")
    );
    let commit = ["commit", "-q", "-m", &message, "--"];
    git(tree, &[&commit[..], &files[..]].concat())?;
    within_bar(tree)
        .then(|| git(tree, &["rev-parse", "HEAD"]))?
        .map(|sha| sha.trim().to_owned())
}

// Whether the files of the commit at the tree's HEAD are within the size bar, asked of `checks`' own md-size: nothing after this asks it of
// the runner's commit before validation, where the red would be no hand-in's.
// PROCESS: MARKDOWN_SIZE_CAPPED.bar_refused
fn within_bar(tree: &Path) -> bool {
    let words = ["md-size", "--base", "HEAD^"].map(str::to_owned);
    karo_gate_checks::checks::cli(&words, tree).code == 0
}

// Whether `sha` is a commit of the runner's own ([`synced`]).
pub(super) fn own(tree: &Path, sha: &str) -> bool {
    git(tree, &["log", "-1", "--format=%s", sha]).is_some_and(|s| s.starts_with(OPENS))
}

// The agent files the runner wrote again on the chain `d`..`s`, for its `snapshot` line: read from the chain, so a run stopped between the
// commit and its line names them all the same.
pub(super) fn said(tree: &Path, d: &str, s: &str) -> Vec<String> {
    let range = format!("{d}..{s}");
    let log = git(tree, &["log", "--first-parent", "--format=%s", &range]).unwrap_or_default();
    let files = |s: &str| Some(s.strip_prefix(OPENS)?.strip_suffix(END)?.to_owned());
    let mut out: Vec<String> = log
        .lines()
        .filter_map(files)
        .flat_map(|f| f.split(", ").map(str::to_owned).collect::<Vec<_>>())
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}
