// A REPAIR'S BLOCK UNDER THE PREFIX GUARD'S CAP (461 T67, T95, T96, T102; from `builder_done`'s repair tests, 491 T35): the longest
// REPAIR lines - an arbiter's ruling on one change with its red attempts, one change's carry in conflict, two
// changes with the rest still to apply - each put in a fix's block and counted at a real tree's paths, no repository read, the feature's and tasks' names the
// fixtures' short ones, as those tests counted it.

use std::path::{Path, PathBuf};

use l7r_queue::builder_queue::repairs::Repair;

use super::super::repair_lines::line_over;
use super::super::{block, Ask};

const TREE: &str = "/diagram/.worktrees/b1";

// A fix's block for a repair whose REPAIR line is `line`, of the fixtures' feature.
fn blocked(r: &Repair, line: &str) -> String {
    let a = Ask {
        task: "T01,T02",
        feature: "9001",
        kind: "fix",
        jobs: 1,
        measures: "",
        crates: "",
        blocks: "",
        load: false,
        entry: "",
        repair: "r1",
        close_out: "",
        sweep: false,
        procedure: None,
        plan: None,
    };
    // a `fix` entry's own line reads no repository; the line asked about takes its place
    let plain = Repair {
        id: "r1".to_owned(),
        kind: "fix".to_owned(),
        ..Repair::default()
    };
    let own = line_over(&plain, &|| None);
    let dir = l7r_base::tempdir::TempDir::new("brief-cap");
    let out = block(
        &a,
        ("9001", "9001-x"),
        dir.path(),
        (Path::new("/h.md"), None),
        (Some(&plain), "", false, &[]),
    );
    assert!(out.contains(&own), "{out}");
    assert!(line.contains(&r.read()), "{line}");
    out.replace(&own, line)
        .replace(&*dir.path().to_string_lossy(), TREE)
}

fn repair(kind: &str, why: &str) -> Repair {
    Repair {
        id: "r1".to_owned(),
        kind: kind.to_owned(),
        batch: "9001-1".to_owned(),
        why: why.to_owned(),
        changes: vec!["a".repeat(40), "b".repeat(40)],
        ..Repair::default()
    }
}

// Catches a REPAIR line grown until its brief's block repeats the prefix guard's 2,000 characters, which refuses the dispatch.
// Asserts BUILDER_BRIEF_FROM_TOOLING.block_short.
#[test]
fn the_longest_repair_lines_leave_a_fix_s_block_under_the_cap() {
    let lane = "/diagram/.git/l7r-lane/attempts";
    let ruled = Repair {
        attempt: "ask:lane-T01".to_owned(),
        clone: "/diagram/.worktrees/coordinator".to_owned(),
        ruling: "specs/9001-x/arbiter.jsonl line 2".to_owned(),
        attempts: vec![
            format!("{lane}/9001-1-2.log"),
            format!("{lane}/9001-3-1.log"),
        ],
        changes: vec!["a".repeat(40)],
        ..repair("fix", "arbiter")
    };
    let carried = Repair {
        attempt: format!("{lane}/9001-1-carry-{}.log", "a".repeat(10)),
        units: vec!["scripts/n.py".to_owned()],
        changes: vec!["a".repeat(40)],
        ..repair("integrate", "conflict")
    };
    let pushed = Repair {
        attempt: "/c/a.log".to_owned(),
        ..repair("integrate", "push")
    };
    let rest = PathBuf::from("/diagram/.git/worktrees/b1/l7r-rest");
    for (r, rest) in [(ruled, None), (carried, None), (pushed, Some(rest))] {
        let line = line_over(&r, &|| rest.clone());
        let out = blocked(&r, &line);
        let n = out.chars().count();
        assert!(n < 2000, "{n} {out}");
    }
}

// 461 T102: catches a repair of two changes whose first stands in conflict briefed with no word of the rest to apply, or one with
// no rest told to run a file that does not stand.
#[test]
fn a_carry_in_conflict_names_the_rest_still_to_apply_where_one_stands() {
    let r = repair("integrate", "conflict");
    let said = line_over(&r, &|| Some(PathBuf::from("/g/l7r-rest")));
    let todo = "(batch 9001-1, integrate: carry in conflict): the lane ejected aaaaaaaaaa bbbbbbbbbb, applied in your tree uncommitted in order, one over the other, handed in as ONE commit - resolve what stands unmerged, `git add` it, then run each line of /g/l7r-rest in the tree in order, each the same way, make it green.";
    assert!(said.contains(todo), "{said}");
    let none = line_over(&r, &|| None);
    assert!(none.contains("`git add` it, make it green."), "{none}");
}
