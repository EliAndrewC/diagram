// A later round whose old-value search did not run, or named no criterion: the round goes out, and its dispatch says so.

use std::path::Path;

use karo_hooks::protocol::Answer;
use karo_os::tool::Said;

use super::tests::{plain, round_file, spec, world};
use super::{Ctx, Outcome};

// The search answering `said`.
fn searching(d: &Path, said: &Said) -> Ctx {
    let (code, out, err) = (said.code, said.out.clone(), said.err.clone());
    karo_os::testkit::launcher(&d.join("scripts/gates/karo-gate.sh"), move |_| Said {
        code,
        out: out.clone(),
        err: err.clone(),
    });
    Ctx {
        tree: d.to_path_buf(),
    }
}

// The notices of a dispatch, joined.
fn notices(o: &Outcome) -> String {
    o.answer
        .iter()
        .filter_map(|a| match a {
            Answer::Notice(text) => Some(text.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

// Catches a search that failed read as one that found nothing, by each way it fails: no binary built, no launcher started, its
// arguments refused, a failure with candidates half printed, and an answer that is no count.
#[test]
fn a_search_that_failed_is_said_in_the_dispatch() {
    // Asserts STALE_TERMS_SEARCHED.searched_before_sent.
    let long = format!("{}TAIL", "x".repeat(200));
    let cases = [
        ((75, "", "no binary"), "the gate is not built"),
        ((-1, "", ""), "the gate did not start or was killed"),
        (
            (2, "", "first\nstale-terms: usage\n\n"),
            "it ended with exit 2: stale-terms: usage)",
        ),
        ((1, "2\nhalf a list", ""), "it ended with exit 1)"),
        ((0, "no count", ""), "its answer could not be read"),
        ((0, "2\nno criteria counted", ""), "could not be read"),
        ((3, "", long.as_str()), "exit 3: xxx"),
    ];
    for ((code, out, err), why) in cases {
        let d = world("unsearched");
        spec("MODE 2 of specs/open/features/301-x", &d, &plain(&d));
        let (out, err) = (out.to_owned(), err.to_owned());
        let o = spec(
            "MODE 3 of specs/open/features/301-x",
            &d,
            &searching(&d, &Said { code, out, err }),
        );
        let told = notices(&o);
        assert_eq!(
            (o.event, o.rule.as_str()),
            ("rewrote", "mode-3-preamble-unsearched")
        );
        assert!(told.contains("NOT searched"), "{told}");
        assert!(told.contains(why), "{told}");
        assert!(told.contains("make stale-terms F=301 AGAINST=<") && !told.contains("TAIL"));
        assert!(o.detail.contains("unsearched: "), "{}", o.detail);
        assert_eq!(
            std::fs::read_to_string(round_file(&d, "301-x")).unwrap(),
            "2\n"
        );
    }
}

// Catches the notice said of a search that ran.
#[test]
fn a_clean_search_says_nothing() {
    // Asserts STALE_TERMS_SEARCHED.searched_before_sent.
    let d = world("searched");
    let c = plain(&d);
    spec("MODE 2 of specs/open/features/301-x", &d, &c);
    let o = spec("MODE 3 of specs/open/features/301-x", &d, &c);
    assert_eq!(o.rule, "mode-3-preamble");
    assert!(!notices(&o).contains("NOT searched"));
}

// Catches a full reading sent unsearched with nothing said of it.
#[test]
fn a_full_reading_that_was_not_searched_is_told_so() {
    // Asserts STALE_TERMS_SEARCHED.searched_before_sent.
    let d = world("unsearched-full");
    spec("MODE 2 of specs/open/features/301-x", &d, &plain(&d));
    let said = Said {
        code: 75,
        out: String::new(),
        err: String::new(),
    };
    let full =
        "MODE 2 of specs/open/features/301-x REVIEW_ROUND_OK=\"restructured, read it whole\"";
    let o = spec(full, &d, &searching(&d, &said));
    assert_eq!((o.event, o.rule.as_str()), ("escaped", "review-round-ok"));
    assert!(notices(&o).contains("NOT searched") && o.detail.contains("unsearched: "));
}

// Catches a round held for lines that hold a dropped word alone (62 refusals, 58 answered by the escape), and one let go with nothing said.
#[test]
fn dropped_words_alone_let_the_round_go_and_are_told() {
    // Asserts STALE_TERMS_SEARCHED.searched_before_sent.
    let d = world("told");
    let said = Said {
        code: 0,
        out: "3 0\nthe rendered lines".to_owned(),
        err: String::new(),
    };
    let c = searching(&d, &said);
    spec("MODE 2 of specs/open/features/301-x", &d, &c);
    let o = spec("MODE 3 of specs/open/features/301-x", &d, &c);
    assert_eq!(
        (o.event, o.rule.as_str()),
        ("rewrote", "mode-3-preamble-stale-told")
    );
    let told = notices(&o);
    assert!(told.contains("has 3 line(s) that may still carry an old value. The round goes out. List them: make stale-terms F=301 AGAINST=<"), "{told}");
    assert!(o.detail.contains("told: 3 candidate(s)"), "{}", o.detail);
}
