// A revert that stops where a later hand-in wrote beside the change in one decision's files, or in a page a tool writes: the two come
// apart by a rule, and the change alone is reverted.

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_process_checks::checks::process_idents::{refs_stand, regenerate_refs};

use super::super::alone::{alone, picked};
use super::super::{eject, one, Ejected};
use super::{World, NOW, STAGING};

const HISTORY: &str = "docs/process/HELD_RULE/history.md";
const IDENT: &str = "docs/process/HELD_RULE/ident.json";
const REFS: &str = "docs/process/HELD_RULE/refs.json";
const PAGE: &str = "docs/generated/make-targets.html";
const OLD: &str = "## The first (T1)\n\n- **Taken**: one.\n";
const C: &str = "\n## The change's (T2)\n\n- **Taken**: two.\n";
const L: &str = "\n## The later one's (T3)\n\n- **Taken**: three.\n";

// An `ident.json` with a look for each of `tasks`.
fn ident(tasks: &[&str]) -> String {
    let look =
        |t: &&str| format!("    {{\"kind\": \"looks\", \"task\": \"{t}\", \"rule\": \"held\"}}");
    let looks: Vec<String> = tasks.iter().map(look).collect();
    format!(
        "{{\n  \"label\": \"RULED\",\n  \"triggers\": [\n{}\n  ],\n  \"values\": []\n}}\n",
        looks.join(",\n")
    )
}

// A world with one decision.
fn world(tag: &str) -> World {
    let ident = ident(&["T1"]);
    World::new(
        tag,
        &[
            ("docs/process/HELD_RULE/CLAUDE.md", "the summary\n"),
            ("docs/process/HELD_RULE/why.md", "Why.\n"),
            (HISTORY, OLD),
            (IDENT, &ident),
        ],
    )
}

// `files` as a hand-in on `staging`'s tip, the decision's list written with them.
fn listed(w: &World, subject: &str, files: &[(&str, &str)]) -> String {
    git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
    for (rel, text) in files {
        put(&w.tree, rel, text);
    }
    git(&w.tree, &["add", "-A"]);
    regenerate_refs(&w.tree, &["HELD_RULE"]).unwrap();
    w.on_staging(subject, &[])
}

// The paths that the revert of `change` alone stops on at `staging`'s tip.
fn stops(w: &World, change: &str) -> Vec<String> {
    let tip = w.staging();
    git(&w.tree, &["checkout", "-q", "-f", "--detach", &tip]);
    let got = one(&w.tree, &tip, change, &[]).unwrap();
    git(&w.tree, &["revert", "--quit"]);
    git(&w.tree, &["reset", "-q", "--hard"]);
    got.err().unwrap_or_default()
}

// Two hand-ins each add a history entry, a look and a file naming one decision, as S2303 and S2307 did on 2026-12-28. Would catch the
// revert of the first stopping on any of the three files, by which the second was stacked and its own files refused the whole.
// Asserts RED_CHANGE_TAKEN_OFF_STAGING.come_apart_no_stop.
#[test]
fn a_change_is_reverted_alone_where_a_later_one_wrote_beside_it_in_one_decision() {
    let w = world("eject-apart");
    let looks = ident(&["T1", "T2"]);
    let files = [
        ("rust/c1.rs", "// PROCESS: HELD_RULE\n"),
        (HISTORY, &*[OLD, C].concat()),
        (IDENT, &looks),
    ];
    let c = listed(&w, "451 T2: c", &files);
    let looks = ident(&["T1", "T2", "T3"]);
    let files = [
        ("rust/c2.rs", "// PROCESS: HELD_RULE\n"),
        (HISTORY, &*[OLD, C, L].concat()),
        (IDENT, &looks),
    ];
    listed(&w, "451 T3: l", &files);
    let got = eject(&w.tree, NOW, &w.ejection(&c));
    let Ok(Ejected::Reverted { revert, with, .. }) = got else {
        panic!("reverted: {got:?}");
    };
    assert!(with.is_empty(), "{with:?}");
    assert_eq!(w.at(&revert, HISTORY).unwrap(), [OLD, L].concat());
    let left = w.at(&revert, IDENT).unwrap();
    assert!(left.contains("T3") && !left.contains("T2"), "{left}");
    git(&w.tree, &["checkout", "-q", "--detach", &revert]);
    let list = w.at(&revert, REFS).unwrap();
    assert!(refs_stand(&w.tree, "HELD_RULE"), "{list}");
    assert!(
        list.contains("rust/c2.rs") && !list.contains("rust/c1.rs"),
        "{list}"
    );
}

// What does not come apart still stops: a later hand-in that edited the change's entry, wrote on under it or added it again, or a
// change that edited an entry or added no whole one. Would catch a later hand-in's words lost, or left under the wrong entry.
// Asserts RED_CHANGE_TAKEN_OFF_STAGING.come_apart_no_stop.
#[test]
fn a_history_whose_entries_do_not_come_apart_still_stops() {
    let edited = C.replace("two", "two and a half");
    let first = OLD.replace("one", "none");
    let bullet = "- **Reopens**: never.\n";
    let cases = [
        ("edited", [OLD, C].concat(), [OLD, &edited, L].concat()),
        ("under", [OLD, C].concat(), [OLD, C, bullet, L].concat()),
        ("twice", [OLD, C].concat(), [OLD, C, L, C].concat()),
        ("old", first.clone(), [&*first, L].concat()),
        ("bullet", [OLD, bullet].concat(), [OLD, bullet, L].concat()),
    ];
    for (tag, change, later) in cases {
        let w = world(&format!("eject-apart-{tag}"));
        let c = w.on_staging("451 T2: c", &[(HISTORY, &change)]);
        w.on_staging("451 T3: l", &[(HISTORY, &later)]);
        assert_eq!(stops(&w, &c), [HISTORY], "{tag}");
    }
}

// One look that both hand-ins wrote, differently, is a choice between them. Would catch either's figures lost.
// Asserts RED_CHANGE_TAKEN_OFF_STAGING.come_apart_no_stop.
#[test]
fn a_look_or_a_line_of_the_ident_json_both_changed_still_stops() {
    let base = ident(&["T1"]);
    for (tag, was, is) in [("look", "}", ", \"at\": 0}"), ("line", "RULED", "MEASURED")] {
        let w = world(&format!("eject-apart-ident-{tag}"));
        let changed = base.replacen(was, is, 1);
        let c = w.on_staging("451 T2: c", &[(IDENT, &changed)]);
        let later = changed.replace("0}", "1}").replace("MEASURED", "GUESS");
        w.on_staging("451 T3: l", &[(IDENT, &later)]);
        assert_eq!(stops(&w, &c), [IDENT], "{tag}");
    }
}

// The list of a decision that the change itself made stops the revert, where a later hand-in names that decision. Would catch the
// decision taken away from under the hand-in that rests on it.
// Asserts RED_CHANGE_TAKEN_OFF_STAGING.come_apart_no_stop.
#[test]
fn the_list_of_a_decision_the_revert_takes_away_still_stops() {
    let w = World::new("eject-apart-made", &[("rust/a.rs", "fn a() {}\n")]);
    let files = [
        ("docs/process/HELD_RULE/CLAUDE.md", "the summary\n"),
        ("docs/process/HELD_RULE/why.md", "Why.\n"),
    ];
    let c = listed(&w, "451 T2: c", &files);
    listed(&w, "451 T3: l", &[("rust/l.rs", "// PROCESS: HELD_RULE\n")]);
    assert_eq!(stops(&w, &c), [REFS]);
}

// A Makefile of the targets `names`, each a block of its own.
fn makefile(names: &[&str]) -> String {
    let block = |n: &&str| {
        format!("# {n}'s own comment\n.PHONY: {n}\n{n}:  ## [project] does {n}\n\t@true\n\n")
    };
    names.iter().map(block).collect()
}

// Two hand-ins that each add a target meet on the generated page alone, which is written again from the Makefile the revert leaves.
// Would catch a page that stops the revert (check-4182, check-4263), and one left with the change's target.
// Asserts RED_CHANGE_TAKEN_OFF_STAGING.come_apart_no_stop.
#[test]
fn a_generated_page_is_written_again_and_stops_no_revert() {
    let w = World::new(
        "eject-apart-page",
        &[("Makefile", &makefile(&["mid", "other"])), (PAGE, "one\n")],
    );
    let with_c = makefile(&["mid", "other", "changed"]);
    let c = w.on_staging("451 T2: c", &[("Makefile", &with_c), (PAGE, "two\n")]);
    let both = makefile(&["later", "mid", "other", "changed"]);
    w.on_staging("451 T3: l", &[("Makefile", &both), (PAGE, "three\n")]);
    let got = eject(&w.tree, NOW, &w.ejection(&c));
    let Ok(Ejected::Reverted { revert, with, .. }) = got else {
        panic!("reverted: {got:?}");
    };
    assert!(with.is_empty(), "{with:?}");
    let page = w.at(&revert, PAGE).unwrap();
    assert!(
        page.contains("does later") && !page.contains("does changed"),
        "{page}"
    );
}

// Beside a stop of another file the page is as the tip has it and no stop of its own; with no Makefile to write it from it is one.
// Asserts RED_CHANGE_TAKEN_OFF_STAGING.come_apart_no_stop.
#[test]
fn a_page_beside_another_stop_waits_and_one_that_cannot_be_written_stops() {
    let w = World::new(
        "eject-apart-page-stops",
        &[("rust/a.rs", "1\n"), (PAGE, "one\n")],
    );
    let c = w.on_staging("451 T2: c", &[("rust/a.rs", "2\n"), (PAGE, "two\n")]);
    w.on_staging("451 T3: l", &[(PAGE, "three\n")]);
    assert_eq!(stops(&w, &c), [PAGE]);
    w.on_staging("451 T4: m", &[("rust/a.rs", "3\n")]);
    assert_eq!(stops(&w, &c), ["rust/a.rs"]);
}

// A caller that ejects nothing takes a change out by the same rules, its record left or taken with it, and a revert or a pick that stops
// leaves what stood uncommitted. Would catch an earlier revert lost from a bisection's prefix.
// Asserts RED_CHANGE_TAKEN_OFF_STAGING.come_apart_no_stop.
#[test]
fn a_change_taken_out_alone_keeps_what_stood_uncommitted() {
    const SPEC: &str = "specs/open/features/451-x/notes.md";
    let w = world("eject-alone");
    let files = [
        ("rust/c1.rs", "// PROCESS: HELD_RULE\n"),
        (SPEC, "a note\n"),
    ];
    let c = listed(&w, "451 T2: c", &files);
    let d = w.on_staging("451 T4: d", &[("rust/d.rs", "1\n")]);
    listed(
        &w,
        "451 T3: l",
        &[
            ("rust/c2.rs", "// PROCESS: HELD_RULE\n"),
            ("rust/d.rs", "2\n"),
        ],
    );
    for record in [true, false] {
        git(&w.tree, &["checkout", "-q", "-f", "--detach", STAGING]);
        put(&w.tree, "rust/before.rs", "stands\n");
        git(&w.tree, &["add", "-A"]);
        assert_eq!(alone(&w.tree, &c, record), Ok(true));
        assert_eq!(w.tree.join(SPEC).exists(), record);
        assert!(!w.tree.join("rust/c1.rs").exists() && refs_stand(&w.tree, "HELD_RULE"));
        let stood = git(&w.tree, &["write-tree"]);
        assert_eq!(alone(&w.tree, &d, record), Ok(false));
        assert_eq!(picked(&w.tree, &d), Ok(false));
        assert_eq!(git(&w.tree, &["write-tree"]), stood);
        assert!(w.tree.join("rust/before.rs").exists());
        git(&w.tree, &["reset", "-q", "--hard"]);
    }
}
