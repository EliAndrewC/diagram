//! The tier review's findings log (feature 464 T06): the red-first case - a batch of three hand-ins, one finding of each of two
//! classes - recorded, red until the fix-up answers it, and counted a class at a time; and the replies refused.

use l7r_gate_core::ci::fixtures::scratch;

use super::{counts, figures, fixed, parse, read, record, state, Change, Class, Count, State};

fn three() -> Vec<Change> {
    ["aaa111", "bbb222", "ccc333"]
        .iter()
        .zip(["T01", "T02", "T03"])
        .map(|(c, t)| Change {
            commit: (*c).to_owned(),
            feature: "464".to_owned(),
            tasks: vec![t.to_owned()],
        })
        .collect()
}

const REPLY: &str = "The three lists read.\n\
FINDING aaa | edge | dependent: no | occurred: no | an empty batch is not reviewed\n\
FINDING bbb222 | interface | dependent: yes | occurred: yes | the run line's red renamed\n\
VERDICT: FINDINGS\n";

#[test]
fn a_batch_of_three_hand_ins_with_a_finding_of_each_of_two_classes_is_red_until_the_fix_up_answers_both(
) {
    let dir = scratch("tier-review-three");
    let common = dir.path();
    let changes = three();
    assert_eq!(state(&read(common), "464-1"), State::Owed);
    let ids = record(common, "2026-11-29T01:00:00Z", "464-1", &changes, REPLY).unwrap();
    assert_eq!(ids, ["f1", "f2"]);
    let log = read(common);
    assert_eq!(log[0]["commit"], "aaa111");
    assert_eq!(log[0]["tasks"], serde_json::json!(["T01"]));
    assert_eq!(log[1]["class"], "interface");
    assert_eq!(log[1]["dependent"], true);
    assert_eq!(log[2]["event"], "reviewed");
    assert_eq!(
        log[2]["changes"],
        serde_json::json!(["aaa111", "bbb222", "ccc333"])
    );
    let red = state(&log, "464-1");
    assert_eq!(
        red,
        State::Red(vec![
            ("f1".to_owned(), Class::Edge),
            ("f2".to_owned(), Class::Interface)
        ])
    );
    assert_eq!(red.units(), ["review f1 edge", "review f2 interface"]);
    assert!(State::Green.units().is_empty());
    // another batch's review is its own, and its ids count on
    assert_eq!(
        record(common, "t", "464-2", &changes, "VERDICT: CLEAR\n").unwrap(),
        Vec::<String>::new()
    );
    assert_eq!(state(&read(common), "464-2"), State::Green);
    assert_eq!(fixed(common, "t", "464-1", "fff999").unwrap(), ["f1", "f2"]);
    assert_eq!(state(&read(common), "464-1"), State::Green);
    assert!(fixed(common, "t", "464-1", "fff999")
        .unwrap_err()
        .contains("no finding open"));
    let (by, reviewed) = counts(&read(common));
    assert_eq!(reviewed, 2);
    assert_eq!(
        by[&Class::Edge],
        Count {
            findings: 1,
            dependent: 0,
            occurred: 0
        }
    );
    assert_eq!(
        by[&Class::Interface],
        Count {
            findings: 1,
            dependent: 1,
            occurred: 1
        }
    );
    assert_eq!(by[&Class::Prose], Count::default());
    let table = figures(&read(common));
    assert!(table.contains("over 2 batch review(s)"), "{table}");
    assert!(table
        .contains("  interface         1          1         1  an interface others use changed"));
    assert_eq!(table.lines().count(), 7, "{table}");
    let next = record(
        common,
        "t",
        "464-3",
        &changes,
        "FINDING ccc | prose | dependent: no | occurred: no | x\nVERDICT: FINDINGS\n",
    );
    assert_eq!(next.unwrap(), ["f3"]);
}

#[test]
fn a_reply_that_does_not_classify_each_finding_is_refused_line_by_line() {
    let changes = three();
    let said = parse(
        "FINDING zzz | edge | dependent: no | occurred: no | x\n\
         FINDING aaa | big | dependent: no | occurred: no | x\n\
         FINDING bbb | edge | dependent: maybe | occurred: no | x\n\
         FINDING ccc | edge | dependent: no | occurred | x\n\
         FINDING ccc | edge\n\
         VERDICT: FINDINGS\n",
        &changes,
    )
    .unwrap_err();
    for wrong in [
        "`zzz` names no one change",
        "`big` is no class",
        "`dependent: maybe`",
        "`occurred` is not",
        "not five fields",
    ] {
        assert!(said.contains(wrong), "{wrong}: {said}");
    }
    assert!(said.contains("the class one of edge, redo, interface, scope, prose"));
    assert!(parse("all fine\n", &changes)
        .unwrap_err()
        .contains("no `VERDICT: CLEAR`"));
    assert!(parse("VERDICT: maybe\n", &changes)
        .unwrap_err()
        .contains("neither CLEAR nor FINDINGS"));
    assert!(parse("VERDICT: FINDINGS\n", &changes)
        .unwrap_err()
        .contains("with no `FINDING "));
    let clear = parse(
        "FINDING aaa | scope | dependent: no | occurred: no | x\nVERDICT: CLEAR\n",
        &changes,
    );
    assert!(clear.unwrap_err().contains("CLEAR` beside 1 finding"));
    // an empty commit field names no change, though every sha starts with it
    assert!(parse(
        " FINDING  | redo | dependent: no | occurred: no | x\nVERDICT: FINDINGS\n",
        &changes
    )
    .is_err());
    let dir = scratch("tier-review-refused");
    assert!(record(dir.path(), "t", "464-1", &changes, "nothing").is_err());
    assert!(read(dir.path()).is_empty());
    assert_eq!(Class::ALL.map(Class::means).len(), 5);
    assert_eq!(Class::of("redo"), Some(Class::Redo));
    assert_eq!(Class::Scope.means(), "scope only");
}

#[test]
fn a_log_line_that_does_not_parse_or_names_no_class_is_passed_over() {
    let dir = scratch("tier-review-junk");
    let common = dir.path();
    let file = super::path(common);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, "not json\n{\"event\":\"finding\",\"batch\":\"b\",\"id\":\"f1\",\"class\":\"odd\"}\n{\"event\":\"reviewed\",\"batch\":\"b\"}\n").unwrap();
    assert_eq!(state(&read(common), "b"), State::Green);
    assert_eq!(counts(&read(common)).0[&Class::Edge], Count::default());
}

#[test]
fn a_log_that_cannot_be_written_is_said() {
    let dir = scratch("tier-review-unwritable");
    let common = dir.path().join("file");
    std::fs::write(&common, "").unwrap();
    assert!(record(&common, "t", "b", &three(), "VERDICT: CLEAR\n")
        .unwrap_err()
        .starts_with("tier review: "));
}
