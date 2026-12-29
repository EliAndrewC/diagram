// The gated attempt's reading on an attempt's text held in memory: no git, no `make`.

use super::*;
use crate::run::fixup::head::Lint;
use karo_gate_reviews::reviews::tier_review::Class;
use serde_json::json;

// The plan gate's row owing batch lane-1's own review, opening with `head`: the row whole, or cut to its tail as the first pass may
// cut it. `more` is another entry it owes.
fn own_row(head: &str, more: &str) -> String {
    format!("land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  plan-gate.sh: {head} | batch lane-1 has tier review findings open (review f1 scope; review f2 scope) - the batch's one fix-up builder's (FR-004); its commit then: make tier-review DO=fixed BATCH=lane-1 COMMIT=<sha>, which bundles the fix-up's check, and its reply with REPLY= (464 T28){more} | The reviewer reads the whole plan against request.md and spec.md, lists its decisions and rules on | each one that narrows what was asked.\n")
}

const WHOLE: &str =
    "with ticked tasks has no current CLEAR plan review.\u{1b}[0m | lane batch lane-1 (tier-review-red)";

fn refused(row: &str) -> String {
    format!("land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  {row}\n")
}

// The reds of an attempt whose output is `text`, no Phase line.
fn reds(text: &str) -> Vec<Red> {
    let place = crate::place::Place {
        tree: "/nonexistent".into(),
        canon: "/nonexistent".into(),
        clones: std::collections::BTreeMap::new(),
    };
    attribute::reds(&[], ("", ""), &place, text)
}

// A change writing `file`, its task `task`.
fn change(task: &str, file: &str) -> Change {
    Change {
        files: vec![file.to_owned()],
        tasks: vec![task.to_owned()],
    }
}

// T01 on `a.txt` and T02 on `two`.
fn set(two: &str) -> [Change; 2] {
    [change("T01", "a.txt"), change("T02", two)]
}

fn ride(i: Option<usize>, unit: &str) -> (Option<usize>, String) {
    (i, unit.to_owned())
}

fn gap(file: &str) -> String {
    format!("{file} - lines no test reaches: 3\n")
}

// The reading of `reds` where each file's last writer is the change that holds it, and no fix-up has a red of its own.
fn read_of(reds: &[Red], changes: &[Change]) -> Read {
    Read::of(reds, changes, changes, Vec::new())
}

#[test]
fn the_make_that_ended_with_no_exit_code_is_named_the_first_pass_first() {
    assert_eq!(no_exit(-1, -1), Some("make land's first pass"));
    assert_eq!(no_exit(0, -1), Some("make done"));
    assert_eq!(no_exit(2, 1), None);
}

#[test]
fn the_batch_s_own_review_row_whole_or_cut_is_no_refusal_while_its_review_is_red() {
    for head in [WHOLE, "ew-red)"] {
        let mut on = reds(&own_row(head, ""));
        assert_eq!(on.len(), 1);
        assert_eq!(code(true, &mut on, "lane-1", (2, 0)), 0, "{head}");
        assert!(on.is_empty());
        // its review not red: a row as any other
        let mut on = reds(&own_row(head, ""));
        assert_eq!(code(false, &mut on, "lane-1", (2, 0)), 2);
        assert_eq!(on.len(), 1);
    }
    // the plan gate owing another entry beside it
    let more = " | 999-elsewhere (no-plan-review) | its plan has no review";
    let mut on = reds(&own_row(WHOLE, more));
    assert_eq!(code(true, &mut on, "lane-1", (2, 0)), 2);
    assert_eq!(on.len(), 1);
}

#[test]
fn another_row_beside_the_own_one_still_refuses_and_a_red_gate_s_exit_stands() {
    let text = own_row(WHOLE, "") + "  push-checks: an audit entry is owed\n";
    let mut on = reds(&text);
    assert_eq!(code(true, &mut on, "lane-1", (2, 0)), 2);
    assert_eq!(on.len(), 1);
    assert_eq!(code(true, &mut reds(""), "lane-1", (0, 1)), 1);
    assert_eq!(code(true, &mut reds(""), "lane-1", (0, 0)), 0);
}

#[test]
fn a_red_review_s_units_join_the_gate_s_one_pass_reds_each_placed_on_its_change() {
    let one = read_of(&reds(&gap("a.txt")), &set("b.txt"));
    let read = one.with(&vec![ride(Some(1), "review f1 scope")]);
    let both = ["a.txt cover-run", "review f1 scope"];
    assert_eq!(read.units, both);
    assert_eq!(read.one_pass, both);
    let on = |i: usize, units: &[&str]| (i, units.iter().map(|u| (*u).to_owned()).collect());
    let placed = Verdict::Placed(vec![on(0, &both[..1]), on(1, &both[1..])]);
    assert_eq!(read.verdict, placed);
    // a finding on the change the gate's red is placed on rides with it
    let one = read_of(&reds(&gap("a.txt")), &set("b.txt"));
    let read = one.with(&vec![ride(Some(0), "review f1 scope")]);
    assert_eq!(read.verdict, Verdict::Placed(vec![on(0, &both)]));
}

#[test]
fn a_green_gate_leaves_the_review_s_units_alone_the_fix_up_s() {
    let rides = vec![
        ride(Some(1), "review f2 scope"),
        ride(Some(0), "review f1 redo"),
    ];
    let read = Read::green().with(&rides);
    assert_eq!(read.units, ["review f2 scope", "review f1 redo"]);
    assert_eq!(read.one_pass, read.units);
    let on = |i: usize, u: &str| (i, vec![u.to_owned()]);
    let placed = vec![on(0, "review f1 redo"), on(1, "review f2 scope")];
    assert_eq!(read.verdict, Verdict::Placed(placed));
    assert_eq!(read.refused, attribute::Refusal::None);
}

// The gate's red on a file no change holds: still all one pass's, its verdict unplaced.
#[test]
fn a_gate_red_placed_on_no_change_stays_unplaced_beside_the_finding_and_is_one_pass_s() {
    let read = read_of(&reds(&gap("z.txt")), &set("b.txt"));
    let read = read.with(&vec![ride(Some(1), "review f1 scope")]);
    assert_eq!(read.verdict, Verdict::Unplaced);
    assert_eq!(read.one_pass, ["z.txt cover-run", "review f1 scope"]);
}

#[test]
fn a_finding_s_change_joins_the_candidates_of_a_gate_red_two_changes_touch() {
    let three = [set("a.txt").to_vec(), vec![change("T03", "c.txt")]].concat();
    let read = read_of(&reds(&gap("a.txt")), &three);
    let rides = vec![
        ride(Some(2), "review f1 scope"),
        ride(Some(1), "review f2 scope"),
    ];
    assert_eq!(
        read.with(&rides).verdict,
        Verdict::Candidates(vec![0, 1, 2])
    );
}

// The first pass's refusal is read at the attempt the fix-up is owed from, beside the gate's red.
#[test]
fn a_first_pass_s_refusal_beside_a_one_pass_red_is_read_at_that_attempt() {
    let row = "push-checks: an audit entry is owed";
    let text = refused(row) + &gap("a.txt");
    let read = read_of(&reds(&text), &set("b.txt"));
    let rows = vec![format!("first-pass {row}")];
    assert_eq!(read.refused, attribute::Refusal::Unnamed(rows));
    assert_eq!(after(2, &text, &read.refused), After::Refused);
    let named = "T01: tick: refused - its host's section carries no current CLEAR verdict";
    let read = read_of(&reds(&refused(named)), &set("b.txt"));
    let on = vec![(0, vec![named.to_owned()])];
    assert_eq!(read.refused, attribute::Refusal::Named(on));
}

// Asserts FOREIGN_RED_EJECTS_NOTHING.unrun_gate_is_no_red.
#[test]
fn a_gate_the_lock_or_the_disk_floor_refused_is_no_red() {
    let lock = "GATE REFUSED: a `make done` is already running in this clone (pid 1)";
    let floor = "REFUSED: 2.7 GB free on the build cache's disk, below the 15.0 GB floor";
    let none = attribute::Refusal::None;
    assert_eq!(after(1, lock, &none), After::Stopped(Stop::Lock(lock)));
    assert_eq!(after(1, floor, &none), After::Stopped(Stop::Floor(floor)));
    assert_eq!(after(1, "a red", &none), After::Red);
    assert_eq!(after(0, lock, &none), After::Red);
    // beside the review: read neither green nor red, so the attempt's landing gates afresh
    assert_eq!(marks(1, lock, false), ["dropped"]);
    assert_eq!(marks(1, floor, false), ["dropped"]);
    assert!(marks(0, lock, false).is_empty() && marks(1, "a red", false).is_empty());
}

#[test]
fn a_gate_beside_the_review_main_overtook_is_dropped_and_superseded() {
    assert_eq!(marks(-1, "", true), ["dropped", "superseded"]);
    assert_eq!(marks(0, "", true), ["dropped", "superseded"]);
}

#[test]
fn a_finding_is_placed_on_the_change_of_the_set_its_commit_names() {
    let on =
        |id: &str, c: &str| json!({"event": "finding", "batch": "lane-1", "id": id, "commit": c});
    let log = [on("f1", "c2"), on("f2", "gone")];
    let open = |ids: &[&str]| ids.iter().map(|i| ((*i).to_owned(), Class::Redo)).collect();
    let red = State::Red(open(&["f1", "f2", "f3"]));
    let want = vec![
        ride(Some(1), "review f1 redo"),
        ride(None, "review f2 redo"),
        ride(None, "review f3 redo"),
    ];
    assert_eq!(placements(&log, "lane-1", &red, &["c1", "c2"]), want);
    assert!(placements(&log, "lane-1", &State::Owed, &["c1"]).is_empty());
}

#[test]
fn a_red_review_s_units_go_out_by_change() {
    let r = Redden {
        n: 1,
        attempt: String::new(),
        units: Vec::new(),
        reds: Vec::new(),
        one_pass: Vec::new(),
        verdict: Verdict::Unplaced,
        review: vec![
            ride(Some(1), "review f2 scope"),
            ride(None, "review f3 scope"),
            ride(Some(0), "review f1 scope"),
            ride(Some(1), "review f4 redo"),
        ],
        own: Vec::new(),
        stray: Verdict::Unplaced,
        lint: Lint::default(),
    };
    let two = vec!["review f2 scope".to_owned(), "review f4 redo".to_owned()];
    let want = [(0, vec!["review f1 scope".to_owned()]), (1, two)];
    assert_eq!(first_out(&r), want);
}

// The gate beside a fix-up's check can be attempt `n` again, so its file is its own: the red gate's log, which the `fixup` line
// names, is never written over.
#[test]
fn the_gate_beside_a_fix_up_s_check_keeps_a_file_of_its_own() {
    let first = super::super::beside_name("lane-1", 1, None);
    let second = super::super::beside_name("lane-1", 1, Some("abcdef0123456789"));
    assert_ne!(first, second);
    assert!(second.contains("abcdef0123"), "{second}");
}

// Two changes wrote the file a first-pass row's line is in: the row blames the one that wrote it last (`blamed`), and the gate's
// own reds are still read against both.
#[test]
fn a_failing_line_under_a_red_review_blames_the_change_that_last_wrote_its_file() {
    let wrote = |files: &[&str]| Change {
        files: files.iter().map(|f| (*f).to_owned()).collect(),
        tasks: Vec::new(),
    };
    let both = [wrote(&["f/a.md"]), wrote(&["f/a.md"])];
    let last = [wrote(&[]), wrote(&["f/a.md"])];
    let red = reds(&refused("push-checks: f/a.md:2: found wrong"));
    let read = Read::of(&red, &both, &last, Vec::new());
    let on = |refused: &attribute::Refusal| match refused {
        attribute::Refusal::Named(named) => named.iter().map(|(i, _)| *i).collect(),
        _ => Vec::new(),
    };
    assert_eq!(on(&read.refused), [1]);
    assert_eq!(on(&read_of(&red, &both).refused), [0, 1]);
    assert_eq!(read.verdict, attribute::attribute(&red, &both));
}
