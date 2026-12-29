// The program's verbs, each asked as the round arbiter asks it.

use karo_gate_core::ci::fixtures::{commit_all, put};
use karo_gate_core::record::bundle::tests::held as scratch;
use karo_gate_core::record::testkit::edit_everything;
use serde_json::json;

use super::*;

fn ask(root: &Path, verb: &str, on: &Value) -> Reply {
    run(root, verb, &mut on.to_string().as_bytes())
}

fn said(root: &Path, verb: &str, on: &Value) -> String {
    let r = ask(root, verb, on);
    assert_eq!((r.code, r.stderr.as_str()), (0, ""), "{verb}");
    r.stdout
}

// Would catch a line of the project's list that names a verb the program does not answer, or a verb no line lists.
// Asserts MAP_DECISIONS_MARKED_APART.marked_stay_behind.
#[test]
fn the_projects_list_names_every_verb_and_no_other() {
    let list = include_str!("../../../../.settings/project/bundles.toml");
    let opening = "\"scripts/gates/karo-gate.sh project rust/maps/bundles bundles ";
    let listed: Vec<String> = list
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_once(" = "))
        .map(|(name, command)| {
            assert_eq!(command, format!("{opening}{name}\""));
            name.to_owned()
        })
        .collect();
    let verbs: Vec<&str> = VERBS.iter().map(|(v, _)| *v).collect();
    assert_eq!(listed, verbs);
}

#[test]
fn a_subjects_files_and_a_sheets() {
    let root = scratch("bundles-files");
    let files = said(&root, "subject-files", &json!({"subject": "q:0094"}));
    let held = files
        .lines()
        .any(|f| f == "research/questions/0094-trade.html");
    assert!(held, "{files}");
    let page = root.join("research/questions/0094-trade.html");
    std::fs::write(page, "<h2>Trade</h2><p>One &amp; two.</p><li>three").unwrap();
    let on = json!({"subjects": ["q:0094", "q:9999"]});
    let blocks: Value = serde_json::from_str(&said(&root, "subject-blocks", &on)).unwrap();
    // the question's other pages are read with it, in the order of their names
    let all = texts(&blocks, "q:0094");
    let held_2 = all.windows(2).any(|w| w == ["One & two.", "three"]);
    assert!(held_2, "{all:?}");
    assert_eq!(blocks["q:9999"], json!([]));
    let unit = json!({"unit": "building-review--inashiro"});
    assert_eq!(said(&root, "unit-files", &unit), "");
    put(&root, "pool/hamlets/inashiro/inashiro.spec.json", "{}");
    put(&root, "pool/hamlets/inashiro/inashiro.json", "{}");
    put(&root, "pool/hamlets/inashiro/inashiro.svg", "<svg/>");
    commit_all(&root, "the sheet");
    assert_eq!(said(&root, "unit-files", &unit), "pool/hamlets/inashiro");
}

#[test]
fn a_question_and_a_capped_round() {
    let root = scratch("bundles-question");
    let on = json!({"texts": ["two knots here"]});
    assert!(said(&root, "question", &on).starts_with("## The room table"));
    let on = json!({"why": "does the route regress the maps?", "files": [{"name": "route-a.txt", "text": "a route"}]});
    let refused = said(&root, "question-unstated", &on);
    let held = refused.contains("route-a.txt: a route's evidence states no pool result");
    assert!(held, "{refused}");
    put(&root, "busy", "a file where a folder has to be");
    let out = root.join("busy/sub");
    let on = json!({"check": "intro-check", "subject": "q:0095", "out": out.to_string_lossy()});
    assert_eq!(ask(&root, "round-cause", &on).code, 1);
}

// Every quotation of question 0094 that `edit_everything` leaves unread.
const QUOTES: [&str; 6] = [
    "quote-check:0094#k",
    "quote-check:0094#n",
    "quote-check:0094#t",
    "quote-check:0094#unfootnoted",
    "quote-check:0094#z",
    "quote-check:0094.drawing#d",
];

// Would catch an accept that leaves the record owing what the round arbiter closed.
#[test]
fn an_accept_answers_the_units_of_its_round() {
    let root = scratch("bundles-accept");
    edit_everything(&root);
    let on = |check: &str, subject: &str| json!({"check": check, "subject": subject, "result": "accepted"});
    let accept = |check: &str, subject: &str| said(&root, "accept-round", &on(check, subject));
    assert_eq!(accept("quote-check", "q:0094"), QUOTES.join("\n"));
    let three = accept("modal-research", "modal:sheet/well");
    let held = !three.is_empty() && three.lines().all(|u| u.ends_with(":sheet/well"));
    assert!(held, "{three}");
    assert_eq!(accept("building-review", "building-review--m"), "");
    let on = json!({"review": "claims:a;b", "trigger": "ask:x"});
    let refused = ask(&root, "accept-review", &on);
    let held_2 = refused
        .stderr
        .contains("claims-accept: no such claim: a, b");
    assert!(refused.code == 1 && held_2, "{}", refused.stderr);
}

#[test]
fn what_is_no_verb_or_no_json_is_said() {
    let root = scratch("bundles-usage");
    let none = ask(&root, "nope", &json!({}));
    assert!(
        none.code == 2
            && none
                .stderr
                .starts_with("usage: karo-maps-bundles bundles subject-files|")
    );
    let broken = run(&root, "question", &mut "{".as_bytes());
    assert!(broken.code == 1 && broken.stderr.contains("its input is no JSON"));
    let words = |w: &[&str]| w.iter().map(|w| (*w).to_owned()).collect::<Vec<_>>();
    for usage in [&[][..], &["bundles", "nope"], &["reviews", "question"]] {
        assert_eq!(dispatch(&words(usage)).unwrap().code, 2);
    }
}
