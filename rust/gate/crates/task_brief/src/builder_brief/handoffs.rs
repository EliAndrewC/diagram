// The files a brief names beside the handoffs, in the common git directory every pool tree shares: a build half's handoff (477
// T171), a conversion's source notes (477 T410) and what an earlier builder of the same hold left (501 T68).

use std::path::{Path, PathBuf};

use l7r_base::builder_pool::{self, Tree};

// The build half's handoff for feature `key`'s `bundle`: `<key>-<tasks>-build.md` (477 T171: keyed by task alone, 483 T02's
// build half wrote over another feature's `T02-build.md`). A handoff written under the old name, `<tasks>-build.md`, is still
// read where the new one is not written and it names this feature's task (`483 T02`), so a build half briefed before the change
// reaches its closing half and another feature's same-numbered handoff never does.
pub(super) fn handoff_of(common: &Path, key: &str, bundle: &[String]) -> PathBuf {
    let dir = common.join("l7r-handoffs");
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

// A conversion's source notes for feature `key`'s `bundle`, where written: `<key>-<tasks>-sources.md` beside the handoffs (477
// T410; `docs/process/process-format.md`, "The conversion's source notes") - which source holds each reason and figure, with path
// and line, so a fix round reads them in place of every source (483 T33's fix round 1 spent 6 of its 14.7 minutes rereading).
// Keyed as a build half's handoff is, so another feature's or task's notes never reach this brief; no sweep takes them, a fix
// round coming after the conversion's landing.
pub(super) fn sources_of(common: &Path, key: &str, bundle: &[String]) -> Option<PathBuf> {
    let notes = common
        .join("l7r-handoffs")
        .join(format!("{key}-{}-sources.md", bundle.join("-")));
    notes.is_file().then_some(notes)
}

// The tree feature `key`'s `tasks` hold where an earlier builder was briefed into that hold (501 T68), by the pool's log; none for a
// first brief.
pub(super) fn earlier(key: &str, tasks: &[String], common: &Path) -> Option<Tree> {
    let ours = |t: &Tree| t.feature == key && tasks.iter().any(|x| t.tasks.contains(x));
    let held = builder_pool::read(common).into_iter().find(ours)?;
    let since = l7r_base::iso::parse(&held.since)?;
    let log = common.join(l7r_base::names::POOL_LOG);
    let tree = held.tree.display().to_string();
    let briefed = l7r_lane::lane_log::lines_with(&log, &["\"brief\""])
        .iter()
        .filter(|l| l["event"] == "brief" && l["tree"] == tree.as_str())
        .filter_map(|l| l["utc"].as_str().and_then(l7r_base::iso::parse))
        .any(|at| at >= since);
    briefed.then_some(held)
}

// THE LINE THAT SENDS A FRESH BUILDER ON FROM THE ONE BEFORE IT in the hold `held` (501 T68), for a task and a lane's fix-up alike: the
// handoffs it left ([`left`]), newest first, or with none the tree's own changes. WHY: on 2026-12-22 the brief made again for 498 T06 and
// 491 T36 named no handoff, and their fresh builders did not read theirs.
pub(super) fn go_on(common: &Path, held: &Tree) -> String {
    let files = left(common, held);
    let first = if files.is_empty() {
        "it left no handoff, so read `git status` and `git diff` there first".to_owned()
    } else {
        let named: Vec<String> = files.iter().map(|f| f.display().to_string()).collect();
        format!(
            "read its handoff first, before anything else: {}",
            named.join(", then ")
        )
    };
    format!("GO ON FROM IT: an earlier builder worked this in this tree and stopped short of its hand-in, its uncommitted work kept here; {first}. Go on from its next steps, keep the tree's changes, never start over.\n")
}

// How much of a handoff's opening is read for its tree's path: every handoff read on 2026-12-22 named it in its first two lines (a GUESS).
// PROCESS: GUESS
const HEAD: usize = 1_500;

// The handoffs the builders of the hold `held` left, newest first: each `.md` of `l7r-handoffs/` written since it was taken, but a
// conversion's source notes, named for one of its tasks (`<feature>-<task>-...`) or naming its tree in its opening ([`HEAD`]) - a context
// cap's exit is named by its session or by the task alone (`T36-<session>.md`), which another feature's T36 shares.
fn left(common: &Path, held: &Tree) -> Vec<PathBuf> {
    let since = l7r_base::iso::parse(&held.since).unwrap_or(f64::MAX);
    let tree = held.tree.display().to_string();
    let ours = |name: &str| {
        let of = |t: &String| name.starts_with(&format!("{}-{t}-", held.feature));
        held.tasks.iter().any(of)
    };
    let opens = |p: &Path| {
        let bytes = std::fs::read(p).unwrap_or_default();
        let head = String::from_utf8_lossy(&bytes[..bytes.len().min(HEAD)]).into_owned();
        // whole, so b1's is not b11's
        let whole = |at: usize| !head[at + tree.len()..].starts_with(|c: char| c.is_alphanumeric());
        head.match_indices(&tree).any(|(at, _)| whole(at))
    };
    let mut found: Vec<(f64, PathBuf)> = std::fs::read_dir(common.join("l7r-handoffs"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let at = e.metadata().and_then(|m| m.modified()).ok()?;
            let at = at.duration_since(std::time::UNIX_EPOCH).ok()?;
            Some((at.as_secs_f64(), e.path()))
        })
        .filter(|(at, p)| {
            let name = p
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            let kind = name.ends_with(".md") && !name.ends_with("-sources.md");
            *at >= since && kind && (ours(&name) || opens(p))
        })
        .collect();
    found.sort_by(|a, b| b.0.total_cmp(&a.0));
    found.into_iter().map(|(_, p)| p).collect()
}
