// Each command reached by its word.

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

// Catches a command sent to another's code, and one of the record's own verbs taken from it.
#[test]
fn each_word_reaches_its_own_command() {
    for (verb, says) in [
        ("found", "usage: karo-gate record found"),
        ("stale-terms", "stale-terms: name the feature"),
        (
            "stale-dirs",
            "stale-terms: usage: karo-gate record stale-dirs",
        ),
    ] {
        assert!(super::asked(&words(&[verb])), "{verb}");
        let r = super::cli(&words(&[verb]));
        assert_eq!(r.code, 2, "{verb}");
        assert!(r.stderr.starts_with(says), "{}", r.stderr);
    }
    assert!(!super::asked(&words(&["canon"])));
    assert!(!super::asked(&[]));
}

#[test]
fn a_coordination_file_is_asked_for_from_the_process() {
    let ask = |a: &[&str]| super::coord_cli(&words(a));
    assert_eq!(ask(&["lines", "/no/such/file", "x"]).code, 2);
    // `make append`'s LINE read from the environment, which a test run does not set
    assert!(ask(&["append", "/no/such/x.md"])
        .stderr
        .starts_with("make append: LINE="));
}
