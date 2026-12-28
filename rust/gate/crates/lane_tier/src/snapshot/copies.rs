// The agent files that repeat a page of guidelines (`make agent-sync`) are written again on `staging`'s tip before the tier takes it. A
// builder edits a page and need not know that an agent file repeats it; the test that compares the two is read first here, and a red
// stopped every other change of the snapshot (four batches, 50.3 minutes, to 2026-12-25).
//
// What the sync changes is one commit of the runner's own on `staging`, taken with the snapshot and named on its line's `synced`. It is no
// change to place a red on or to eject (`red.rs`, `ejectable`): where the page's change is ejected, the next look writes the copy back.
//
// The runner is `develop`'s build, whose rule of writing may be older than `staging`'s. So it writes only where it finds `develop`'s own
// copies in step and `staging` leaves the rule's file as `develop` has it. Where it does not, or the sync or its commit is refused, or a copy
// would pass the bar of a `.md`'s size, the snapshot is taken as it stands, and the test says what is stale: the page's change is then the
// one at fault, and its builder makes the room.

use std::path::Path;

use l7r_gate_land_base::branches::{advance, short, Swap, STAGING};
use l7r_gate_land_carry::take_main::TAKE_TRIES;
use l7r_gate_review_ledger::reviews::agent_sync::{render, write, RULE, SYNC};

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

// The commit on `s` that holds the stale agent files written again; none where nothing is stale, or it is not this build's to
// write or could not be written (the module's doc).
fn written(tree: &Path, d: &str, s: &str) -> Option<String> {
    let mut asked = vec!["diff", "--name-only", "--no-renames", d, s, "--", RULE];
    for (agent, sources) in SYNC {
        asked.push(agent);
        asked.extend(*sources);
    }
    let moved = git(tree, &asked)?;
    let moved: Vec<&str> = moved.lines().collect();
    if moved.is_empty() || moved.contains(&RULE) || !in_step(tree, d) {
        return None;
    }
    git(tree, &["checkout", "-q", "--detach", s])?;
    let to = committed(tree, d, &moved);
    if to.is_none() {
        // an agent file written before a refusal, or whose commit was refused, does not stay in the tree
        let _ = git(tree, &["reset", "-q", "--hard", s]);
    }
    to
}

// The sync's commit on the tree's HEAD, `moved` the paths of it that changed since `d`; none where all is in step, a step is refused or a
// copy is past the bar.
fn committed(tree: &Path, d: &str, moved: &[&str]) -> Option<String> {
    let files = write(tree, SYNC).ok().filter(|f| !f.is_empty())?;
    let message = format!(
        "{OPENS}{}{END}\n\nChanged since develop {}: {}. The same as `make agent-sync`.\n",
        files.join(", "),
        short(d),
        moved.join(", ")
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
    l7r_gate_checks::checks::cli(&words, tree).code == 0
}

// Whether this build writes `develop` `d`'s own copies as they stand there.
fn in_step(tree: &Path, d: &str) -> bool {
    let at = |path: &str| git(tree, &["show", &format!("{d}:{path}")]);
    SYNC.iter().all(|(agent, sources)| {
        let texts: Option<Vec<(&str, String)>> =
            sources.iter().map(|s| Some((*s, at(s)?))).collect();
        at(agent)
            .zip(texts)
            .is_some_and(|(own, texts)| render(&own, &texts) == own)
    })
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
