// The program's verbs, each asked as a landing asks it.

use l7r_gate_core::ci::fixtures::scratch;

use super::*;

pub fn ask(root: &Path, words: &[&str], mut input: &[u8]) -> Reply {
    let words: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
    run(root, &words, &mut input)
}

// Would catch a line of the project's list that names a verb the program does not answer, or a verb no line lists.
// Asserts MAP_DECISIONS_MARKED_APART.marked_stay_behind.
#[test]
fn the_projects_list_names_every_verb_and_no_other() {
    let list = include_str!("../../../../.settings/project/landing.toml");
    let opening = "\"scripts/gates/l7r-gate.sh project rust/maps/landing landing ";
    let lines = list.lines().filter(|l| !l.starts_with('#'));
    let lines = lines.filter_map(|l| l.split_once(" = "));
    let listed = lines.map(|(name, command)| {
        assert_eq!(command, format!("{opening}{name}\""));
        name
    });
    assert_eq!(listed.collect::<Vec<_>>(), VERBS);
}

// Would catch an engine file of a landing passed over, or a file of the tools taken for one of the engine's inputs.
#[test]
fn the_engine_s_files_among_the_changed_are_named() {
    let root = scratch("landing-engine");
    let changed = "docs/a.md\npool/hamlets/a/a.json\npool/legacy/b.json\nrust/phases/src/lib.rs\n";
    let said = ask(&root, &["landing", "engine-files"], changed.as_bytes());
    let engine = "pool/hamlets/a/a.json\nrust/phases/src/lib.rs";
    assert_eq!((said.code, said.stdout.as_str()), (0, engine));
    for verb in ["engine-files", "claims-rekey"] {
        let broken = ask(&root, &["landing", verb], b"\xff");
        assert!(broken.code == 1 && broken.stderr.starts_with("its input cannot be read"));
    }
}

#[test]
fn the_cohort_and_the_budget_answer_and_no_other_word() {
    let root = scratch("landing-verbs");
    assert_eq!(ask(&root, &["landing", "cohort", "nope"], b"").code, 2);
    let claims = ask(&root, &["landing", "claims", "nope"], b"");
    assert_eq!(claims.code, 2);
    let view = ask(&root, &["landing", "work-budget-view"], b"");
    assert!(view.stdout.starts_with("work budget: no standing record"));
    for words in [&[][..], &["landing"], &["landing", "nope"], &["cohort"]] {
        let said = ask(&root, words, b"");
        let usage = "usage: l7r-maps-landing landing cohort|engine-files|work-budget-view|claims|claims-carry|claims-in-flight|claims-judged|claims-owed|claims-rekey|open-claims|follow-ups|roll-over|roll-over-alone\n";
        assert_eq!((said.code, said.stderr.as_str()), (2, usage));
    }
    assert_eq!(dispatch(&[]).unwrap().code, 2);
}
