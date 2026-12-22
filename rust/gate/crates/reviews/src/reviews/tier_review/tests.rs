// The tier review's findings log (feature 464 T06): the red-first case - a batch of three hand-ins, one finding of each of two
// classes - recorded, red until the fix-up answers it, and counted a class at a time; and the replies refused.

use l7r_gate_core::ci::fixtures::scratch;

use super::{
    check, check_text, checked, counts, ejected_from, figures, fixed, open_findings, parse, read,
    record, standing, state, state_less, void, Change, Class, Count, State,
};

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
    let both =
        "ANSWERED f1 | the empty batch reviewed\nANSWERED f2 | renamed back\nVERDICT: CLEAR\nSTOPS: no\n";
    let (c, filed) = fixed(common, "t", "464-1", "fff999", both).unwrap();
    assert_eq!(c.answered, ["f1", "f2"]);
    assert!(c.open.is_empty() && filed.is_empty());
    assert_eq!(state(&read(common), "464-1"), State::Green);
    assert!(fixed(common, "t", "464-1", "fff999", both)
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

// THE FIX-UP CHECK (464 T28, the tier review's 5bd10f8d1c): a finding the check leaves OPEN stays red, a finding it files on the
// fix-up's own commit is red with it, a commit's check recorded is `checked`; and a VOIDED fix-up's `fixed` line answers nothing, so
// the findings it answered are red again (the review's 8fce3dbb2f).
#[test]
fn a_fix_up_check_leaving_a_finding_open_or_filing_one_keeps_the_batch_red_and_a_voided_fix_up_answers_nothing(
) {
    let dir = scratch("tier-review-check");
    let common = dir.path();
    record(common, "t", "464-1", &three(), REPLY).unwrap();
    let log = read(common);
    assert!(!checked(&log, "464-1", "fff999"));
    let open = open_findings(&log, "464-1");
    assert_eq!(
        open[0],
        (
            "f1".to_owned(),
            "aaa111".to_owned(),
            "an empty batch is not reviewed".to_owned()
        )
    );
    let text = check_text("464-1", "fff999", &open, &[], "## fff999 - the fix-up\n");
    let named = text.contains("- f2 (on bbb222): the run line's red renamed");
    assert!(named, "{text}");
    let form = text.contains("ANSWERED <id>") && text.contains("FINDING fff999 |");
    assert!(form, "{text}");
    let reply = "ANSWERED f1 | reviewed\nOPEN f2 | stops: yes | the red still renamed\n\
                 FINDING fff | scope | dependent: no | occurred: no | stops: yes | it also renamed the log\nVERDICT: FINDINGS\nSTOPS: yes\n";
    let (c, filed) = fixed(common, "u", "464-1", "fff999", reply).unwrap();
    assert_eq!(
        (c.answered, c.open),
        (vec!["f1".to_owned()], vec!["f2".to_owned()])
    );
    assert_eq!(filed, ["f3"]);
    let log = read(common);
    assert!(checked(&log, "464-1", "fff999"));
    let line = log.iter().find(|l| l["event"] == "fixed").unwrap();
    assert_eq!(line["checked"], true);
    assert_eq!(line["open"], serde_json::json!(["f2"]));
    assert_eq!(
        log.iter().find(|l| l["id"] == "f3").unwrap()["commit"],
        "fff999"
    );
    assert_eq!(
        state(&log, "464-1"),
        State::Red(vec![
            ("f2".to_owned(), Class::Interface),
            ("f3".to_owned(), Class::Scope)
        ])
    );
    // voided: f1 open again, the fix-up's own f3 moot (464 T72: its code is out of the batch); voiding twice writes one line
    void(common, "v", "464-1", "fff999").unwrap();
    void(common, "v", "464-1", "fff999").unwrap();
    let log = read(common);
    assert_eq!(log.iter().filter(|l| l["event"] == "voided").count(), 1);
    assert!(checked(&log, "464-1", "fff999"));
    assert_eq!(
        state(&log, "464-1").units(),
        ["review f1 edge", "review f2 interface"]
    );
    let ids: Vec<String> = open_findings(&log, "464-1")
        .into_iter()
        .map(|o| o.0)
        .collect();
    assert_eq!(ids, ["f1", "f2"]);
    assert!(open_findings(&log, "464-2").is_empty());
    // a fixed line from before the check (no `checked`) still answers its ids
    let file = super::path(common);
    let before = std::fs::read_to_string(&file).unwrap();
    std::fs::write(&file, format!("{before}{{\"event\":\"fixed\",\"batch\":\"464-1\",\"ids\":[\"f1\",\"f2\",\"f3\"],\"commit\":\"eee\"}}\n")).unwrap();
    assert_eq!(state(&read(common), "464-1"), State::Green);
}

// A VOIDED FIX-UP CHECKED UNDER ITS SHORT NAME (464 T72; 464 T57's `DO=fixed COMMIT=<ten>`): the cut's `voided` line names the forty,
// and still its `fixed` line answers nothing (f1 red again) and the finding filed on it is moot - its code is out of the batch.
#[test]
fn a_fix_up_checked_under_its_short_name_and_voided_under_its_full_one_answers_nothing_and_its_own_findings_are_moot(
) {
    let dir = scratch("tier-review-void-short");
    let common = dir.path();
    record(common, "t", "464-1", &three(), REPLY).unwrap();
    let short = "fff9990abc";
    let reply = "ANSWERED f1 | reviewed\nANSWERED f2 | redone\n\
                 FINDING fff9990 | edge | dependent: no | occurred: no | stops: yes | it broke the run line\nVERDICT: FINDINGS\nSTOPS: yes\n";
    let (_, filed) = fixed(common, "u", "464-1", short, reply).unwrap();
    assert_eq!(filed, ["f3"]);
    assert_eq!(state(&read(common), "464-1").units(), ["review f3 edge"]);
    void(common, "v", "464-1", &format!("{short}{}", "0".repeat(30))).unwrap();
    let log = read(common);
    assert_eq!(
        state(&log, "464-1").units(),
        ["review f1 edge", "review f2 interface"]
    );
    // a name too short to be a commit's matches nothing
    assert!(!super::same_commit(
        &serde_json::json!("fff"),
        &serde_json::json!(short)
    ));
    assert!(!super::same_commit(
        &serde_json::json!(short),
        &serde_json::Value::Null
    ));
}

// A FIX-UP'S OWN FINDING THAT STOPS NOTHING (464 T64, the round arbiter's ask:lane-24-fixup): a `stops: no` finding on the fix-up's
// commit is carried - the `fixed` line names it, the batch is green and lands - while a `stops: yes` one beside it keeps it red;
// the check's text asks the field and says when it is yes; the batch's own review has no such field.
#[test]
fn a_fix_up_check_whose_own_findings_all_stop_nothing_carries_them_and_the_batch_is_green() {
    let dir = scratch("tier-review-carried");
    let common = dir.path();
    record(common, "t", "464-1", &three(), REPLY).unwrap();
    let text = check_text(
        "464-1",
        "fff999",
        &open_findings(&read(common), "464-1"),
        &[],
        "",
    );
    let asked = text.contains("| stops: yes|no |")
        && text.contains("`stops: yes` ONLY for a wrong outcome on main");
    assert!(asked, "{text}");
    let reply = "ANSWERED f1 | reviewed\nANSWERED f2 | redone\n\
                 FINDING fff | edge | dependent: no | occurred: yes | stops: no | a same-call apply held | escape COORDINATOR_EDIT_OK\n\
                 FINDING fff | prose | dependent: no | occurred: no | stops: no | a stale box\nVERDICT: FINDINGS\nSTOPS: no\n";
    let (c, filed) = fixed(common, "u", "464-1", "fff999", reply).unwrap();
    assert_eq!(filed, ["f3", "f4"]);
    assert_eq!(c.found[0].stops, Some(false));
    assert_eq!(
        c.found[0].text,
        "a same-call apply held | escape COORDINATOR_EDIT_OK"
    );
    let log = read(common);
    let line = log.iter().find(|l| l["event"] == "fixed").unwrap();
    assert_eq!(line["carried"], serde_json::json!(["f3", "f4"]));
    assert_eq!(
        log.iter().find(|l| l["id"] == "f4").unwrap()["stops"],
        false
    );
    assert_eq!(state(&log, "464-1"), State::Green);
    // voided, it answers nothing - f1 and f2 red again - and its own carried findings are moot (464 T72)
    void(common, "v", "464-1", "fff999").unwrap();
    assert_eq!(
        state(&read(common), "464-1").units(),
        ["review f1 edge", "review f2 interface"]
    );
    // one that stops beside one that does not: red on the one that stops alone
    let dir = scratch("tier-review-stops");
    let common = dir.path();
    record(common, "t", "464-1", &three(), REPLY).unwrap();
    let reply = "ANSWERED f1 | x\nANSWERED f2 | y\n\
                 FINDING fff | edge | dependent: no | occurred: no | stops: yes | a guard lets the held file through\n\
                 FINDING fff | prose | dependent: no | occurred: no | stops: no | a stale box\nVERDICT: FINDINGS\nSTOPS: yes\n";
    fixed(common, "u", "464-1", "fff999", reply).unwrap();
    let log = read(common);
    assert_eq!(
        state(&log, "464-1"),
        State::Red(vec![("f3".to_owned(), Class::Edge)])
    );
    // the batch's own review reads no stops field: its finding's stops is none, and its line has none
    assert_eq!(parse(REPLY, &three()).unwrap()[0].stops, None);
    assert!(log
        .iter()
        .find(|l| l["id"] == "f1")
        .unwrap()
        .get("stops")
        .is_none());
}

#[test]
fn a_fix_up_check_reply_that_does_not_name_each_open_finding_once_is_refused_line_by_line() {
    let open = [
        ("f1".to_owned(), Class::Edge),
        ("f2".to_owned(), Class::Redo),
    ];
    let said = check(
        "ANSWERED f1 | x\nOPEN f1 | y\nANSWERED f9 | z\nFINDING aaa | edge | dependent: no | occurred: no | stops: no | w\nFINDING fff | edge | dependent: no | occurred: no | w\nFINDING fff | edge | dependent: no | occurred: no | stops: maybe | w\nVERDICT: CLEAR\n",
        &open,
        "fff999",
    )
    .unwrap_err();
    for wrong in [
        "`f1` is named twice",
        "`f9` is no finding open",
        "`aaa` names no one change",
        "no `ANSWERED f2` or `OPEN f2` line",
        "not six fields split by | (a fix-up's finding says `stops: yes|no`",
        "`stops: maybe` is not `stops: yes` or `stops: no`",
    ] {
        assert!(said.contains(wrong), "{wrong}: {said}");
    }
    let all = "ANSWERED f1 | x\nANSWERED f2 | y\n";
    assert!(check(&format!("{all}VERDICT: FINDINGS\n"), &open, "fff")
        .unwrap_err()
        .contains("beside 0 open"));
    assert!(check(&format!("{all}VERDICT: maybe\n"), &open, "fff")
        .unwrap_err()
        .contains("neither CLEAR nor FINDINGS"));
    assert!(check(all, &open, "fff")
        .unwrap_err()
        .contains("no `VERDICT: CLEAR`"));
    // a line of prose beside the named ones is read past
    assert_eq!(
        check(
            &format!("Read the fix-up.\n{all}VERDICT: CLEAR\nSTOPS: no\n"),
            &open,
            "fff"
        )
        .unwrap()
        .answered,
        ["f1", "f2"]
    );
    assert!(check(
        "ANSWERED f1 | x\nOPEN f2 | stops: yes | y\nVERDICT: CLEAR\nSTOPS: yes\n",
        &open,
        "fff"
    )
    .unwrap_err()
    .contains("`VERDICT: CLEAR` beside 1 open and 0 finding line(s)"));
    let dir = scratch("tier-review-check-none");
    assert!(fixed(dir.path(), "t", "b", "fff", "VERDICT: CLEAR\n")
        .unwrap_err()
        .contains("no finding open"));
}

#[test]
fn a_changes_earlier_review_is_the_latest_other_batchs_and_names_its_findings_still_open() {
    use super::{earlier, Earlier};
    use serde_json::json;
    let log = vec![
        json!({"event": "finding", "id": "f1", "batch": "b1", "commit": "aaa", "text": "one"}),
        json!({"event": "finding", "id": "f2", "batch": "b1", "commit": "bbb", "text": "two"}),
        json!({"event": "reviewed", "batch": "b1", "changes": ["aaa", "bbb", "ccc"]}),
        json!({"event": "fixed", "batch": "b1", "ids": ["f1", "f2"], "commit": "fx"}),
        json!({"event": "voided", "batch": "b1", "commit": "fx"}),
        json!({"event": "finding", "id": "f3", "batch": "b2", "commit": "aaa", "text": "three"}),
        json!({"event": "reviewed", "batch": "b2", "changes": ["aaa"]}),
        json!({"event": "fixed", "batch": "b2", "ids": ["f3"], "commit": "fy"}),
        json!({"event": "reviewed", "batch": "b3", "changes": ["ccc"]}),
    ];
    let at = |batch: &str, open: &[(&str, &str)]| {
        Some(Earlier {
            batch: batch.to_owned(),
            open: open
                .iter()
                .map(|(i, t)| ((*i).to_owned(), (*t).to_owned()))
                .collect(),
        })
    };
    // the latest review, its finding answered: carried
    assert_eq!(earlier(&log, "b9", "aaa"), at("b2", &[]));
    // b1's fix-up voided: its finding open again
    assert_eq!(earlier(&log, "b9", "bbb"), at("b1", &[("f2", "two")]));
    // the batch being bundled is not its own earlier review
    assert_eq!(earlier(&log, "b3", "ccc"), at("b1", &[]));
    assert_eq!(earlier(&log, "b9", "ccc"), at("b3", &[]));
    assert_eq!(earlier(&log, "b9", "ddd"), None);
}

#[test]
fn a_fix_ups_checked_fixed_line_is_its_commits_earlier_review() {
    use super::{earlier, Earlier};
    use serde_json::json;
    // lane-16's shape: the fix-up 809997ce checked, nothing left open on it; lane-17 bundles it again
    let log = vec![
        json!({"event": "finding", "id": "f1", "batch": "b1", "commit": "aaa", "text": "one"}),
        json!({"event": "reviewed", "batch": "b1", "changes": ["aaa"]}),
        json!({"event": "fixed", "batch": "b1", "ids": ["f1"], "open": [], "findings": [], "commit": "fx", "checked": true}),
        // a fix-up whose check filed a finding on its own commit, still open
        json!({"event": "finding", "id": "f2", "batch": "b2", "commit": "bbb", "text": "two"}),
        json!({"event": "reviewed", "batch": "b2", "changes": ["bbb"]}),
        json!({"event": "finding", "id": "f3", "batch": "b2", "commit": "fy", "text": "three"}),
        json!({"event": "fixed", "batch": "b2", "ids": ["f2"], "open": [], "findings": ["f3"], "commit": "fy", "checked": true}),
        // a fixed line from before 464 T28 (no check) and a voided fix-up are no review of their commits
        json!({"event": "fixed", "batch": "b3", "ids": [], "commit": "fz"}),
        json!({"event": "fixed", "batch": "b4", "ids": [], "open": [], "findings": [], "commit": "fw", "checked": true}),
        json!({"event": "voided", "batch": "b4", "commit": "fw"}),
    ];
    let at = |batch: &str, open: &[(&str, &str)]| {
        Some(Earlier {
            batch: batch.to_owned(),
            open: open
                .iter()
                .map(|(i, t)| ((*i).to_owned(), (*t).to_owned()))
                .collect(),
        })
    };
    assert_eq!(earlier(&log, "b9", "fx"), at("b1", &[]));
    assert_eq!(earlier(&log, "b9", "fy"), at("b2", &[("f3", "three")]));
    assert_eq!(earlier(&log, "b9", "fz"), None);
    assert_eq!(earlier(&log, "b9", "fw"), None);
    // the fix-up's own batch is not its earlier review
    assert_eq!(earlier(&log, "b1", "fx"), None);
}

// A FIX-UP CHECK ALWAYS SAYS WHETHER IT STOPS THE BATCH (464 T124; lane-34's f56, a scope finding left `OPEN` with no `stops:`
// line, so the batch could only end): every `OPEN` line says `stops: yes|no` before its text, the reply carries ONE
// `STOPS: yes|no` line borne out by its lines, and either missing is a form error the recorder names. An open finding that
// stops nothing (a stale task line, a scope point) is CARRIED as a fix-up's own `stops: no` finding is: the batch is green.
#[test]
fn a_fix_up_check_always_says_stops_and_an_open_finding_that_stops_nothing_is_carried() {
    let open = [
        ("f1".to_owned(), Class::Edge),
        ("f2".to_owned(), Class::Scope),
    ];
    let bare = check(
        "ANSWERED f1 | x\nOPEN f2 | the box still claims part (3)\nVERDICT: FINDINGS\n",
        &open,
        "fff999",
    )
    .unwrap_err();
    for wrong in [
        "`OPEN f2` says no `stops: yes|no` before its text",
        "no `STOPS: yes` or `STOPS: no` line",
        "OPEN <id> | stops: yes|no | <what is still wrong>",
    ] {
        assert!(bare.contains(wrong), "{wrong}: {bare}");
    }
    let unborne = check(
        "ANSWERED f1 | x\nANSWERED f2 | y\nVERDICT: CLEAR\nSTOPS: yes\n",
        &open,
        "fff",
    )
    .unwrap_err();
    let said = unborne.contains("`STOPS: yes` beside 0 line(s) saying `stops: yes`");
    assert!(said, "{unborne}");
    let maybe = check(
        "ANSWERED f1 | x\nANSWERED f2 | y\nVERDICT: CLEAR\nSTOPS: maybe\n",
        &open,
        "fff",
    )
    .unwrap_err();
    let said = maybe.contains("`STOPS: maybe` is neither yes nor no");
    assert!(said, "{maybe}");
    let stops = check(
        "ANSWERED f1 | x\nOPEN f2 | stops: yes | the guard still lets it through\nVERDICT: FINDINGS\nSTOPS: yes\n",
        &open,
        "fff",
    )
    .unwrap();
    assert_eq!(stops.open, ["f2"]);
    assert!(stops.carried.is_empty());
    // the text asks both
    let text = check_text("464-1", "fff999", &[], &[], "");
    let asked = text.contains("OPEN <id> | stops: yes|no | <what is still wrong>")
        && text.contains("`STOPS: yes` or `STOPS: no`")
        && text.contains("restated task line");
    assert!(asked, "{text}");
    // recorded: the open finding that stops nothing is carried and the batch is green
    let dir = scratch("tier-review-open-carried");
    let common = dir.path();
    record(common, "t", "464-1", &three(), REPLY).unwrap();
    let reply =
        "ANSWERED f1 | x\nOPEN f2 | stops: no | the box still claims what the code does not do\n\
                 VERDICT: FINDINGS\nSTOPS: no\n";
    let (c, filed) = fixed(common, "u", "464-1", "fff999", reply).unwrap();
    assert!(filed.is_empty() && c.open.is_empty(), "{c:?}");
    let why = "the box still claims what the code does not do";
    assert_eq!(c.carried, [("f2".to_owned(), why.to_owned())]);
    let log = read(common);
    let line = log.iter().find(|l| l["event"] == "fixed").unwrap();
    assert_eq!(line["carried"], serde_json::json!(["f2"]));
    assert_eq!(line["open"], serde_json::json!([]));
    assert_eq!(state(&log, "464-1"), State::Green);
}

// 464 T138 (batch lane-41, 2026-11-30): a finding on a change the batch ejected is answered by the ejection - the review stands
// green once every finding is so answered; another batch's ejection, or an unreviewed batch, changes nothing.
#[test]
fn a_finding_on_a_change_the_batch_ejected_is_answered_by_the_ejection() {
    let dir = scratch("tier-review-ejected");
    let common = dir.path();
    let eject = |batch: &str, change: &str| {
        let fields =
            serde_json::json!({"batch": batch, "change": change, "repair": "r1", "why": "red"});
        l7r_lane::lane_log::write::append(common, "u", "eject", &fields).unwrap();
    };
    assert_eq!(standing(common, "464-1"), State::Owed);
    record(common, "t", "464-1", &three(), REPLY).unwrap();
    let log = read(common);
    // another batch's ejection of aaa111, and a line naming no change, answer nothing
    eject("464-2", "aaa111");
    let lane = vec![
        serde_json::json!({"event": "eject", "batch": "464-1"}),
        serde_json::json!({"event": "run", "batch": "464-1", "change": "bbb222"}),
    ];
    assert!(ejected_from(&lane, "464-1").is_empty());
    assert_eq!(standing(common, "464-1"), state(&log, "464-1"));
    eject("464-1", "aaa111");
    assert_eq!(
        standing(common, "464-1"),
        State::Red(vec![("f2".to_owned(), Class::Interface)])
    );
    // the log's findings alone still read both open
    assert_eq!(state(&log, "464-1").units().len(), 2);
    eject("464-1", "bbb222");
    assert_eq!(standing(common, "464-1"), State::Green);
    let gone = ["aaa111".to_owned(), "bbb222".to_owned()];
    assert_eq!(state_less(&log, "464-1", &gone), State::Green);
}

// 468 T85 (batch lane-110, 2026-12-02, the round arbiter's ask:lane-110-tier-state-2): a finding on a change the batch's LATEST
// snapshot line holds out of the candidate is answered as an ejected one's is - the runner's `spent()` already reads it holding
// nothing - so the plan gate's `tier-review-red` row, naming no change, is gone; an earlier snapshot's hold, or another batch's,
// answers nothing.
#[test]
fn a_finding_on_a_change_the_latest_snapshot_holds_out_is_answered_by_the_hold() {
    let dir = scratch("tier-review-held");
    let common = dir.path();
    let snapshot = |batch: &str, held: &[&str]| {
        let fields =
            serde_json::json!({"batch": batch, "snapshot": "ddd444", "held": held, "at": 1.0});
        l7r_lane::lane_log::write::append(common, "u", "snapshot", &fields).unwrap();
    };
    record(common, "t", "464-1", &three(), REPLY).unwrap();
    let log = read(common);
    snapshot("464-2", &["aaa111", "bbb222"]);
    assert_eq!(standing(common, "464-1"), state(&log, "464-1"));
    // an earlier hold the latest snapshot took back answers nothing
    snapshot("464-1", &["aaa111", "bbb222"]);
    snapshot("464-1", &["aaa111"]);
    assert_eq!(
        standing(common, "464-1"),
        State::Red(vec![("f2".to_owned(), Class::Interface)])
    );
    snapshot("464-1", &["aaa111", "bbb222", "ccc333"]);
    assert_eq!(standing(common, "464-1"), State::Green);
    let lane = vec![
        serde_json::json!({"event": "snapshot", "batch": "464-1", "held": ["aaa111"]}),
        serde_json::json!({"event": "snapshot", "batch": "464-1", "snapshot": "eee555"}),
    ];
    assert!(super::held_from(&lane, "464-1").is_empty());
}

// 468 T85: `DO=fixed` on a fix-up a cut voided is refused - its `fixed` line would answer nothing (the module's doc), yet before
// this it printed 'answered: f159' (lane-110, 2026-12-02); no line is written.
#[test]
fn a_fix_up_check_on_a_voided_commit_is_refused_and_writes_nothing() {
    let dir = scratch("tier-review-fixed-voided");
    let common = dir.path();
    record(common, "t", "464-1", &three(), REPLY).unwrap();
    void(
        common,
        "v",
        "464-1",
        &format!("fff9990abc{}", "0".repeat(30)),
    )
    .unwrap();
    let before = read(common).len();
    let reply = "ANSWERED f1 | reviewed\nANSWERED f2 | redone\nVERDICT: CLEAR\nSTOPS: no\n";
    let err = fixed(common, "u", "464-1", "fff9990abc", reply).unwrap_err();
    let said = err.contains("voided") && err.contains("DO=state BATCH=464-1");
    assert!(said, "{err}");
    assert_eq!(read(common).len(), before);
    // another batch's void refuses nothing
    assert!(fixed(common, "u", "464-1", "ggg8880abc", reply).is_ok());
}

// 468 T91 (the GM 2026-12-03: "Changing behavior in small ways seems okay if it's small for these kinds of things to me"): the
// fix-up check is told a small behavior fix a finding names is the fix-up's to make and the check's to judge, and that a finding
// the fix-up says one pass cannot fix is left open with that reason, which its filed task carries.
#[test]
fn the_fix_up_check_judges_a_small_behavior_fix_and_keeps_the_reason_one_pass_could_not() {
    let text = check_text("468-1", "fff999", &[], &[], "");
    for asked in [
        "a small behavior fix a finding names",
        "judge it as the batch's review judges a change",
        "says one pass cannot fix",
    ] {
        assert!(text.contains(asked), "{asked}: {text}");
    }
}

// 468 T106 (lane-125's f180): a `deferred` line - a carried finding filed as a follow-up task, the task its answer - answers the
// finding though the fix-up that carried it is voided; the voided fix-up's code answers nothing, and a deferral of another batch
// none of this one's.
#[test]
fn a_deferred_finding_is_answered_by_its_task_through_a_void_of_its_fix_up() {
    let dir = scratch("tier-review-deferred");
    let common = dir.path();
    record(common, "t", "464-1", &three(), REPLY).unwrap();
    let reply = "ANSWERED f1 | x\nOPEN f2 | stops: no | measurable once live\nVERDICT: FINDINGS\nSTOPS: no\n";
    fixed(common, "u", "464-1", "fff999", reply).unwrap();
    super::defer(common, "w", "464-2", "f1", "464 T9").unwrap();
    super::defer(common, "w", "464-1", "f2", "464 T8").unwrap();
    super::defer(common, "w", "464-1", "f2", "464 T8").unwrap();
    void(common, "v", "464-1", "fff999").unwrap();
    let log = read(common);
    assert_eq!(log.iter().filter(|l| l["event"] == "deferred").count(), 2);
    assert_eq!(state(&read(common), "464-1").units(), ["review f1 edge"]);
}

// The batches whose carrying record lives, in place of their locks (491 T44): the lock itself is `a_carrying_records_lock_...`'s.
#[derive(Default)]
struct Lives(std::cell::RefCell<Vec<String>>);

impl Lives {
    fn live(&self, batch: &str) -> bool {
        self.0.borrow().iter().any(|b| b == batch)
    }

    // A carrying record of `reply` for `batch` begun, and left live: its ids.
    fn carry(&self, common: &std::path::Path, now: &str, batch: &str, reply: &str) -> Vec<String> {
        self.0.borrow_mut().push(batch.to_owned());
        let found = parse(reply, &three()).unwrap();
        super::carried(common, (now, batch), &three(), &found, &|b| self.live(b)).unwrap()
    }

    // `batch`'s record ended, or killed.
    fn end(&self, batch: &str) {
        self.0.borrow_mut().retain(|b| b != batch);
    }

    fn read(&self, common: &std::path::Path) -> Vec<serde_json::Value> {
        super::read_by(common, &|b| self.live(b))
    }
}

// 468 T180 (lane-178's f245): the carrying record marks an `edge` finding on its own line, answered at once, so no poll reads it red
// while the lane files it; an `interface` one beside it stays red; an `uncarried` line, written once, makes the edge red again; and
// the plain record marks nothing.
#[test]
fn a_carrying_record_answers_its_edge_finding_at_once_until_it_is_uncarried() {
    use super::carrying;
    let dir = scratch("tier-review-carrying");
    let common = dir.path();
    let lives = Lives::default();
    lives.carry(common, "t", "464-1", REPLY);
    let log = lives.read(common);
    let marked: Vec<bool> = log
        .iter()
        .filter(|l| l["event"] == "finding")
        .map(|l| l[carrying::FIELD] == true)
        .collect();
    assert_eq!(marked, [true, false]);
    assert_eq!(state(&log, "464-1").units(), ["review f2 interface"]);
    carrying::uncarry(common, "u", "464-1", "f1").unwrap();
    carrying::uncarry(common, "u", "464-1", "f1").unwrap();
    let log = lives.read(common);
    assert_eq!(log.iter().filter(|l| l["event"] == "uncarried").count(), 1);
    assert_eq!(
        state(&log, "464-1").units(),
        ["review f1 edge", "review f2 interface"]
    );
    record(common, "t", "464-2", &three(), REPLY).unwrap();
    assert_eq!(state(&lives.read(common), "464-2").units().len(), 2);
}

// 468 T182 (T180's crash window): a carrying record KILLED between its finding and its filing - its lock dropped, no `deferred` line
// - leaves the edge finding red on the next read, never answered with no task; the next carrying record, of another batch, writes
//   its `uncarried` line once.
#[test]
fn a_carrying_record_killed_before_its_carry_leaves_its_finding_red() {
    let dir = scratch("tier-review-carrying-killed");
    let common = dir.path();
    let lives = Lives::default();
    let ids = lives.carry(common, "t", "464-1", REPLY);
    assert_eq!(ids, ["f1", "f2"]);
    assert_eq!(
        state(&lives.read(common), "464-1").units(),
        ["review f2 interface"]
    );
    lives.end("464-1");
    assert_eq!(
        state(&lives.read(common), "464-1").units(),
        ["review f1 edge", "review f2 interface"]
    );
    // the stranded mark stays on the line as written; the next carrying record writes it uncarried, once
    lives.carry(common, "u", "464-2", REPLY);
    let uncarried = |log: &[serde_json::Value]| -> Vec<String> {
        log.iter()
            .filter(|l| l["event"] == "uncarried")
            .map(|l| {
                format!(
                    "{} {}",
                    l["batch"].as_str().unwrap(),
                    l["id"].as_str().unwrap()
                )
            })
            .collect()
    };
    assert_eq!(uncarried(&lives.read(common)), ["464-1 f1"]);
    // 464-2's own marks hold while its record lives
    assert_eq!(
        state(&lives.read(common), "464-2").units(),
        ["review f4 interface"]
    );
    lives.end("464-2");
    lives.carry(common, "v", "464-3", "VERDICT: CLEAR\n");
    assert_eq!(uncarried(&lives.read(common)), ["464-1 f1", "464-2 f3"]);
}

// 468 T183 (lane-184's f247): a record that re-records a batch whose earlier carrying record was killed holds that batch's lock, so
// the killed carry's open mark would read live; the new record writes its `uncarried` line in its own append, so the stranded
// finding reads red while the new record runs and after it, and the new record's own marks hold.
#[test]
fn a_carrying_record_of_a_batch_whose_earlier_record_was_killed_leaves_that_finding_red() {
    let dir = scratch("tier-review-carrying-rerecorded");
    let common = dir.path();
    let lives = Lives::default();
    lives.carry(common, "t", "464-1", REPLY);
    lives.end("464-1");
    let ids = lives.carry(common, "u", "464-1", REPLY);
    assert_eq!(ids, ["f3", "f4"]);
    let during = state(&lives.read(common), "464-1").units();
    assert!(during.contains(&"review f1 edge".to_owned()), "{during:?}");
    assert!(!during.contains(&"review f3 edge".to_owned()), "{during:?}");
    lives.end("464-1");
    let after = state(&lives.read(common), "464-1").units();
    assert!(after.contains(&"review f1 edge".to_owned()), "{after:?}");
    let log = lives.read(common);
    let lines = log.iter().filter(|l| l["event"] == "uncarried").count();
    assert_eq!(lines, 1);
}

// 468 T182, KEPT ON THE REAL LOCK (491 T44; `kept-slow/T44.tsv`): the record's `flock` is what a process killed lets go, which no value
// stands in for. Held, its batch reads live and another record of the batch is refused past the wait; dropped, it reads ended.
#[test]
fn a_carrying_records_lock_reads_live_until_it_is_dropped() {
    use super::{carrying, record_carrying};
    let dir = scratch("tier-review-carrying-lock");
    let common = dir.path();
    let (ids, hold) = record_carrying(common, "t", "464-1", &three(), REPLY).unwrap();
    assert_eq!(ids, ["f1", "f2"]);
    assert!(carrying::live_within(common, "464-1", 0.0));
    let refused = carrying::hold_within(common, "464-1", 0.0).unwrap_err();
    let said = refused.contains("another record of 464-1 holds");
    assert!(said, "{refused}");
    drop(hold);
    freed(common, "464-1");
    assert!(!carrying::live(common, "464-1"));
    let units = state(&read(common), "464-1").units();
    assert_eq!(units, ["review f1 edge", "review f2 interface"]);
}

// 468 T182: a batch's lock that cannot be taken (its directory a file) refuses the carrying record, naming the path, and reads as
// no live record - the mark of an earlier line left off, its finding red.
#[test]
fn a_carrying_lock_that_cannot_be_taken_refuses_the_record_and_reads_as_no_record() {
    use super::{carrying, record_carrying};
    let dir = scratch("tier-review-carrying-unlockable");
    let common = dir.path();
    let lane = common.join(l7r_base::names::LANE_DIR);
    std::fs::create_dir_all(&lane).unwrap();
    std::fs::write(lane.join(carrying::FIELD), "").unwrap();
    let refused = record_carrying(common, "t", "464-1", &three(), REPLY).unwrap_err();
    assert!(refused.contains("carrying/464-1.lock"), "{refused}");
    assert!(read(common).is_empty());
    let finding = serde_json::json!({"utc": "t", "event": "finding", "id": "f1", "batch": "464-1", "commit": "aaa111",
        "class": "edge", "carrying": true});
    let reviewed =
        serde_json::json!({"utc": "t", "event": "reviewed", "batch": "464-1", "findings": ["f1"]});
    std::fs::write(super::path(common), format!("{finding}\n{reviewed}\n")).unwrap();
    assert_eq!(state(&read(common), "464-1").units(), ["review f1 edge"]);
}

// Batch `batch`'s carrying lock waited for until free: a lock dropped reads held a moment longer, while a child another test's
// thread forked holds its file (as `land`'s `backup.rs` says of its own).
fn freed(common: &std::path::Path, batch: &str) {
    let at = common
        .join(l7r_base::names::LANE_DIR)
        .join(super::carrying::FIELD)
        .join(format!("{batch}.lock"));
    assert!(l7r_base::tool::flock_within(&at, 10.0).unwrap().is_some());
}

// 477 T140: lane-286's f363 ended `did not cite in:`, its four rows on the lines below, which the parse dropped.
const LISTED: &str =
    "FINDING bbb222 | edge | dependent: no | occurred: yes | Same gap, on two rows, in:\n\
- 06:5 cited in `gated.rs`;\n  - 06:7 cited in `file_scale.rs`.\n\
\n\
Checked and in order: the reviewer's reasoning.\n\
FINDING aaa | edge | dependent: no | occurred: no | one line\n\
VERDICT: FINDINGS\n";

#[test]
fn a_findings_lines_below_it_are_its_text_to_the_next_blank_or_reply_line() {
    let found = parse(LISTED, &three()).unwrap();
    assert_eq!(
        found[0].text,
        "Same gap, on two rows, in:\n- 06:5 cited in `gated.rs`;\n- 06:7 cited in `file_scale.rs`."
    );
    assert_eq!(found[1].text, "one line");
    let reply = format!(
        "ANSWERED f1 | done\nOPEN f2 | stops: no | still wrong in:\n- a.rs\n{}STOPS: no\n",
        LISTED
            .replace("bbb222", "fff999")
            .replace("occurred: no |", "occurred: no | stops: no |")
            .replace("occurred: yes |", "occurred: yes | stops: no |")
    );
    let open = [
        ("f1".to_owned(), Class::Edge),
        ("f2".to_owned(), Class::Edge),
    ];
    let checked = check(
        &reply.replace("FINDING aaa", "FINDING fff"),
        &open,
        "fff999",
    )
    .unwrap();
    assert_eq!(
        checked.carried,
        [("f2".to_owned(), "still wrong in:\n- a.rs".to_owned())]
    );
    assert_eq!(checked.found[0].text, found[0].text);
}
