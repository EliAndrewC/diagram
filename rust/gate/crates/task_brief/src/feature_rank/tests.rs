// `make feature-rank`: a feature ranked, listed and let go, with no file of the tree changed.

use karo_gate_core::ci::fixtures::git;

use super::cli_with;
use crate::told::layout_world;
use crate::world::common_of;

fn status(root: &std::path::Path) -> String {
    // HEAD beside it: a command that commits leaves the status clean
    git(root, &["rev-parse", "HEAD"]) + &git(root, &["status", "--porcelain"])
}

// Asserts BUILDER_SCHEDULING_POLICY.policy_record.
#[test]
fn a_feature_is_ranked_listed_and_let_go_and_git_sees_nothing() {
    let (_dir, root) = layout_world("feature-rank");
    let ask = |f: &str, form: &str, words: &str, clear: &str| {
        cli_with(&root, &|k: &str| {
            match k {
                "F" => f,
                "FORM" => form,
                "WORDS" => words,
                _ => clear,
            }
            .to_owned()
        })
    };
    let before = status(&root);
    let none = "feature-rank: no feature is ranked over the others\n";
    assert_eq!(ask("", "", "", "").stdout, none);
    let words = "the GM 2026-12-16: \"our primary focus\"";
    let set = ask("9001", "first", words, "");
    assert!(
        set.stdout
            .starts_with("feature-rank: 9001 first - nothing to commit\n"),
        "{}",
        set.stderr
    );
    assert!(set
        .stdout
        .contains("its request.md does not hold these words"));
    assert!(
        ask("9001", "all", "the GM's word", "")
            .stdout
            .lines()
            .count()
            == 1
    );
    let dir = karo_records::features::spec_dir::matching(&root, "9001").remove(0);
    let request = dir.join("request.md");
    let old = std::fs::read(&request).ok();
    std::fs::write(&request, "> be our\n> primary focus now\n").unwrap();
    assert_eq!(ask("9001", "first", words, "").stdout.lines().count(), 1);
    match old {
        Some(t) => std::fs::write(&request, t).unwrap(),
        None => std::fs::remove_file(&request).unwrap(),
    }
    let file = common_of(&root).join("pool-features.txt");
    let kept = std::fs::read_to_string(&file).unwrap();
    std::fs::write(&file, kept + "bad\n").unwrap();
    let listed = ask("", "", "", "").stdout;
    assert!(listed.contains("9001 first note=the GM"), "{listed}");
    assert!(listed.contains("left out"), "{listed}");
    assert!(ask("9001", "", "", "1")
        .stdout
        .contains("as every other feature again"));
    assert!(ask("9001", "", "", "1").stdout.contains("nothing changed"));
    for (f, form, words, why) in [
        ("9001", "bogus", words, "is no form"),
        ("9001", "first", "", "only they rank a feature"),
        ("8888", "first", words, "8888"),
    ] {
        let no = ask(f, form, words, "");
        assert!(no.code == 2 && no.stderr.contains(why), "{}", no.stderr);
    }
    assert_eq!(status(&root), before);
    let out = karo_gate_core::ci::fixtures::no_repo("feature-rank-out");
    assert_eq!(cli_with(&out, &|_: &str| String::new()).code, 2);
    assert_eq!(super::cli(&out).code, 2);
}
