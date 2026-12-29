// The program's verbs, each asked through its command line.

use karo_gate_core::{ci::fixtures::no_repo, Reply};

fn ask(a: &[&str]) -> Reply {
    super::dispatch(&a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>()).unwrap()
}

// Catches a verb the list names that this program has no arm for, or sends to another's command, and a word of no verb not told the usage.
#[test]
fn every_verb_reaches_its_command_and_any_other_word_is_told_the_usage() {
    let _none = no_repo("maps-commands");
    let usage = "usage: karo-maps-commands record|";
    for verb in super::VERBS {
        let said = ask(&[verb, "--no-such-word"]);
        assert!(said.code != 0 && !said.stderr.starts_with(usage), "{verb}");
    }
    for words in [&[][..], &["claims"], &["--version"]] {
        let said = ask(words);
        assert!(said.code == 2 && said.stderr.starts_with(usage));
    }
    assert!(ask(&["record", "frob"]).stderr.contains("record canon"));
    assert_eq!(ask(&["impl-check"]).code, 2);
    assert_eq!(ask(&["tunables", "--bogus"]).code, 2);
    assert_eq!(ask(&["research-backlog", "--bogus"]).code, 2);
    assert!(ask(&["pool"]).stderr.starts_with("usage: pool index"));
}

// Catches a verb that the project's list leaves out, which the gate would then refuse, or gives other words than its own.
#[test]
fn the_project_s_list_has_each_verb_by_its_name() {
    let list = include_str!("../../../../.settings/project/commands.toml");
    for verb in super::VERBS {
        let line = format!(
            "\n{verb} = \"scripts/gates/karo-gate.sh project rust/maps/commands {verb}\"\n"
        );
        assert!(list.contains(&line), "{verb}");
    }
}

// Each page session tool refuses an empty command line, and the runner refuses a launch it cannot make.
#[test]
fn the_page_session_tools_are_subcommands() {
    let _none = no_repo("maps-commands");
    for verb in ["brief-load", "research-claims"] {
        assert_eq!(ask(&[verb]).code, 2, "{verb}");
    }
    assert_eq!(ask(&["page-session", "a", "b"]).code, 1);
}

// What the claims tools and the modal tools read, each judged by its push gate. The test stands here because the push's crate sits below
// the crates that own those paths.
#[test]
fn each_push_gate_judges_every_path_the_claims_and_modal_tools_read() {
    use karo_gate_cohort::push::{judged, judges};
    let covered = |gate: &str, path: &str| {
        let whole = std::path::Path::new(path);
        let file = whole.extension().is_some_and(|x| x == "json" || x == "md");
        let probe = match file {
            true => path.to_owned(),
            false => format!("{}/x", path.trim_end_matches('/')),
        };
        !judged(&judges(gate).unwrap().0, &[probe]).is_empty()
    };
    for p in super::claims::read_paths() {
        assert!(covered("claims", p), "{p}");
    }
    let modals = l7r_gate_record::record::modals::MODALS;
    assert!(covered("entry", modals));
}
