//! A split plan's opening both sides changed (477 T427): the parts list and the archive markers merged as sets, the other words
//! judged whole - the shapes of `make file-staged`'s four stops on 477's plan.md on 2026-12-12 (0540f15f4d, e95bfb4d15, e50c3a6a99).

use std::fmt::Write as _;

use super::super::sections;

const MARK: &str = "<!-- plan split into plan/ (477 T238): the parts listed below -->\n";
const END: &str = "<!-- the open plan's parts end here -->\n";

/// An archive marker for task `t`.
fn marker(t: &str) -> String {
    format!("<!-- plan-archive: {t} to {t} moved to plan-done.md, 2026-12-12 (feature 375 FR-044) -->\n")
}

/// A split plan: its head, the parts listed by number, the markers after the list's end and the sections' ids.
fn plan(head: &str, parts: &[u32], markers: &[&str], sections: &[&str]) -> String {
    let mut out = format!("# Plan\n\n{head}\n\n{MARK}");
    for n in parts {
        writeln!(out, "- `plan/{n:02}-t{n}.md`").unwrap();
    }
    writeln!(out, "{END}").unwrap();
    for t in markers {
        out += &marker(t);
    }
    if !markers.is_empty() {
        out.push('\n');
    }
    for id in sections {
        write!(out, "### T{id}\n\nits stub\n\n").unwrap();
    }
    out
}

#[test]
fn both_sides_rolled_lines_are_merged_as_sets_and_their_sections_kept() {
    let ok = |b: &str, o: &str, t: &str| sections::merged(b, o, t).unwrap();
    // RED FIRST (477 T427): before the rule every case here stopped, "both sides changed the text before the first task's section"
    // 0540f15f4d's shape: both rolled the plan over into part 39, staging into 40 too, both dropped the marker; each filed a stub
    assert_eq!(
        ok(
            &plan("words", &[1, 38], &["T417"], &["1"]),
            &plan("words", &[1, 38, 39, 40], &[], &["1", "2"]),
            &plan("words", &[1, 38, 39], &[], &["1", "3"]),
        ),
        plan("words", &[1, 38, 39, 40], &[], &["1", "2", "3"])
    );
    // e95bfb4d15's shape: staging added parts and replaced the markers, the clone dropped two parts (their files deleted with them)
    assert_eq!(
        ok(
            &plan("words", &[31, 32, 33, 34], &["T408", "T410"], &["1"]),
            &plan("words", &[31, 32, 33, 34, 37], &["T417"], &["1"]),
            &plan("words", &[31, 34], &["T408", "T410"], &["1", "3"]),
        ),
        plan("words", &[31, 34, 37], &["T417"], &["1", "3"])
    );
    // the other side's new marker beside a frame with none, and its part placed among the frame's by number, or before the first
    assert_eq!(
        ok(
            &plan("words", &[2, 5], &[], &[]),
            &plan("words", &[2, 5, 6], &[], &[]),
            &plan("words", &[1, 2, 3, 5], &["T9"], &[]),
        ),
        plan("words", &[1, 2, 3, 5, 6], &["T9"], &[])
    );
    // both sides changed the parts list: a marker the other side dropped leaves the frame with the blank line before it, and one
    // each side added stands after the frame's own
    assert_eq!(
        ok(
            &plan("words", &[1], &["T1"], &["1"]),
            &plan("words", &[1, 2], &["T1"], &["1"]),
            &plan("words", &[1, 3], &[], &["1"]),
        ),
        plan("words", &[1, 2, 3], &[], &["1"])
    );
    assert_eq!(
        ok(
            &plan("words", &[1], &[], &["1"]),
            &plan("words", &[1, 2], &["T1"], &["1"]),
            &plan("words", &[1, 3], &["T2"], &["1"]),
        ),
        plan("words", &[1, 2, 3], &["T1", "T2"], &["1"])
    );
    // the words one side changed are that side's, the clone's (ours) or the builder's (theirs)
    let changed = plan("new words", &[1, 2], &[], &[]);
    assert_eq!(
        ok(
            &plan("words", &[1], &[], &[]),
            &changed,
            &plan("words", &[1, 3], &[], &[])
        ),
        plan("new words", &[1, 2, 3], &[], &[])
    );
    assert_eq!(
        ok(
            &plan("words", &[1], &[], &[]),
            &plan("words", &[1, 3], &[], &[]),
            &changed
        ),
        plan("new words", &[1, 2, 3], &[], &[])
    );
}

#[test]
fn an_opening_merged_by_no_set_still_stops() {
    let stop = |b: &str, o: &str, t: &str| sections::merged(b, o, t).unwrap_err();
    let why = "both sides changed the text before the first task's section";
    // both changed the other words, differently
    assert_eq!(
        stop(
            &plan("words", &[1], &[], &[]),
            &plan("ours", &[1, 2], &[], &[]),
            &plan("theirs", &[1, 3], &[], &[]),
        ),
        why
    );
    // the other side's line of a list the frame holds none of (the decisions' parts)
    let base = plan("words", &[1], &[], &[]);
    let theirs = base.replace(END, &format!("- `plan/decisions-01-d1-to-d4.md`\n{END}"));
    assert_eq!(stop(&base, &plan("words", &[1, 2], &[], &[]), &theirs), why);
}
