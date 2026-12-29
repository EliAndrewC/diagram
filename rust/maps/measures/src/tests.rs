// The command line: each report reached by its name, and a form that writes the budgets refused outside make.

use karo_gate_core::ci::fixtures::no_repo;
use karo_gate_core::via_make::Procs;

use super::{cli, refused, run, REPORTS};

fn words(w: &[&str]) -> Vec<String> {
    w.iter().map(|s| (*s).to_owned()).collect()
}

// A process table with nothing in it: no make above.
struct Alone;

impl Procs for Alone {
    fn ancestry(&self) -> Vec<u32> {
        Vec::new()
    }

    fn comm(&self, _: u32) -> String {
        String::new()
    }

    fn cwd(&self, _: u32) -> String {
        String::new()
    }

    fn cmdline(&self, _: u32) -> Vec<String> {
        Vec::new()
    }
}

// Catches a report the list names that the program does not know.
#[test]
fn every_report_named_is_answered_and_no_other() {
    let dir = no_repo("maps-measures-door");
    let unknown = cli(&words(&["nonsense"]), &dir, &dir);
    assert_eq!(unknown.code, 2);
    assert!(unknown
        .stderr
        .starts_with("usage: karo-maps-measures work-budget | "));
    for name in REPORTS
        .iter()
        .chain(&["work-budget-bundle", "budget-change"])
    {
        let said = cli(&words(&[name, "--no-such-word"]), &dir, &dir);
        assert_ne!(said.stderr, unknown.stderr, "{name}");
    }
    assert_eq!(run(&[]).code, 2);
}

// Catches a report that lost its line in the project's list, which `measure` would then answer with its usage.
#[test]
fn the_projects_list_names_each_report_and_starts_this_program() {
    let top = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let listed = karo_project::listed::read(&top, karo_project::listed::MEASURES).unwrap();
    let mut names: Vec<(String, String)> =
        listed.into_iter().map(|l| (l.name, l.command)).collect();
    names.sort();
    let mut want: Vec<(String, String)> = REPORTS
        .iter()
        .map(|r| {
            let line = format!("scripts/gates/karo-gate.sh project rust/maps/measures {r}");
            ((*r).to_owned(), line)
        })
        .collect();
    want.sort();
    assert_eq!(names, want);
}

// Asserts EVERYTHING_RUNS_THROUGH_MAKE.run_under_make.
#[test]
fn a_form_that_writes_the_budgets_asks_for_make() {
    let here = std::path::Path::new("/nowhere");
    let no = refused(&words(&["budget-change", "set", "x"]), &Alone, here).unwrap();
    assert_eq!(no.code, 2);
    assert!(no.stderr.contains("make budget-set"));
    for other in [
        &["budget-change"][..],
        &["budget-change", "x"],
        &["work-budget", "set"],
    ] {
        assert_eq!(refused(&words(other), &Alone, here), None);
    }
}

// Catches a run that cannot be read taken as a stage with no modules, by which nothing would be held.
#[test]
fn a_stages_modules_are_printed_a_line_each() {
    let dir = no_repo("maps-measures-stages");
    let none = cli(&words(&["stage-sources", "x"]), &dir, &dir);
    assert_eq!((none.code, none.stdout.as_str()), (0, ""));
    karo_gate_core::ci::fixtures::put(&dir, ".tooling/logs/work-budget/x.json", "{bad");
    let bad = cli(&words(&["stage-sources", "x"]), &dir, &dir);
    assert_eq!(bad.code, 1);
    assert!(bad.stderr.starts_with("stage-sources: "));
}

// Catches a recipe whose verb ran into the word beside it (`budget-changeset`), which the program would answer with its usage.
#[test]
fn each_recipe_of_the_budgets_names_a_verb_whole() {
    let top = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let text = std::fs::read_to_string(top.join("scripts/make/budgets.mk")).unwrap();
    let asked: Vec<Vec<&str>> = text
        .split("project rust/maps/measures")
        .skip(1)
        .map(|r| r.split(' ').take(3).collect())
        .collect();
    let verbs = ["set", "sheets", "change", "accept", "program"];
    let mut want = vec![vec!["", "work-budget-bundle", "\"$(MODE)\""]];
    want.extend(verbs.map(|v| vec!["", "budget-change", v]));
    assert_eq!(asked, want);
}

// Catches a frozen exhibit of the same name taken for the live map, and a map that is not there answered as a failure.
#[test]
fn a_maps_folder_is_its_live_one_or_nothing() {
    let dir = no_repo("maps-measures-folder");
    for folder in ["hamlets/x", "legacy/y"] {
        let name = &folder[folder.len() - 1..];
        let file = format!("pool/{folder}/{name}.spec.json");
        karo_gate_core::ci::fixtures::put(&dir, &file, "{}\n");
    }
    let at = dir.display().to_string();
    let ask = |name: &str| {
        let said = cli(&words(&["map-folder", &at, name]), &dir, &dir);
        (said.code, said.stdout)
    };
    assert_eq!(ask("x"), (0, "pool/hamlets/x\n".to_owned()));
    assert_eq!(ask("y"), (0, String::new()));
    assert_eq!(ask("z"), (0, String::new()));
    assert_eq!(cli(&words(&["map-folder", &at]), &dir, &dir).code, 2);
}
