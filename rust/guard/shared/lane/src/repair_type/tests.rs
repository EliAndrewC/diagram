// A repair entry's words: its name, the crates its red units name, what its builder reads first, and the command that briefs it.

use super::*;

fn strings(of: &[&str]) -> Vec<String> {
    of.iter().map(|s| (*s).to_owned()).collect()
}

// Repair r3 of kind `kind` over 461's T13 and T14, filed for `why` with the red `units`.
fn repair(kind: &str, why: &str, units: &[&str]) -> Repair {
    Repair {
        id: "r3".to_owned(),
        key: "461".to_owned(),
        tasks: strings(&["T13", "T14"]),
        kind: kind.to_owned(),
        why: why.to_owned(),
        units: strings(units),
        attempt: "/a/1.log".to_owned(),
        changes: strings(&["aaaaaaaaaa11", "bbbbbbbbbb22"]),
        ..Repair::default()
    }
}

// An integrate entry held under `main`, as the lane files one with no task of its own.
fn on_main(why: &str, units: &[&str]) -> Repair {
    Repair {
        key: MAIN_KEY.to_owned(),
        ..repair(INTEGRATE, why, units)
    }
}

#[test]
fn a_head_start_is_picked_by_its_commit() {
    let folded = Folded {
        commit: "c0ffee".to_owned(),
        ..Folded::default()
    };
    let linted = Linted {
        commit: "c0ffee".to_owned(),
        ..Linted::default()
    };
    let pick = "git cherry-pick -n c0ffee";
    assert_eq!((folded.pick(), linted.pick()), (pick.into(), pick.into()));
}

#[test]
fn a_red_s_crates_are_its_units_directories_once_each() {
    let units = [
        "rust/a rust/b (+2 more) lint",
        "rust/a/src/x.rs cover-run",
        "docs/a.md named by rust/c/src/tests.rs test",
        "docs/a.md test",
        "first-pass a row",
        "",
    ];
    let red = repair("fix", "red", &units);
    assert_eq!(red.crates(), ["rust/a", "rust/b", "rust/c"]);
}

// A ruling's words and an integrate entry's conflicting files are no red units; a red merge's and develop's own are.
#[test]
fn only_a_gate_s_red_names_crates() {
    let unit = ["rust/a test"];
    let none: [Repair; 3] = [
        repair("fix", "arbiter", &unit),
        repair(INTEGRATE, "conflict", &unit),
        Repair {
            main: "m".to_owned(),
            ..on_main("main", &unit)
        },
    ];
    assert!(none.iter().all(|r| r.crates().is_empty()));
    for why in ["main", "red", WHY_DEVELOP, WHY_HAND_INS] {
        assert_eq!(on_main(why, &unit).crates(), ["rust/a"], "{why}");
    }
}

#[test]
fn a_repair_is_named_and_briefed_by_its_tasks_and_one_under_main_by_its_id() {
    let r = repair(FIXUP, FIXUP, &["rust/a lint"]);
    assert_eq!(r.name(), "461 T13,T14 (repair r3)");
    let command = "make builder-brief T=T13,T14 F=461 KIND=fixup CRATE=\"rust/a\" REPAIR=r3";
    assert_eq!(r.command(), command);
    assert_eq!(r.state(), format!("{command} aaaaaaaaaa11 bbbbbbbbbb22"));
    // an integrate entry is a fix's brief; a conflict names no crate
    let carry = repair(INTEGRATE, "conflict", &["a.txt"]);
    let command = "make builder-brief T=T13,T14 F=461 KIND=fix REPAIR=r3";
    assert_eq!(carry.command(), command);
    let main = on_main(WHY_DEVELOP, &["rust/a test"]);
    let command = "make builder-brief CRATE=\"rust/a\" REPAIR=r3";
    assert_eq!(main.command(), command);
}

#[test]
fn an_alone_batch_s_entry_is_the_one_under_main_red_in_its_review_gate_or_push() {
    for why in ALONE_WHYS {
        assert!(on_main(why, &[]).alone(), "{why}");
        assert!(!repair(INTEGRATE, why, &[]).alone(), "{why}");
        assert!(!repair("fix", why, &[]).alone(), "{why}");
    }
    assert!(!on_main(WHY_SPENT, &[]).alone());
}

// An arbiter's repair: its ruling and the red attempts, the second in the first's directory by its name alone.
#[test]
fn an_arbiter_s_repair_reads_its_ruling_and_the_red_attempts() {
    let r = Repair {
        attempt: "ask:lane-461-T13".to_owned(),
        clone: "/c".to_owned(),
        ruling: "specs/open/features/461-x/arbiter.jsonl line 4".to_owned(),
        attempts: strings(&["/c/.git/a/1.log", "/c/.git/a/2.log", "/c/.git/b/3.log"]),
        ..repair("fix", "arbiter", &["continue: fix the test"])
    };
    let read = "the ruling of ask:lane-461-T13 and the red attempts, in /c: specs/open/features/461-x/arbiter.jsonl line 4, .git/a/1.log 2.log .git/b/3.log";
    assert_eq!(r.read(), read);
    // the repair of a change nothing reverted, by the ruling all the same and not by a carry's log
    let on_top = Repair {
        kind: INTEGRATE.to_owned(),
        ..r
    };
    assert_eq!(on_top.read(), read);
}

#[test]
fn a_red_or_a_merge_s_red_is_read_from_the_gate_s_output() {
    let gate = "the gate's output /a/1.log";
    assert_eq!(repair("fix", "red", &["x"]).read(), gate);
    for why in ["red", "main", WHY_DEVELOP, WHY_HAND_INS, WHY_ON_TOP] {
        assert_eq!(on_main(why, &["x"]).read(), gate, "{why}");
    }
    // develop's shared tools that do not build: what failed is named beside the build's output
    let failed = [
        "error[E0425]: no `x` at rust/a/src/x.rs:3:5",
        "rust/a build",
    ];
    let tools = Repair {
        batch: "tools-0123456789".to_owned(),
        ..on_main(WHY_DEVELOP, &failed)
    };
    assert_eq!(tools.read(), "develop's shared tools' failed build /a/1.log: error[E0425]: no `x` at rust/a/src/x.rs:3:5; rust/a build");
    assert_eq!(tools.crates(), ["rust/a"]);
    // a carried batch's red that names no unit, held under its own feature, no units
    assert_eq!(repair(INTEGRATE, WHY_UNNAMED, &[]).read(), gate);
}

#[test]
fn a_review_a_push_a_hold_and_a_spent_or_ended_fix_up_name_what_stopped_them() {
    let units = ["f1 scope", "f2 code"];
    let found = "the tier review's findings in /a/1.log: f1 scope; f2 code";
    assert_eq!(on_main("review", &units).read(), found);
    assert_eq!(on_main(WHY_SPENT, &units).read(), found);
    let push = "the push's output /a/1.log";
    assert_eq!(on_main("push", &units).read(), push);
    assert_eq!(repair(INTEGRATE, "push", &units).read(), push);
    let hold = "the first pass's output /a/1.log";
    assert_eq!(repair(INTEGRATE, WHY_HOLD, &[]).read(), hold);
    let held = format!("{hold}; held by: f1 scope; f2 code");
    assert_eq!(repair(INTEGRATE, WHY_HOLD, &units).read(), held);
    let ended = "the ended batch's fix-up kept at /a/1.log (aaaaaaaaaa): f1 scope; f2 code";
    assert_eq!(on_main(WHY_ENDED, &units).read(), ended);
}

// A conflict's log, with its stopping paths: five named, the rest counted.
#[test]
fn a_conflict_is_read_from_its_log_with_the_paths_in_it() {
    let carry = repair(INTEGRATE, "conflict", &["a", "b"]);
    let said = "the carry's log /a/1.log; in conflict: a b";
    assert_eq!(carry.read(), said);
    let many = repair(INTEGRATE, "revert", &["a", "b", "c", "d", "e", "f", "g"]);
    let said = "the revert /a/1.log; in conflict: a b c d e (+2 more, in the log)";
    assert_eq!(many.read(), said);
    let taking = Repair {
        main: "cccccccccc33".to_owned(),
        ..on_main("main", &[])
    };
    assert_eq!(taking.read(), "the merge /a/1.log");
    let unmerged = Repair {
        snapshot: "dddddddddd44".to_owned(),
        ..taking
    };
    assert_eq!(unmerged.read(), "the merge of origin/main cccccccccc into develop's snapshot dddddddddd, which did not end clean (no conflict is kept: merge them again in your tree)");
    // a why that is no conflict names no path
    let other = repair(INTEGRATE, "stopped", &["a"]);
    assert_eq!(other.read(), "the carry's log /a/1.log");
}
