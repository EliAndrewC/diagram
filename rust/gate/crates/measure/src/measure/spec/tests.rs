// The command: each past measurement of the tools by its feature and name, and a failure's exit 1.

use super::cli;

fn words(w: &[&str]) -> Vec<String> {
    w.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn a_measurement_that_is_none_of_these_is_left_to_the_project() {
    let dir = crate::checks::scratch("spec-door");
    for asked in [&[][..], &["239"], &["239", "nope"], &["999", "change-size"]] {
        assert_eq!(cli(&words(asked), &dir, &dir), None);
    }
}

#[test]
fn a_raise_is_exit_one_with_its_words() {
    let dir = karo_gate_core::ci::fixtures::no_repo("spec-raise");
    let r = cli(&words(&["374", "open-rows"]), &dir, &dir).unwrap();
    assert_eq!((r.code, r.stdout.as_str()), (1, ""));
    assert!(r.stderr.starts_with("measure spec 374 open-rows: "));
    let every = [
        ("239", "change-size"),
        ("430", "full-reasons"),
        ("432", "triage-price"),
        ("449", "registered-guards"),
    ];
    for (f, n) in every {
        let r = cli(&words(&[f, n]), &dir, &dir).unwrap();
        assert!(r.code <= 1);
    }
}
