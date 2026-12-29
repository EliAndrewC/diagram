// `record record-owed --ruled-since <epoch>`: the units a page-session queue's own round-arbiter ACCEPT closed, answered at its end -
// a round's ruling closing its `<check>|q:<NNNN>` unit, an ask's closing each round trigger it names in full - and only a unit a
// dispatch of that check and question named in the queue before the ruling, its text unedited since.

use super::super::answers::{read_answer, store};
use super::run;
use crate::record::testkit::{edit_everything, held, PAGE};
use karo_gate_core::ci::fixtures::{commit_all, put};

const FEATURE: &str = "487-money";
// A ruling's time past every fixture commit: the last commit at or before it is HEAD.
const FUTURE: &str = "2099-01-01T00:00:00Z";

// The fixture's ruling rows - `specs/open/features/<feature>/arbiter.jsonl` - and the common directory's noted ones (`arbiter-ruled.jsonl`), each
// `(trigger, kind, ruling, asked, t)`, ruled at [`FUTURE`].
fn ruled(root: &std::path::Path, rows: &[(&str, &str, &str, &str, f64)]) {
    let (mut own, mut noted) = (String::new(), String::new());
    for (trigger, kind, ruling, asked, t) in rows {
        let unit = karo_check_rounds::checks::arbiter::unit_of(trigger);
        let row = serde_json::json!({"trigger": trigger, "kind": kind, "unit": unit, "ruling": ruling, "asked": asked, "utc": FUTURE});
        own.push_str(&row.to_string());
        own.push('\n');
        noted.push_str(
            &serde_json::json!({"trigger": trigger, "feature": FEATURE, "t": t}).to_string(),
        );
        noted.push('\n');
    }
    put(
        root,
        &format!("specs/open/features/{FEATURE}/arbiter.jsonl"),
        &own,
    );
    put(root, ".git/arbiter-ruled.jsonl", &noted);
}

// The dispatch log's rounds, each `(check, question, its owed slugs, t)`.
fn dispatched(root: &std::path::Path, rows: &[(&str, &str, &[&str], f64)]) {
    let mut d = serde_json::Map::new();
    for (i, (check, q, owed, t)) in rows.iter().enumerate() {
        let owed: Vec<String> = owed
            .iter()
            .map(|s| format!("{s} - new or changed"))
            .collect();
        d.insert(
            format!("toolu_{i}"),
            serde_json::json!({"check": check, "subjects": [format!("q:{q}")], "owed": owed, "t": t, "state": "answered"}),
        );
    }
    put(
        root,
        ".git/checks-open.json",
        &serde_json::json!({"dispatches": d}).to_string(),
    );
}

// Every owed unit's slug, as the listing gives them.
fn owed(root: &std::path::Path) -> Vec<String> {
    run(root, &["--unanswered", "--slugs"])
        .stdout
        .lines()
        .map(str::to_owned)
        .collect()
}

// Asserts RECORD_CHECKS_OWED_BY_WORDS.accepted_round_answers.
#[test]
fn a_queue_s_accepts_answer_the_units_their_rounds_read_and_no_other() {
    let root = held("owed-ruled");
    edit_everything(&root);
    commit_all(&root, "the queue's fixes");
    let before = owed(&root);
    let (format, quote, unread) = (
        "record-format:0094",
        "quote-check:0094#k",
        "quote-check:0094#n",
    );
    for slug in [format, quote, unread, "intro-check:0094"] {
        assert!(before.iter().any(|s| s == slug), "{slug}");
    }
    // each ruling closes the latest batch of its check before it. So quote-check:0094#n, read only in an earlier round (more than
    // ROUND_GAP_S before), stays owed, as do the source-reader units, which no round read. The translation-check dispatch came before
    // the queue began, so it is no round of the queue's
    dispatched(
        &root,
        &[
            ("record-format", "0094", &[format], 5000.0),
            ("quote-check", "0094", &[quote], 5000.0),
            ("quote-check", "0094", &[quote], 4800.0),
            ("quote-check", "0094", &[unread], 1500.0),
            ("intro-check", "0094", &["intro-check:0094"], 5000.0),
            ("translation-check", "0094", &[], 10.0),
        ],
    );
    ruled(
        &root,
        &[
            ("round:record-format|q:0094@3", "round", "accept", "", 2.0e9),
            // an ask naming a round trigger in full closes it, its own words the reason
            (
                "ask:487-cap",
                "ask",
                "accept",
                "do round:quote-check|q:0094@6 and round:source-reader|q:0094@6 close?",
                2.0e9,
            ),
            // a continue lets a round run: it closes nothing
            ("round:intro-check|q:0094@3", "round", "continue", "", 2.0e9),
            // a ruling before the queue began is not this queue's
            (
                "round:translation-check|q:0094@3",
                "round",
                "accept",
                "",
                1.0,
            ),
        ],
    );
    let out = run(&root, &["--ruled-since", "1000"]);
    assert_eq!(out.code, 0);
    let after = owed(&root);
    let closed = !after.iter().any(|s| s == format || s == quote);
    assert!(closed);
    for slug in [unread, "intro-check:0094"] {
        assert!(after.iter().any(|s| s == slug), "{slug}");
    }
    assert!(out.stdout.contains("quote-check:0094#n left owed under ask:487-cap - the ruled round, the latest dispatches of its check on its question before the ruling, did not read it"));
    assert!(after.iter().any(|s| s.starts_with("source-reader:0094")));
    let translation = |v: &[String]| v.iter().any(|s| s.starts_with("translation-check:0094"));
    assert_eq!(translation(&after), translation(&before));
    let s = store(&root);
    let result = read_answer(&s, format)["result"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(result.contains("round:record-format|q:0094@3"));
    assert!(out
        .stdout
        .contains("ruled: ask:487-cap answered quote-check:0094#k"));
    let logged = std::fs::read_dir(karo_records::records::log_dir(&root, "bypass-log"));
    assert!(logged.unwrap().next().is_some());
}

// Asserts RECORD_CHECKS_OWED_BY_WORDS.accepted_round_answers.
#[test]
fn a_unit_edited_since_its_ruling_stays_owed() {
    let root = held("owed-ruled-edited");
    edit_everything(&root);
    commit_all(&root, "the fixes the round read");
    dispatched(
        &root,
        &[("record-format", "0094", &["record-format:0094"], 1500.0)],
    );
    ruled(
        &root,
        &[("round:record-format|q:0094@3", "round", "accept", "", 2.0e9)],
    );
    // an edit after the ruling owes its checks again
    let page = std::fs::read_to_string(root.join(crate::record::testkit::PAGE)).unwrap();
    put(
        &root,
        crate::record::testkit::PAGE,
        &page.replace("reworded", "reworded again"),
    );
    let out = run(&root, &["--ruled-since", "1000"]);
    assert_eq!(out.code, 0);
    let said = "ruled: record-format:0094 left owed under round:record-format|q:0094@3 - its text was edited since the ruling\n";
    assert_eq!(out.stdout, said);
    assert!(owed(&root).iter().any(|s| s == "record-format:0094"));
    // a ruling no commit stands before leaves its units owed too
    ruled(
        &root,
        &[("round:record-format|q:0094@3", "round", "accept", "", 2.0e9)],
    );
    let own =
        std::fs::read_to_string(root.join("specs/open/features/487-money/arbiter.jsonl")).unwrap();
    put(
        &root,
        "specs/open/features/487-money/arbiter.jsonl",
        &own.replace(FUTURE, "1990-01-01T00:00:00Z"),
    );
    let out = run(&root, &["--ruled-since", "1000"]);
    assert!(out
        .stdout
        .contains("no commit stands at or before the ruling"));
}

// Asserts RECORD_CHECKS_OWED_BY_WORDS.accepted_round_answers.
#[test]
fn no_ruling_of_the_queue_answers_nothing() {
    let root = held("owed-ruled-none");
    let out = run(&root, &["--ruled-since", "1000"]);
    assert_eq!(
        (out.code, out.stdout.as_str()),
        (
            0,
            "ruled: no round-arbiter ACCEPT of this queue closes a record unit\n"
        )
    );
    assert_eq!(run(&root, &["--ruled-since", "soon"]).code, 2);
}

// The rulings of one commit work it out once, and the texts read for it are let go of (516 T02).
#[test]
fn a_ruling_s_commit_is_worked_out_once_and_its_texts_are_not_kept() {
    let root = held("owed-ruled-once");
    edit_everything(&root);
    commit_all(&root, "the queue's fixes");
    // a page edited since is read from its commit, which the count shows
    put(&root, PAGE, "edited since");
    let mut delta = crate::record::delta::Delta::new(&root);
    let mut stood = super::super::ruled::Stood::new();
    let mut ask = |delta: &mut crate::record::delta::Delta, utc: &str| {
        super::super::ruled::at_ruling(delta, &mut stood, utc)
            .unwrap()
            .map(std::collections::HashMap::len)
    };
    let units = ask(&mut delta, FUTURE);
    assert!(units.is_some_and(|n| n > 0), "{units:?}");
    let asked = delta.blobs_asked();
    assert_eq!(ask(&mut delta, FUTURE), units);
    assert_eq!(delta.blobs_asked(), asked, "worked out once");
    assert_eq!(ask(&mut delta, "1980-01-01T00:00:00Z"), None);
    let head = karo_gate_core::record::repo::git(&root, &["rev-parse", "HEAD"]);
    delta.texts(head.trim(), &[PAGE.to_owned()]);
    assert!(delta.blobs_asked() > asked, "its texts were let go of");
}

// A HEAD sharing no commit with `origin/main` has no merge base: each unit stood at the rev is fingerprinted against an empty record,
// so every one the rev holds is there.
#[test]
fn a_rev_with_no_merge_base_fingerprints_its_units_against_an_empty_record() {
    let root = held("owed-ruled-no-base");
    let git = |args: &[&str]| {
        karo_gate_core::record::repo::git(&root, args)
            .trim()
            .to_owned()
    };
    // `origin/main` a history of its own: the empty tree, committed with no parent
    let empty = git(&["hash-object", "-t", "tree", "-w", "/dev/null"]);
    let orphan = git(&["commit-tree", &empty, "-m", "a history of its own"]);
    git(&["update-ref", "refs/remotes/origin/main", &orphan]);
    let mut delta = crate::record::delta::Delta::new(&root);
    assert_eq!(delta.merge_base(), "");
    let at = super::super::fingerprints_at(&mut delta, "HEAD").unwrap();
    assert!(at.contains_key("record-format:0094"), "{at:?}");
}
