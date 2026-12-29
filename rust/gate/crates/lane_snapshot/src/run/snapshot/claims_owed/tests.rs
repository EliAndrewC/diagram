// A change still owing a claims check, held before the gate.

use std::cell::{Cell, RefCell};

use karo_os::tempdir::TempDir;

use super::*;

const LANDUSE: &str = "rust/phases/src/field/landuse.rs";
const CREEKS: &str = "rust/phases/src/field/polder/creeks.rs";
// a real question page's path, so the repository's pointer check finds it (the test reads no page)
const PAGE: &str =
    "research/questions/0018-dike-ponds-fish-ponds-ringed-by-mulberry-dikes-sangji-yutang.html";
const OFF: &str = "rust/phases/src/field/landuse.rs::off_the_water#the channels' index";
const NARROW: &str =
    "rust/phases/src/field/polder/creeks.rs::Lattice.narrowest#the corridors measured";

fn change(feature: &str, tasks: &[&str]) -> HandIn {
    HandIn {
        feature: feature.to_owned(),
        tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
        commit: format!("c-{feature}-{}", tasks.join("-")),
        at: String::new(),
        repair_of: None,
        build_half: false,
    }
}

fn owed(key: &str, why: &str, by: &[&str]) -> Owed {
    Owed {
        key: key.to_owned(),
        why: why.to_owned(),
        by: by.iter().map(|f| (*f).to_owned()).collect(),
    }
}

// Each change's files by its feature; `due` the claims owed; `flight` the claims the checks in flight judge. The held indexes and
// rows, and the files the one owed reading was asked of.
fn hold(todo: &[&HandIn], due: &[Owed], flight: &[&str]) -> (Vec<(usize, String)>, Vec<String>) {
    let asked = RefCell::new(Vec::new());
    let readings = Cell::new(0);
    let files = |h: &HandIn| match h.feature.as_str() {
        "496" => vec![LANDUSE.to_owned(), CREEKS.to_owned()],
        "494" => vec![
            "rust/gate/crates/lane/src/x.rs".to_owned(),
            LANDUSE.to_owned(),
        ],
        "498" => vec![PAGE.to_owned()],
        _ => vec!["specs/open/features/497-x/tasks.md".to_owned()],
    };
    let owed_of = |f: &[String]| {
        readings.set(readings.get() + 1);
        asked.borrow_mut().extend(f.iter().cloned());
        due.to_vec()
    };
    let in_flight = |_: &Path| flight.iter().map(|s| (*s).to_owned()).collect();
    let got = held_by(
        todo,
        &Reads {
            files: &files,
            owed: &owed_of,
            tree: Path::new("/nowhere"),
            in_flight: &in_flight,
        },
    );
    assert_eq!(readings.get(), 1, "the owed claims are read once a batch");
    (got, asked.into_inner())
}

// Two owed claims hold their change out before the gate, its row naming them and the task. The change beside it with no claim of
// its own is not held. The owed reading is asked once, of every change's files, each once.
// Asserts CLAIMS_REFUSAL_ROUTED_EARLY.owing_change_held_out.
#[test]
fn a_change_whose_claims_are_owed_is_held_before_the_gate() {
    let t12 = change("496", &["T12"]);
    let doc = change("497", &["T14"]);
    let due = [
        owed(OFF, "code changed", &[LANDUSE]),
        owed(NARROW, "code changed", &[CREEKS]),
    ];
    let (held, asked) = hold(&[&doc, &t12], &due, &[]);
    assert_eq!(held.len(), 1, "{held:?}");
    assert_eq!(held[0].0, 1);
    let row = &held[0].1;
    let want = format!("496 T12: held before the gate - 2 claim(s) it changed owe a check that no check in flight judges: owed (code changed): {OFF} | owed (code changed): {NARROW} (497 T59)");
    assert_eq!(row, &want);
    let all = vec![
        LANDUSE.to_owned(),
        CREEKS.to_owned(),
        "specs/open/features/497-x/tasks.md".to_owned(),
    ];
    assert_eq!(asked, all);
}

// Two changes holding the same owed claim's file are both held, and a change that edited a page an owed claim reads is held too; a
// change none bears on is not.
// Asserts CLAIMS_REFUSAL_ROUTED_EARLY.owing_change_held_out.
#[test]
fn every_change_an_owed_claim_bears_on_is_held_by_its_file_or_its_page() {
    let t12 = change("496", &["T12"]);
    let t64 = change("494", &["T64", "T93"]);
    let page = change("498", &["T03"]);
    let doc = change("497", &["T14"]);
    let due = [owed(OFF, "rests changed", &[LANDUSE, PAGE])];
    let (held, _) = hold(&[&t12, &t64, &page, &doc], &due, &[]);
    let at: Vec<usize> = held.iter().map(|(i, _)| *i).collect();
    assert_eq!(at, vec![0, 1, 2]);
    let second = &held[1].1;
    let named = second.starts_with("494 T64 T93: held before the gate - 1 claim(s)");
    assert!(named, "{second}");
    assert!(hold(&[&t12], &[], &[]).0.is_empty());
}

// A claim a check in flight judges does not hold (the gate waits for that check); one no check in flight judges still does, though
// another check is in flight.
// Asserts CLAIMS_REFUSAL_ROUTED_EARLY.owing_change_held_out.
#[test]
fn only_a_claim_no_check_in_flight_judges_holds() {
    let t12 = change("496", &["T12"]);
    let due = [
        owed(OFF, "code changed", &[LANDUSE]),
        owed(NARROW, "code changed", &[CREEKS]),
    ];
    let (held, _) = hold(&[&t12], &due, &[OFF]);
    assert_eq!(held.len(), 1);
    let row = &held[0].1;
    let one = row.contains("1 claim(s)") && row.contains(NARROW);
    assert!(one, "{row}");
    assert!(!row.contains(OFF), "{row}");
    assert!(hold(&[&t12], &due, &[OFF, NARROW]).0.is_empty());
}

// A row names the first three owed claims and counts the rest.
#[test]
fn a_row_names_three_claims_and_counts_the_rest() {
    let t12 = change("496", &["T12"]);
    let due: Vec<Owed> = (0..5)
        .map(|n| owed(&format!("{LANDUSE}::f{n}#c"), "triage", &[LANDUSE]))
        .collect();
    let refs: Vec<&Owed> = due.iter().collect();
    let said = row(&t12, &refs);
    assert!(said.contains("5 claim(s)"), "{said}");
    assert!(said.contains("::f2#c and 2 more (497 T59)"), "{said}");
    assert!(!said.contains("::f3#c"), "{said}");
}

// The candidate's own reading: a change's files from its commit, and a tree with no engine owing nothing, holds nothing.
#[test]
fn a_candidate_with_no_engine_holds_nothing() {
    use karo_gate_core::ci::fixtures::{commit, git};
    let dir = karo_gate_task_tree::told::dir("lane-claims-owed");
    let t = &dir.join("tree");
    std::fs::create_dir_all(t).unwrap();
    git(t, &["init", "-q", "-b", "main"]);
    commit(t, "rust/gate/x.rs", "pub fn x() {}\n");
    let mut h = change("496", &["T12"]);
    h.commit = git(t, &["rev-parse", "HEAD"]);
    assert!(held(t, &[&h]).is_empty());
}

// The project's list answers what is owed and what the checks in flight judge. Catches a change let through because its claims were asked
// in another form than the list's, and one held for a claim a check judges; an answer that fails or does not read holds nothing.
// Asserts CLAIMS_REFUSAL_ROUTED_EARLY.owing_change_held_out.
#[test]
fn the_project_s_list_says_what_is_owed_and_what_is_judged() {
    use karo_gate_core::ci::fixtures::{commit, git};
    let dir = karo_gate_task_tree::told::dir("lane-claims-listed");
    let t = &dir.join("tree");
    std::fs::create_dir_all(t).unwrap();
    git(t, &["init", "-q", "-b", "main"]);
    let list = "claims-owed = \"sh owed.sh\"\nclaims-judged = \"sh judged.sh\"\n";
    commit(t, ".settings/project/landing.toml", list);
    commit(t, LANDUSE, "pub fn x() {}\n");
    let mut h = change("496", &["T12"]);
    h.commit = git(t, &["rev-parse", "HEAD"]);
    let asked = |script: &str, judged: &str| {
        std::fs::write(t.join("owed.sh"), script).unwrap();
        std::fs::write(t.join("judged"), judged).unwrap();
        std::fs::write(t.join("judged.sh"), "cat judged\n").unwrap();
        held(t, &[&h])
    };
    // the answer names the files it was given
    let row = format!("[{{\"key\": \"{OFF}\", \"why\": \"new\", \"by\": [\"BY\"]}}]\n");
    std::fs::write(t.join("row"), row).unwrap();
    let row = "read -r by\nsed \"s|BY|$by|\" row\n";
    let got = asked(row, "");
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].1.contains(&format!("owed (new): {OFF}")), "{got:?}");
    assert!(asked(row, &format!("{OFF}\n")).is_empty());
    assert!(asked("echo none\n", "").is_empty());
    assert!(asked("exit 1\n", "").is_empty());
}
