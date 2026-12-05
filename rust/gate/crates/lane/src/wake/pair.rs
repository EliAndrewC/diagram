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
//! other stop (a reason the rules govern, or none given) wakes once the pair moves, and the handout asks the door itself.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

use l7r_gate_land::land::take_main::{NO_RULE, ONE_SIDE};
use l7r_shared::base_refused::Refused;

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
    let was = stopped(&r.said);
    // each stop that still holds, as the record over the new pair names it: its why kept, so the hold reads back (f228)
    let still: Vec<String> = if was.is_empty() {
        conflicted.into_iter().collect()
    } else {
        was.iter()
            .filter(|(f, why)| fixed(why.as_deref()) && conflicted.contains(*f))
            .map(|(f, why)| format!("{f} ({})", why.as_deref().unwrap_or_default()))
            .collect()
    };
    (!still.is_empty()).then(|| {
        let files: Vec<&str> = still.iter().map(String::as_str).collect();
        format!(
            "merge-main: origin/main NOT merged onto develop - the merge stops in {} - checked again by make lane-wait over the moved tips (git merge-tree, 470 T114)\n",
            files.join(", ")
        )
    })
}

#[cfg(test)]
pub(super) mod tests;
