// The files a brief names beside the handoffs, in the common git directory every pool tree shares: a build half's handoff, a
// conversion's source notes and what an earlier builder of the same hold left.

use std::path::{Path, PathBuf};

use karo_text::builder_pool::{self, Tree};

use crate::run_held;

// The build half's handoff for feature `key`'s `bundle`: `<key>-<tasks>-build.md`, the feature in it so that two features'
// same-numbered tasks never write over each other's. A handoff left under the older name without the feature, `<tasks>-build.md`,
// still reaches its closing half: it is read where the new one is not written, and only if it names this feature's task (`483
// T02`), so that another feature's same-numbered handoff never does.
pub(super) fn handoff_of(common: &Path, key: &str, bundle: &[String]) -> PathBuf {
    let dir = common.join("karo-handoffs");
    let tasks = bundle.join("-");
    let keyed = dir.join(format!("{key}-{tasks}-build.md"));
    let legacy = dir.join(format!("{tasks}-build.md"));
    let ours = bundle.first().is_some_and(|t| {
        std::fs::read_to_string(&legacy).is_ok_and(|text| text.contains(&format!("{key} {t}")))
    });
    if !keyed.is_file() && ours {
        legacy
    } else {
        keyed
    }
}

// PROCESS: BUILDER_BRIEF_FROM_TOOLING.source_notes_named
// A conversion's source notes for feature `key`'s `bundle`, where written: `<key>-<tasks>-sources.md` beside the handoffs
// (`docs/process/process-format.md`, "The conversion's source notes") - which source holds each reason and figure, with path and
// line, so a fix round reads them in place of every source, a large part of its time otherwise. Keyed as a build half's handoff is,
// so another feature's or task's notes never reach this brief; no sweep takes them, a fix round coming after the conversion's
// landing.
pub(super) fn sources_of(common: &Path, key: &str, bundle: &[String]) -> Option<PathBuf> {
    let notes = common
        .join("karo-handoffs")
        .join(format!("{key}-{}-sources.md", bundle.join("-")));
    notes.is_file().then_some(notes)
}

// The line naming the notes an earlier builder of feature `key`'s `tasks` left for the next (`<feature>-<task>-notes.md` beside the
// handoffs), whatever hold it wrote them in: a repair's builder, or the task's after a release, has a hold of its own. Those that `said`, the
// lines before this one, names already are left out; none left, no line. A task of another feature is `<feature>:<task>`.
// PROCESS: BUILDER_BRIEF_FROM_TOOLING.notes_named
pub(super) fn notes(common: &Path, key: &str, tasks: &[String], said: &str) -> String {
    let named: Vec<String> = tasks
        .iter()
        .map(|t| t.split_once(':').unwrap_or((key, t)))
        .map(|(f, t)| common.join(format!("karo-handoffs/{f}-{t}-notes.md")))
        .filter(|p| p.is_file())
        .map(|p| p.display().to_string())
        .filter(|p| !said.contains(p))
        .collect();
    if named.is_empty() {
        return String::new();
    }
    format!(
        "NOTES FOR YOU: an earlier builder of this task left them; read them first: {}\n",
        named.join(", ")
    )
}

// The tree feature `key`'s `tasks` hold where an earlier builder was briefed into that hold, by the pool's log; none for a first
// brief.
pub(super) fn earlier(key: &str, tasks: &[String], common: &Path) -> Option<Tree> {
    let ours = |t: &Tree| t.feature == key && tasks.iter().any(|x| t.tasks.contains(x));
    let held = builder_pool::read(common).into_iter().find(ours)?;
    let since = karo_os::iso::parse(&held.since)?;
    let tree = held.tree.display().to_string();
    let briefed = karo_lane::lane_log::kept::pool_lines(common, &["\"brief\""])
        .iter()
        .filter(|l| l["event"] == "brief" && l["tree"] == tree.as_str())
        .filter_map(|l| l["utc"].as_str().and_then(karo_os::iso::parse))
        .any(|at| at >= since);
    briefed.then_some(held)
}

// The line a builder's own brief of its task's repair opens with, in place of [`go_on`]'s. The runner that launched it waits for the
// report its first brief named, so a report at the repair's own path would read there as none.
pub(super) const TAKEN_UP: &str = "TAKEN UP BY YOU: you are the builder already at work in this tree, and its next hand-in is this repair's; your work stands there uncommitted. Mend the repair's red in it, never start over, and write your report to the path your FIRST brief named, not the one below.\n";

// THE LINE THAT SENDS A FRESH BUILDER ON FROM THE ONE BEFORE IT in the hold `held`, for a task and a lane's fix-up alike: the
// handoffs it left ([`left`]), newest first, or with none the tree's own changes. A fresh builder whose brief names no handoff does
// not read it, and one not told to stop there reads the whole diff over (S2546).
// PROCESS: BUILDER_CONTEXT_CAP.handoff_exit
pub(super) fn go_on(common: &Path, held: &Tree) -> String {
    let files = left(common, held);
    let first = if files.is_empty() {
        "it left no handoff, so read `git status` and `git diff` there first".to_owned()
    } else {
        let named: Vec<String> = files.iter().map(|f| f.display().to_string()).collect();
        format!(
            "read its handoff first, before anything else: {}. Do not read again what it tells you, nor the whole diff: `git diff HEAD --stat`, then the files your next step changes",
            named.join(", then ")
        )
    };
    format!("GO ON FROM IT: an earlier builder worked this in this tree and stopped short of its hand-in, its uncommitted work kept here; {first}. Go on from its next steps, keep the tree's changes, never start over.\n")
}

// The handoffs the builders of the hold `held` left since it was taken, newest first ([`run_held::handoffs::written`]).
fn left(common: &Path, held: &Tree) -> Vec<PathBuf> {
    let since = karo_os::iso::parse(&held.since).unwrap_or(f64::MAX);
    let mut found = run_held::handoffs::written(common, held, since);
    found.sort_by(|a, b| b.0.total_cmp(&a.0));
    found.into_iter().map(|(_, p)| p).collect()
}
