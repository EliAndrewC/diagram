// A REPAIR'S BLOCK UNDER THE PREFIX GUARD'S CAP: the longest REPAIR lines - an arbiter's ruling on one change with its red
// attempts, one change's carry in conflict, two changes with the rest still to apply - each put in a fix's block and counted at a
// real tree's paths; and a block whose entry is long in its reading or its tasks. No repository is read, and the names are as long as
// the lane's own (462 T600's repair r686).

use std::path::{Path, PathBuf};

use l7r_queue::builder_queue::repairs::Repair;

use super::super::repair_fit::{fitted, stamped, tasks, CAP};
use super::super::repair_lines::line_over;
use super::super::{block, Ask};

const TREE: &str = "/diagram/.worktrees/b1";
const NO_TREE: &str = "/no-clone/.worktrees/b1";

// A fix's block for a repair whose REPAIR line is `line`, of the fixtures' feature.
fn blocked(r: &Repair, line: &str) -> String {
    let a = Ask {
        task: "T600,T601",
        feature: "462",
        kind: "fix",
        jobs: 1,
        measures: "",
        crates: "",
        blocks: "",
        load: false,
        repair: "r686",
        close_out: "",
        sweep: false,
        procedure: None,
        plan: None,
    };
    // a `fix` entry's own line reads no repository; the line asked about takes its place
    let plain = Repair {
        id: "r686".to_owned(),
        kind: "fix".to_owned(),
        ..Repair::default()
    };
    let own = line_over(&plain, &|| None);
    let dir = l7r_os::tempdir::TempDir::new("brief-cap");
    let out = block(
        &a,
        ("462", "462-efficiency-backlog"),
        dir.path(),
        (Path::new("/c"), Path::new("/h.md"), None),
        (Some(&plain), "", false, &[]),
    );
    assert!(out.contains(&own), "{out}");
    assert!(line.contains(&r.read()), "{line}");
    out.replace(&own, line)
        .replace(&*dir.path().to_string_lossy(), TREE)
}

fn repair(kind: &str, why: &str) -> Repair {
    Repair {
        id: "r686".to_owned(),
        kind: kind.to_owned(),
        batch: "check-3781".to_owned(),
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
        attempt: "ask:lane-462-T600".to_owned(),
        clone: "/diagram/.worktrees/coordinator".to_owned(),
        ruling: "specs/open/features/462-efficiency-backlog/arbiter.jsonl line 12".to_owned(),
        attempts: vec![
            format!("{lane}/check-3781-2.log"),
            format!("{lane}/check-3785-1.log"),
        ],
        changes: vec!["a".repeat(40)],
        ..repair("fix", "arbiter")
    };
    let carried = Repair {
        attempt: format!("{lane}/check-3781-carry-{}.log", "a".repeat(10)),
        units: vec!["scripts/n.py".to_owned()],
        changes: vec!["a".repeat(40)],
        ..repair("integrate", "conflict")
    };
    let pushed = Repair {
        attempt: format!("{lane}/check-3781-2.log"),
        ..repair("integrate", "push")
    };
    let rest = PathBuf::from("/diagram/.git/worktrees/b1/l7r-rest");
    // two changes, the first in conflict and the second still to apply; and a ruling on two changes
    let both = Repair {
        changes: vec!["a".repeat(40), "b".repeat(40)],
        ..carried.clone()
    };
    let ruled_both = Repair {
        changes: vec!["a".repeat(40), "b".repeat(40)],
        ..ruled.clone()
    };
    // the longest line of reds the search met beside its log's, of the lane's real names
    let beside = "RED TOO in the search's logs beside it, by this change or another: rust/gate/crates/measure_session (check-3781-p19.log), rust/gate/crates/measure_session (check-3781-p19.log), rust/gate/crates/measure_session (check-3781-p19.log) (+12 more).\n";
    let red = Repair {
        attempt: format!("{lane}/check-3781.log"),
        ..repair("fix", "red")
    };
    let line = format!("{}\n{beside}", line_over(&red, &|| None));
    let n = blocked(&red, &line).chars().count();
    assert!(n < CAP, "{n}");
    for (r, rest) in [
        (ruled, None),
        (ruled_both, None),
        (carried, None),
        (both, Some(rest.clone())),
        (pushed, Some(rest)),
    ] {
        let line = line_over(&r, &|| rest.clone());
        let out = blocked(&r, &line);
        let n = out.chars().count();
        assert!(n < CAP, "{n} {out}");
    }
}

// Catches a repair of two changes whose first stands in conflict briefed with no word of the rest to apply, or one with no rest
// told to run a file that does not stand.
#[test]
fn a_carry_in_conflict_names_the_rest_still_to_apply_where_one_stands() {
    let r = repair("integrate", "conflict");
    let said = line_over(&r, &|| Some(PathBuf::from("/g/l7r-rest")));
    let todo = "(batch check-3781, integrate: carry in conflict): the lane ejected aaaaaaaaaa bbbbbbbbbb, applied in your tree uncommitted in order, one over the other, handed in as ONE commit - resolve what stands unmerged, `git add` it, then run each line of /g/l7r-rest in order, each the same way, make it green.";
    assert!(said.contains(todo), "{said}");
    let none = line_over(&r, &|| None);
    assert!(none.contains("`git add` it, make it green."), "{none}");
}

// The block of `r` itself, of the tasks `task`, in a tree of no repository whose path is about as long as a real one's.
fn block_of(r: &Repair, task: &str) -> String {
    let a = Ask {
        task,
        feature: "462",
        kind: if r.kind == "fixup" { "fixup" } else { "fix" },
        jobs: 1,
        measures: "",
        crates: "",
        blocks: "",
        load: false,
        repair: "r686",
        close_out: "",
        sweep: false,
        procedure: None,
        plan: None,
    };
    block(
        &a,
        ("462", "462-efficiency-backlog"),
        Path::new(NO_TREE),
        (Path::new("/c"), Path::new("/h.md"), None),
        (Some(r), "", false, &[]),
    )
}

// Catches an entry whose reading runs to thousands of characters, as an on-top entry's does with a clause for each file, printed
// whole in its brief's block; and a cut that takes the log's path, the block's later lines, or the way to the rest.
// Asserts BUILDER_BRIEF_FROM_TOOLING.block_short.
#[test]
fn a_reading_too_long_for_the_block_is_cut_and_says_how_to_read_it_whole() {
    let log = "/diagram/.git/l7r-lane/attempts/check-3781.log";
    let r = Repair {
        attempt: format!(
            "{log} (red red); nothing reverted: {}",
            "docs/a.md would be touched; ".repeat(300)
        ),
        ..repair("integrate", "on-top")
    };
    let out = block_of(&r, "T600");
    let n = out.chars().count();
    assert!(n < CAP, "{n} {out}");
    assert!(n > CAP - 40, "{n}: the reading is cut to what fits");
    let start = format!("fix its red on top, green; your hand-in is ONE commit there. Mend small things its output names in these files too, with tests; file only what one pass cannot. Read first: the gate's output {log} (red red); nothing reverted: docs/a.md");
    assert!(out.contains(&start), "{out}");
    let whole = " ... (cut; whole: `grep '\"r686\"' <git common dir>/l7r-lane/repairs.jsonl`)\nSTOP POINT (fix): the REPAIR line's work, its tests with it - then ";
    assert!(out.contains(whole), "{out}");
    assert!(out.ends_with("push or rewrite history.\n"), "{out}");
}

// Catches a reading cut in a block that fits, one cut where the pointer is longer than what it saves, and one cut below its least.
#[test]
fn a_reading_is_cut_only_where_that_saves_room() {
    let of = |attempt: String| Repair {
        attempt,
        ..repair("fix", "red")
    };
    let long = of("word ".repeat(100));
    let short = of("/l/a.log".to_owned());
    let around = |r: &Repair, n: usize| format!("{}{}", r.read(), "x".repeat(n));
    let fits = around(&long, CAP - 1 - long.read().len());
    assert_eq!(fitted(fits.clone(), &long), fits);
    let brief = around(&short, CAP);
    assert_eq!(fitted(brief.clone(), &short), brief);
    // one character over is cut; far over keeps the least and no less
    assert!(fitted(format!("{fits}x"), &long).chars().count() < CAP);
    let least = fitted(around(&long, 9 * CAP), &long);
    let kept = least.split(" ... (cut").next().unwrap().len();
    assert!((110..=120).contains(&kept), "{kept}");
}

// Catches a fix-up whose refused row or reds run long printed whole, the reds cut where cutting the row was enough, and a fix-up told
// to file what its STOP POINT says it files nothing of.
#[test]
fn a_fix_up_s_long_rows_are_cut_and_then_its_reds() {
    let red = "rust/gate/crates/task_brief/src/builder_brief/repair_lines.rs cover-run";
    let of = |refused: &str| Repair {
        attempt: "/diagram/.git/l7r-lane/attempts/check-3781-2.log".to_owned(),
        at: "refs/l7r/batch/check-3781".to_owned(),
        base: "c".repeat(40),
        units: vec![red.to_owned(); 9],
        refused: refused.to_owned(),
        ..repair("fixup", "fixup")
    };
    let pointer = " ... (cut; whole: `grep ";
    let row = block_of(&of(&"a claim is owed ".repeat(60)), "T600");
    let n = row.chars().count();
    assert!(n < CAP, "{n} {row}");
    assert!(row.contains("whole: a claim is owed a claim"), "{row}");
    assert_eq!(row.matches(pointer).count(), 1, "{row}");
    assert!(row.contains("... (cut) (+5 more"), "{row}");
    assert!(row.contains(&format!("RED: {red}")), "{row}");
    assert!(!row.contains("FILE what you find"), "{row}");
    let none = block_of(
        &Repair {
            units: vec![red.to_owned()],
            ..of("")
        },
        "T600",
    );
    assert!(!none.contains(pointer), "{none}");
}

// Catches a block that its tasks alone take past the cap briefed twice with the whole of it repeated, and a line of its own put in one
// that needs none.
#[test]
fn a_block_of_dozens_of_tasks_repeats_less_than_the_cap() {
    let many: Vec<String> = (0..118).map(|n| format!("463:T{n}")).collect();
    let out = block_of(&repair("fixup", "fixup"), &many.join(","));
    assert!(out.chars().count() > CAP, "{out}");
    let twice = stamped(out, "2026-12-24T02:00:00Z");
    let (marker, rest) = twice
        .split_once("\nBriefed at 2026-12-24T02:00:00Z.\n")
        .unwrap();
    assert!(
        marker.ends_with(NO_TREE) && marker.contains("463:T117"),
        "{marker}"
    );
    assert!(marker.chars().count() < CAP && rest.chars().count() < CAP);
    assert_eq!(stamped("a\nb\n".to_owned(), "now"), "a\nb\n");
}

// Catches the many tasks of a repair listed again on each line of its block, and a list of a few, or of a brief that is no
// repair's, put out of the command that is copied from it.
#[test]
fn a_repair_s_many_tasks_are_listed_once() {
    let r = repair("fixup", "fixup");
    let many = "T600,T601,T602,T603";
    let out = block_of(&r, many);
    assert_eq!(out.matches(many).count(), 1, "{out}");
    assert!(out.lines().next().unwrap().contains(many), "{out}");
    assert!(out.contains("Tree (held for r686): "), "{out}");
    let hand_in = "`make builder-done T=<the first line's tasks> F=462 ";
    assert!(out.contains(hand_in), "{out}");
    let fix = block_of(&repair("fix", "red"), many);
    assert!(fix.contains(hand_in), "{fix}");
    let few = tasks("T600,T601,T602", Some(&r));
    assert_eq!((&*few.held, &*few.hand_in), ("r686", "T600,T601,T602"));
    for (task, fixing) in [("T600", Some(&r)), (many, None)] {
        let t = tasks(task, fixing);
        assert_eq!([&*t.held, &*t.hand_in], [task; 2]);
    }
}
