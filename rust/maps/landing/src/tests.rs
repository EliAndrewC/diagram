// The program's verbs, each asked as a landing asks it.

use karo_gate_core::ci::fixtures::scratch;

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
    let opening = "\"scripts/gates/karo-gate.sh project rust/maps/landing landing ";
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
        let usage = "usage: karo-maps-landing landing agent-copies|cohort|engine-files|work-budget-view|claims|claims-carry|claims-in-flight|claims-judged|claims-owed|claims-rekey|open-claims|follow-ups|roll-over|roll-over-alone|own-tree\n";
        assert_eq!((said.code, said.stderr.as_str()), (2, usage));
    }
    assert_eq!(dispatch(&[]).unwrap().code, 2);
}

// Would catch the text of a stale copy lost on its way to the runner, or two commits it cannot read taken for no stale copy.
// Asserts AGENT_SHARED_PROMPT_IN_FILE.copy_written_at_promotion.
#[test]
fn the_agent_copies_stale_at_a_commit_are_answered_with_their_text() {
    let mut first = Vec::new();
    for (agent, sources) in karo_maps_agent_sync::SYNC {
        let texts: Vec<_> = sources
            .iter()
            .map(|s| (*s, "rule one\n".to_owned()))
            .collect();
        first.push((
            *agent,
            karo_maps_agent_sync::render("The contract.\n", &texts),
        ));
        first.extend(texts);
    }
    let first: Vec<(&str, &str)> = first.iter().map(|(p, t)| (*p, t.as_str())).collect();
    let page = "map-data/interactive/modals/depiction.md";
    let (root, ids) = fixture::built("landing-copies", &[&first, &[(page, "rule two\n")]], 0);
    let said = |input: &str| ask(&root, &["landing", "agent-copies"], input.as_bytes());
    let got = said(&format!("{} {}\n", ids[0], ids[1]));
    let got: serde_json::Value = serde_json::from_str(&got.stdout).unwrap();
    assert_eq!(got["changed"], json!([page]));
    let files = got["files"].as_object().unwrap();
    assert_eq!(files.len(), 1);
    let text = files[".claude/agents/modal-depiction.md"].as_str().unwrap();
    assert!(text.contains("rule one") && text.contains("rule two"));
    let one = said(&ids[0]);
    assert_eq!(
        (one.code, one.stderr.as_str()),
        (1, "agent-copies: its input is no two commits\n")
    );
}
