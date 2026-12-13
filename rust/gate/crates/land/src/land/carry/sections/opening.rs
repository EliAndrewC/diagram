//! A split plan's OPENING both sides changed, merged by its rolled lines (477 T427): the parts list a roll-over writes (`- `plan/<nn>-...`
//! `, `l7r_shared::speckit::archive::plan_parts`) and the archive markers a tick writes (`<!-- plan-archive: ... -->`) are each a
//! set - a line either side added kept, a line either side removed (the other leaving it) dropped - while every other line of the
//! opening is judged whole as [`super::chosen`] judges it: one side's change, or both the same.
//!
//! WHY: on 2026-12-12 `make file-staged` stopped four times on 477's plan.md, "both sides changed the text before the first task's
//! section" - the clone's filing and `staging`'s hand-ins had each rolled the plan over (both adding `plan/39-t423-to-t419.md`,
//! `staging` `plan/40-t420.md` too) or ticked a task (its marker replaced, a part dropped from the list), every task section an
//! append-only stub - and the session merged each by hand (e95bfb4d15, 0540f15f4d, e50c3a6a99, about ten minutes each). Two of those
//! hand merges kept `staging`'s list whole and so listed parts the merge had deleted (`plan/32-t397.md`, `plan/33-t401-to-t402.md`
//! in e95bfb4d15, `plan/36-t409-to-t412.md` in e50c3a6a99); the set rule drops them with their files.
//!
//! A line of the other side is placed after the frame's last line of its own list (tasks' parts or the decisions' parts) with a
//! lower number, else before that list's first line; a marker after the frame's last marker, else a blank line after the opening's
//! last words. It STOPS (none) where both sides changed the opening's other words differently, or where the frame holds no line of
//! the list the other side's new line belongs to.

use std::collections::HashSet;

use super::marker;

/// A part's line in a split plan's list: the tasks' parts or the decisions' parts (each a bullet naming a file under `plan/`,
/// as `plan/decisions-<nn>-...`).
fn part(line: &str) -> bool {
    line.starts_with("- `plan/")
}

/// A line either side may add or drop while the rest of the opening stands: a part's line or an archive marker.
fn rolled(line: &str) -> bool {
    part(line) || marker(line)
}

/// The list a part's line is in (the decisions' or not) and its number - `(false, 0)` for a name of no number.
fn key(line: &str) -> (bool, usize) {
    let name = line.trim_start_matches("- `plan/");
    let (decisions, name) = match name.strip_prefix("decisions-") {
        Some(rest) => (true, rest),
        None => (false, name),
    };
    let digits: String = name.chars().take_while(char::is_ascii_digit).collect();
    (decisions, digits.parse().unwrap_or(0))
}

/// The opening's words but its rolled lines, each run of blank lines one, the blank space around them aside.
fn words(text: &str) -> String {
    let mut out = String::new();
    for line in text.split_inclusive('\n').filter(|l| !rolled(l)) {
        if !(line.trim().is_empty() && out.ends_with("\n\n")) {
            out.push_str(line);
        }
    }
    out.trim().to_owned()
}

/// The rolled lines of a text, each with its line end.
fn lines_of(text: &str) -> Vec<&str> {
    text.split_inclusive('\n').filter(|l| rolled(l)).collect()
}

/// The three openings merged by the rule (the module's doc), or none where it stops.
pub(super) fn merged(base: &str, ours: &str, theirs: &str) -> Option<String> {
    let (was, ours_said, theirs_said) = (words(base), words(ours), words(theirs));
    // the frame: the side whose words the merge keeps, its other lines the rest of the opening
    let (frame, other) = if theirs_said == was || theirs_said == ours_said {
        (ours, theirs)
    } else if ours_said == was {
        (theirs, ours)
    } else {
        return None;
    };
    let (base, ours, theirs) = (lines_of(base), lines_of(ours), lines_of(theirs));
    let held = |side: &[&str], line: &str| side.contains(&line);
    // a base line both sides kept, and every line one side added
    let kept = |line: &str| !held(&base, line) || (held(&ours, line) && held(&theirs, line));
    let keep: HashSet<&str> = ours
        .iter()
        .chain(&theirs)
        .copied()
        .filter(|l| kept(l))
        .collect();
    let mut out: Vec<&str> = Vec::new();
    for line in frame.split_inclusive('\n') {
        if !rolled(line) || keep.contains(line) {
            out.push(line);
        } else if marker(line) && out.last().is_some_and(|l| l.trim().is_empty()) {
            // a dropped marker takes the blank line before it, so no two blank lines are left
            out.pop();
        }
    }
    let framed = lines_of(frame);
    for line in lines_of(other) {
        if !keep.contains(line) || framed.contains(&line) {
            continue;
        }
        let at = if part(line) {
            let (list, n) = key(line);
            let of_list = |l: &&str| part(l) && key(l).0 == list;
            let after = out.iter().rposition(|l| of_list(l) && key(l).1 < n);
            after
                .map(|i| i + 1)
                .or_else(|| out.iter().position(of_list))?
        } else if let Some(i) = out.iter().rposition(|l| marker(l)) {
            i + 1
        } else {
            let i = out
                .iter()
                .rposition(|l| !l.trim().is_empty())
                .map_or(0, |i| i + 1);
            out.insert(i, "\n");
            i + 1
        };
        out.insert(at, line);
    }
    Some(out.concat())
}
