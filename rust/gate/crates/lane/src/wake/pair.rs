//! A MOVED PAIR CHECKED BEFORE IT WAKES (470 T114, the tier review's f226 of lane-169): a handout refusal stands for the pair of
//! tips it was asked of (`l7r_shared::base_refused`), and either tip moving was read as "a handout would now succeed". But every lane
//! landing moves `origin/main` while `develop` may still lack the merge that conflicts, so the wait woke the session once a landing
//! over a refusal that still stood - its handout refused again, re-recorded, the wait re-armed, the next landing the same: a wake a
//! landing through the 11 hours of 2026-12-04, against the task line's "no extra turns or false alarms".
//!
//! So the new pair is merged first with no side effect on any tree or ref - `git merge-tree --write-tree --name-only`, which writes
//! only unreferenced objects into the common directory - and it still refuses where a file the door stopped in (named by the
//! recorded `said`, "the merge stops in <file> (<why>), ... - ...") still conflicts; where the record names no file, any conflict.
//! Label: an equivalent check, the easier route (the door's own rules, `land --merge-main`, need a clean tool-owned tree): git's
//! plain merge is stricter than the door's (the carry's rules resolve a ledger or a record git leaves conflicted), so only the files
//! that stopped the door are held against the pair; a new conflict in another file the rules cannot finish wakes once, and the
//! handout records it. A check that cannot run (no git, no such commits) wakes, as before this check.
//!
//! ONLY A STOP NO RULE CAN FLIP HOLDS (470 T121, the tier review's f228 of lane-169): a file the door stopped in by a rule's reason
//! (a prose line, a record that is not JSON, a hunk both sides changed) can pass that rule on the moved pair while git still lists
//! it - a hold there recorded a refusal over a pair no handout was refused on, carried forward a landing at a time, and kept the
//! pool-idle Stop quiet: the silent stall T114 ends. So only the stops whose reason no content can change hold the pair - the
//! carry's [`NO_RULE`] and [`ONE_SIDE`] - and the record over the new pair keeps each one's reason, so it reads back the same; any
//! other stop (a reason the rules govern, or none given) is asked of the door's own rules below.
//!
//! A TRIAL MERGE BY THE DOOR'S RULES (468 T258): that other stop woke the session as soon as the pair moved - at ~04:05Z 2026-12-06
//! develop moved (b7bfcc7144 to 753d4b587f) while the door's stop in `rust/gate/crates/task/src/builder_queue/tests.rs` (the prose
//! rule's "a line that is not prose") still stood, and the next handout was refused on it: a wasted wake. So where git's merge
//! conflicts and no stop above holds, the pair is merged by the handout's own code (`land --merge-main`'s `merge_onto`, in
//! process) in a scratch detached tree of the clone, `<common>/l7r-lane-wait-trial-<pid>`, made and removed around it: the files it
//! stops in are the refusal over the new pair, recorded with their reasons; a merge that passes, or `origin/main` held by
//! `develop`, wakes. Its cost, once a pair moves while a refusal stands: a checkout of the tree (4.9 s add and 0.7 s remove of
//! 23,211 files, measured 2026-12-05). A trial that cannot run wakes, as before. Label: the literal thing (the task line's "a
//! trial merge, as builder-tree's own"), its merge commit an unreferenced object.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

use l7r_gate_land::land::take_main::base::{merge_onto, Based};
use l7r_gate_land::land::take_main::{NO_RULE, ONE_SIDE};
use l7r_shared::base_refused::Refused;

/// The scratch tree's name under the git common directory, the wait's pid after it.
const TRIAL: &str = "l7r-lane-wait-trial";

/// The files a recorded refusal's `said` names, each with its why (none where the entry gives none, 470 T121): the list after "the merge stops in ", up to its first " - " outside a why's
/// parentheses, its entries split at ", " outside them too. A list of files only: each entry reads `<path>` or `<path> (<why>)`, the
/// path holding no space, else the refusal names no file and the set is empty (470 T120, f229: "no unmerged path: the merge did not
/// start", "the merge's commit failed: ...", the archive rule's bare reason - and the words a ", " in them would split off - are no
/// files, so the caller's "any conflict" holds such a refusal rather than a set nothing intersects).
pub(super) fn stopped(said: &str) -> BTreeMap<String, Option<String>> {
    let Some((_, rest)) = said.split_once("the merge stops in ") else {
        return BTreeMap::new();
    };
    let mut entries = vec![String::new()];
    let mut depth = 0usize;
    let mut at = 0;
    while let Some(c) = rest[at..].chars().next() {
        let next = &rest[at + c.len_utf8()..];
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            ' ' if depth == 0 && next.starts_with("- ") => break,
            ',' if depth == 0 && next.starts_with(' ') => {
                entries.push(String::new());
                at += 2;
                continue;
            }
            _ => {}
        }
        if let Some(e) = entries.last_mut() {
            e.push(c);
        }
        at += c.len_utf8();
    }
    entries
        .iter()
        .map(|e| file_of(e.trim()))
        .collect::<Option<BTreeMap<String, Option<String>>>>()
        .unwrap_or_default()
}

/// The path an entry of the stop list names and its why - `<path>` or `<path> (<why>)`, the path with no space - else none.
fn file_of(entry: &str) -> Option<(String, Option<String>)> {
    let (path, why) = match entry.split_once(" (") {
        Some((p, why)) => (p, Some(why.strip_suffix(')')?.to_owned())),
        None => (entry, None),
    };
    (!path.is_empty() && !path.contains(char::is_whitespace)).then(|| (path.to_owned(), why))
}

/// Whether a stop's why is one no content can flip (the module's doc, f228): the carry has no rule for the file, or one side added
/// or deleted it.
fn fixed(why: Option<&str>) -> bool {
    why.is_some_and(|w| w == NO_RULE || w == ONE_SIDE)
}

/// Whether the refusal `r` still stands over the moved pair `develop` and `main` under the git common directory `common` (the
/// module's doc): the refusal's line to record over the new pair, none where the merge would pass or could not be checked.
pub(super) fn still_refused(
    common: &Path,
    r: &Refused,
    develop: &str,
    main: &str,
) -> Option<String> {
    let done =
        l7r_gate_core::spawn::output(Command::new("git").arg("--git-dir").arg(common).args([
            "merge-tree",
            "--write-tree",
            "--name-only",
            "--no-messages",
            develop,
            main,
        ]))
        .ok()?;
    // exit 1 is a merge with conflicts, its first line the tree and each further line a conflicted path; 0 clean, else no check
    if done.status.code() != Some(1) {
        return None;
    }
    let text = String::from_utf8_lossy(&done.stdout);
    let conflicted: BTreeSet<String> = text.lines().skip(1).map(str::to_owned).collect();
    // each stop no rule can flip that still conflicts, as the record over the new pair names it: its why kept, so the hold reads
    // back (f228) - no trial needed
    let still: Vec<String> = stopped(&r.said)
        .iter()
        .filter(|(f, why)| fixed(why.as_deref()) && conflicted.contains(*f))
        .map(|(f, why)| format!("{f} ({})", why.as_deref().unwrap_or_default()))
        .collect();
    let (still, how) = if still.is_empty() {
        (
            trial(common, develop, main)?,
            "a trial merge by the door's rules, 468 T258",
        )
    } else {
        (still, "git merge-tree, 470 T114")
    };
    Some(format!(
        "merge-main: origin/main NOT merged onto develop - the merge stops in {} - checked again by make lane-wait over the moved tips ({how})\n",
        still.join(", ")
    ))
}

/// The files the door's own rules stop in (each `<path> (<why>)`) merging `main` onto `develop`, by `land --merge-main`'s code in a
/// scratch tree of the clone made and removed here (the module's doc, 468 T258) - none where the merge passes, or where the trial
/// could not run (a wake, as before the check).
fn trial(common: &Path, develop: &str, main: &str) -> Option<Vec<String>> {
    let place = common.join(format!("{TRIAL}-{}", std::process::id()));
    let git = |args: &[&str]| {
        l7r_gate_core::spawn::output(Command::new("git").arg("--git-dir").arg(common).args(args))
    };
    let at = place.to_string_lossy().into_owned();
    let made = git(&["worktree", "add", "-q", "--detach", &at, develop]).ok()?;
    let based = made
        .status
        .success()
        .then(|| merge_onto(&place, main, develop));
    let _ = git(&["worktree", "remove", "--force", &at]);
    match based? {
        Ok(Based::Conflict { files }) => Some(files),
        _ => None,
    }
}

/// A DEAD WAIT'S TRIAL TREE REMOVED (468 T260): a `make lane-wait` killed during [`trial`]'s ~6 s merge left
/// `<common>/l7r-lane-wait-trial-<pid>` (about 300 MB) and its worktree registration behind (reported by 468 T258's builder,
/// 2902fcb373). So a wait's start removes each such tree whose pid no longer runs (no `/proc/<pid>`; no signal is sent) - by
/// `git worktree remove --force`, the directory itself where that leaves it (a kill before its registration) - and prunes the
/// registrations, a line said for each; a live pid's tree (this wait's own, or another wait's trial) is kept. Label: the literal
/// thing (the task line's "remove a dead pid's trial tree at the next lane-wait start ... and prune its registration, logged").
pub(super) fn sweep(common: &Path) -> Vec<String> {
    let mut said = Vec::new();
    let prefix = format!("{TRIAL}-");
    for e in std::fs::read_dir(common).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let Some(pid) = name
            .strip_prefix(&prefix)
            .and_then(|p| p.parse::<u32>().ok())
        else {
            continue;
        };
        if Path::new(&format!("/proc/{pid}")).exists() {
            continue;
        }
        let place = e.path();
        let _ = l7r_gate_core::spawn::output(
            Command::new("git")
                .arg("--git-dir")
                .arg(common)
                .args(["worktree", "remove", "--force"])
                .arg(&place),
        );
        let gone = !place.exists() || std::fs::remove_dir_all(&place).is_ok();
        let (did, then) = if gone {
            ("removed", "")
        } else {
            ("could not remove", " - remove it by hand")
        };
        said.push(format!(
            "lane: {did} {} (its make lane-wait, pid {pid}, no longer runs){then}",
            place.display()
        ));
    }
    if !said.is_empty() {
        let _ = l7r_gate_core::spawn::output(
            Command::new("git")
                .arg("--git-dir")
                .arg(common)
                .args(["worktree", "prune"]),
        );
    }
    said
}

#[cfg(test)]
pub(super) mod tests;
