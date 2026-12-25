// A verb is told from a landing by the table that runs it, the count of its words among the table's rules.

use super::is_verb;

fn words(w: &[&str]) -> Vec<String> {
    w.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn a_verb_is_told_from_a_landing() {
    for verb in [
        &["--unfinished"][..],
        &["--carry", "x"],
        &["--hand-in", "a"],
        &["--merge-union"],
        &["--merge-tasks"],
        &["--merge-plan"],
        &["--merge-keyed"],
        &["--pull-stubs", "x"],
        &["--merge-archive"],
        &["--tiers-init"],
        &["--file-staged"],
        &["--file-pages"],
        &["--tick"],
        &["--file-onto-staging", "x"],
        &["--file-beside", "x"],
        &["--take-main"],
        &["--keep", "a", "b"],
    ] {
        assert!(is_verb(&words(verb)), "{verb:?}");
    }
    for landing in [
        &[][..],
        &["--stop"],
        &["--unfinished", "a", "b"],
        &["--pull-stubs"],
        &["--tiers-init", "x"],
        &["--keep", "a"],
        &["451"],
    ] {
        assert!(!is_verb(&words(landing)), "{landing:?}");
    }
}
