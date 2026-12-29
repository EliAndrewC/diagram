// The report's counts and lists, the form problems, and each way `classify` reads a finding against the merge base.

use std::collections::{HashMap, HashSet};
use std::os::unix::process::ExitStatusExt as _;
use std::path::Path;
use std::process::{Command, ExitStatus, Output};
use std::rc::Rc;

use serde_json::{json, Map, Value};

use super::{
    base_tree, classify, coverage, delta_form_problems, names_claimed, open_findings, report,
    verdict_of, Base,
};
use crate::claims::grammar::parse_claim;
use crate::claims::index::{research_fp, Cur, Row};
use crate::claims::tests::fixture;
use crate::claims::units::{Pair, Unit};
use karo_gate_core::ci::fixtures::{commit_all, git, put};

mod e2e;

fn unit(qual: &str, claims: &[&str], errors: &[&str]) -> Unit {
    Unit {
        path: "a.rs".into(),
        qualname: qual.into(),
        kind: "function".into(),
        lineno: 1,
        end_lineno: 1,
        claims: claims.iter().map(|c| parse_claim(c).unwrap()).collect(),
        inherited: false,
        core: format!("core-{qual}"),
        errors: errors.iter().map(|e| (*e).to_owned()).collect(),
        names: Vec::new(),
        blocks: Vec::new(),
        reads: String::new(),
    }
}

fn obj(v: &Value) -> Map<String, Value> {
    v.as_object().unwrap().clone()
}

#[test]
fn the_form_problems_and_the_verdicts() {
    // Asserts RESEARCH_CLAIMS_CHECKED.every_decision_claimed.
    let pairs: Vec<Pair> = vec![
        (unit("a", &[], &["bad"]), vec!["module".into()]),
        (unit("b", &[], &[]), vec!["module".into()]),
        (
            unit("c", &["c - research/questions/0009-x.html"], &[]),
            Vec::new(),
        ),
        (
            Unit {
                kind: "section".into(),
                ..unit("d", &[], &[])
            },
            Vec::new(),
        ),
    ];
    let got = coverage(&pairs, &HashSet::new());
    assert_eq!(got.len(), 5);
    assert_eq!(got[0], "a.rs module docstring: module");
    assert_eq!(got[1], "a.rs:1 a: bad");
    assert!(
        got[2].ends_with("no claim - add a `Research:` claim (own, or in its module docstring)")
    );
    assert!(got[3].contains("names no question file"));
    assert!(got[4].ends_with("a `<!-- Research: <label> - <backing> -->` comment"));
    assert!(verdict_of(&json!({})).unwrap_err().contains("KeyError"));
    assert!(verdict_of(&json!({"verdict": 3}))
        .unwrap_err()
        .contains("TypeError"));
    let rows = obj(
        &json!({"a.rs::K_ONE#x": {"verdict": "IN-STEP"}, "a.rs::f#uses K_ONE": {"verdict": "UNCLAIMED"}, "a.rs::K_TWO#x": {"verdict": "DRIFTED"}, "a.rs::K_TWO#y": {"verdict": "UNCLAIMED"}}),
    );
    let open = open_findings(&rows, &HashSet::new()).unwrap();
    assert_eq!(
        open.iter().map(|o| o.1.as_str()).collect::<Vec<_>>(),
        vec!["a.rs::K_TWO#x", "a.rs::K_TWO#y"]
    );
    assert!(names_claimed(
        "a.rs::f#uses K_ONE",
        &HashSet::from([("a.rs".to_owned(), "K_ONE".to_owned())])
    ));
    assert!(open_findings(&obj(&json!({"x": {}})), &HashSet::new()).is_err());
}

#[test]
fn the_report_counts_and_lists_the_open_research() {
    let root = fixture("claims-report-list");
    let mut cur = Cur::default();
    for (q, line) in [("a", "a - UNRESEARCHED"), ("b", "b - NONE")] {
        let u = Rc::new(unit(q, &[line], &[]));
        let claim = u.claims[0].clone();
        cur.insert(Row {
            key: u.key(&claim),
            code: u.code(&claim),
            unit: u,
            claim,
            research: String::new(),
        });
    }
    let q = root.join("research/questions");
    let text = report(&cur, &Map::new(), &q, &Map::new(), &HashSet::new(), false).unwrap();
    assert_eq!(text, "claims: 2 in scope; no verdicts yet; owed 2\nUNRESEARCHED claims (the open research): 1\n  a.rs::a#a");
    let index = obj(&json!({"a.rs::a#a": {"verdict": 5}}));
    assert!(report(&cur, &index, &q, &Map::new(), &HashSet::new(), false).is_err());
    assert!(report(&cur, &index, &q, &Map::new(), &HashSet::new(), true).is_err());
}

#[test]
fn a_form_problem_in_a_changed_file_refuses_and_the_base_tree_is_read() {
    // Asserts RESEARCH_CLAIMS_CHECKED.every_decision_claimed.
    let root = fixture("claims-report-delta");
    let pairs: Vec<Pair> = vec![(unit("a", &[], &["bad"]), Vec::new())];
    assert!(delta_form_problems(&root, &pairs).is_empty());
    put(&root, "a.rs", "x\n");
    commit_all(&root, "a");
    let got = delta_form_problems(&root, &pairs);
    assert_eq!(got.len(), 1);
    assert!(got[0].starts_with("a.rs:1 a: bad - the claims grammar: a claim is one line"));
    let into = crate::checks::scratch("claims-report-base");
    base_tree(&root, "HEAD", &into).unwrap();
    assert!(
        into.join("research/questions/0001-gap.html").is_file()
            && into.join("map-data/hamletgen").is_dir()
            && into.join("rust/phases/src/lib.rs").is_file()
    );
    // git's own refusal of an archive, as `e2e.rs` meets it
    let refused = |cmd: &Command, _: &str| {
        cmd.get_args().any(|a| a == "archive").then(|| Output {
            status: ExitStatus::from_raw(128 << 8),
            stdout: Vec::new(),
            stderr: b"fatal: no\n".to_vec(),
        })
    };
    let before = karo_os::spawn::answering(Some(Rc::new(refused)));
    let err = base_tree(&root, "HEAD", &into).unwrap_err();
    karo_os::spawn::answering(before);
    assert_eq!(
        err,
        "RuntimeError: claims: the base tree could not be read at HEAD: fatal: no"
    );
    let none = crate::checks::scratch("claims-report-none");
    karo_gate_core::ci::fixtures::held(&none, &["-b", "main"]);
    base_tree(&none, "HEAD", &none).unwrap();
}

// A module-level claim that does not parse, in a changed file whose unit holds a good claim of its own, refuses: its problem names no
// line, and its file was once read out of the wording up to the first colon, so it matched no changed path. An unchanged file's does not.
#[test]
fn a_module_level_form_problem_in_a_changed_file_refuses() {
    // Asserts RESEARCH_CLAIMS_CHECKED.every_decision_claimed.
    let root = fixture("claims-report-module");
    let mut other = unit("b", &["b - NONE"], &[]);
    other.path = "b.rs".into();
    let pairs: Vec<Pair> = vec![
        (unit("a", &["a - NONE"], &[]), vec!["bad".into()]),
        (unit("c", &["c - NONE"], &[]), vec!["bad".into()]),
        (other, vec!["bad".into()]),
    ];
    put(&root, "a.rs", "x\n");
    commit_all(&root, "a");
    let got = delta_form_problems(&root, &pairs);
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].starts_with("a.rs module docstring: bad - the claims grammar: "));
}

// At a hand-in the form problems judged are the work's, read against the base it names with the work uncommitted on it, and not those of
// another task's staged batch below the base: `origin/main...HEAD` would judge that batch and miss the work itself.
#[test]
fn at_a_hand_in_the_form_problems_are_the_work_s() {
    // Asserts RESEARCH_CLAIMS_CHECKED.every_decision_claimed.
    let root = fixture("claims-report-hand-in");
    let mut b = unit("b", &[], &["bad"]);
    b.path = "b.rs".into();
    let mut n = unit("n", &[], &["bad"]);
    n.path = "n.rs".into();
    let pairs: Vec<Pair> = vec![
        (unit("a", &[], &["bad"]), Vec::new()),
        (b, Vec::new()),
        (n, Vec::new()),
    ];
    put(&root, "a.rs", "x\n");
    let base = commit_all(&root, "another task's staged batch");
    put(&root, "b.rs", "x\n");
    git(&root, &["add", "b.rs"]);
    put(&root, "n.rs", "x\n");
    let files = |got: Vec<String>| -> Vec<String> {
        got.iter()
            .map(|x| x.split(':').next().unwrap().to_owned())
            .collect()
    };
    assert_eq!(files(delta_form_problems(&root, &pairs)), ["a.rs"]);
    let at = karo_gate_core::delta_base::with(base.trim(), || delta_form_problems(&root, &pairs));
    assert_eq!(files(at), ["b.rs", "n.rs"]);
}

// The rows and the index `classify` is asked about: (root, rows, index).
fn classify_rows() -> (karo_os::tempdir::TempDir, Cur, Map<String, Value>) {
    let root = fixture("claims-report-classify");
    let q = root.join("research/questions");
    let (same_page, moved_page) = (
        "research/questions/0001-gap.html",
        "research/questions/0002-other.drawing.html",
    );
    let mut cur = Cur::default();
    let mut add = |name: &str, page: &str| {
        let u = Rc::new(unit(name, &[&format!("{name} - {page}")], &[]));
        let claim = u.claims[0].clone();
        let research = research_fp(&claim.pointers, &q, &mut HashMap::new()).unwrap();
        cur.insert(Row {
            key: u.key(&claim),
            code: u.code(&claim),
            unit: u,
            claim,
            research,
        });
    };
    for name in [
        "pre", "carry", "out", "same", "moved", "newcode", "stays", "deferred", "answered", "fine",
    ] {
        add(name, same_page);
    }
    for name in ["resmoved", "resonly"] {
        add(name, moved_page);
    }
    let mut index = Map::new();
    for name in [
        "pre", "carry", "out", "same", "moved", "newcode", "resmoved", "resonly", "stays",
        "deferred", "answered",
    ] {
        index.insert(format!("a.rs::{name}#{name}"), json!({"verdict": "DRIFTED", "note": "n", "core": format!("core-{name}"), "claim": "c"}));
    }
    index.insert("a.rs::fine#fine".into(), json!({"verdict": "IN-STEP"}));
    index.insert(
        "a.rs::fine#an unclaimed".into(),
        json!({"verdict": "UNCLAIMED", "core": "core-fine", "outside": true}),
    );
    index.insert(
        "a.rs::fine#plain unclaimed".into(),
        json!({"verdict": "UNCLAIMED", "core": "core-fine"}),
    );
    index["a.rs::out#out"]["outside"] = json!(true);
    index["a.rs::moved#moved"]["core"] = json!("core-gone");
    (root, cur, index)
}

#[test]
fn each_way_a_finding_is_read_against_the_base() {
    // Asserts RESEARCH_CLAIMS_CHECKED.introduced_refused.
    let (root, cur, index) = classify_rows();
    let q = root.join("research/questions");
    let code = cur.get("a.rs::carry#carry").unwrap().code.clone();
    let base_index = obj(&json!({
        "a.rs::pre#pre": {"verdict": "MISLABELED"},
        "a.rs::carry#carry": {"verdict": "IN-STEP", "code": code},
        "a.rs::out#out": {"verdict": "IN-STEP", "claim": "c"},
        "a.rs::same#same": {"verdict": "IN-STEP", "code": "different"},
    }));
    let cores: HashMap<String, String> = [
        ("newcode", "other"),
        ("resmoved", "core-resmoved"),
        ("stays", "core-stays"),
        ("gone", "core-gone"),
        ("fine", "core-fine"),
    ]
    .iter()
    .map(|(u, c)| (format!("a.rs::{u}"), (*c).to_owned()))
    .collect();
    let base_q = crate::checks::scratch("claims-report-baseq");
    std::fs::copy(q.join("0001-gap.html"), base_q.join("0001-gap.html")).unwrap();
    put(
        &base_q,
        "0002-other.drawing.html",
        "<h2 id=\"other\">Old</h2>\n<p>Old.</p>\n",
    );
    let (deferred, answered) = (
        HashSet::from(["a.rs::deferred".to_owned()]),
        HashSet::from(["a.rs::answered#answered".to_owned()]),
    );
    let base = Base {
        index: &base_index,
        cores: &cores,
        qdir: &base_q,
        deferred: &deferred,
        answered: &answered,
    };
    let (intro, pre, carried) = classify(&cur, &index, &base).unwrap();
    let keys = |v: &[String]| {
        v.iter()
            .map(|l| crate::claims::carry::key_of(l))
            .collect::<Vec<_>>()
    };
    let carried_keys: Vec<&str> = carried.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(
        carried_keys,
        vec![
            "a.rs::carry#carry",
            "a.rs::fine#an unclaimed",
            "a.rs::out#out",
            "a.rs::resmoved#resmoved"
        ]
    );
    assert_eq!(
        keys(&intro),
        vec![
            "a.rs::newcode#newcode",
            "a.rs::resonly#resonly",
            "a.rs::same#same"
        ]
    );
    assert_eq!(
        keys(&pre),
        vec![
            "a.rs::fine#plain unclaimed",
            "a.rs::moved#moved",
            "a.rs::pre#pre",
            "a.rs::stays#stays"
        ]
    );
    let same_q = Base { qdir: &q, ..base };
    let (_, pre2, _) = classify(&cur, &index, &same_q).unwrap();
    assert!(keys(&pre2).contains(&"a.rs::resmoved#resmoved".to_owned()));
    let bad = obj(&json!({"a.rs::fine#fine": {}}));
    assert!(classify(&cur, &bad, &same_q).is_err());
}

// A finding on a procedure section's claim is introduced where the change edited the section's text, though the claim's own line, all that
// its code holds, stands; carried where the text stands too, or where the base's row never recorded the text.
#[test]
fn a_finding_on_a_section_whose_text_the_change_edited_is_introduced() {
    // Asserts RESEARCH_CLAIMS_CHECKED.introduced_refused.
    let mut u = unit("Walls", &["walls - CONVENTION"], &[]);
    "section".clone_into(&mut u.kind);
    let (u, claim) = (Rc::new(u.clone()), u.claims[0].clone());
    let (key, code) = (u.key(&claim), u.code(&claim));
    let mut cur = Cur::default();
    cur.insert(Row {
        key: key.clone(),
        code: code.clone(),
        unit: u,
        claim,
        research: String::new(),
    });
    let index = obj(&json!({&key: {"verdict": "DRIFTED", "note": "n", "core": "core-Walls"}}));
    let at_base = |was: Value| {
        let base = Base {
            index: &obj(&json!({ &key: was })),
            cores: &HashMap::new(),
            qdir: Path::new("/nonexistent"),
            deferred: &HashSet::new(),
            answered: &HashSet::new(),
        };
        let (intro, _, carried) = classify(&cur, &index, &base).unwrap();
        (intro.len(), carried.len())
    };
    let was = |section: &str| json!({"verdict": "IN-STEP", "code": code, "section": section});
    assert_eq!(at_base(was("core-Walls-before")), (1, 0));
    assert_eq!(at_base(was("core-Walls")), (0, 1));
    assert_eq!(at_base(json!({"verdict": "IN-STEP", "code": code})), (0, 1));
}

// A finding recorded on a Rust unit whose code the delta left alone is PRE-EXISTING: the merge base's tree holds the Rust units, without
// which the finding would read as introduced.
#[test]
fn a_finding_on_unchanged_rust_code_is_pre_existing() {
    // Asserts RESEARCH_CLAIMS_CHECKED.introduced_refused.
    let root = fixture("claims-report-rust-base");
    put(&root, "docs/generated/claims-index.json", "{}");
    commit_all(&root, "no rows");
    git(&root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let cur = crate::claims::index::current(&root, &root.join("research/questions")).unwrap();
    let row = cur.get("rust/phases/src/lib.rs::GAP#gap").unwrap();
    let ix = json!({"rust/phases/src/lib.rs::GAP#gap": {"verdict": "DRIFTED", "code": row.code, "core": row.unit.core, "research": row.research, "note": "off"}});
    // what the gate classifies, asked in process (the gate's whole command line reads the carries and the switches besides)
    let at = crate::claims::carry::Reading {
        cur,
        index: ix.as_object().unwrap().clone(),
    };
    let (_, intro, pre, _) = crate::claims::carry::classified(&root, &at).unwrap();
    assert!(intro.is_empty(), "{intro:?}");
    assert_eq!(
        pre,
        vec!["DRIFTED        rust/phases/src/lib.rs::GAP#gap - off"]
    );
}

// A MISLABELED finding its claim's relabel answered is counted apart and left off the list, which names what stands; `ALL=1` lists it.
// Listed, the corrected claim's old verdict would stand beside `owed 0`.
#[test]
fn a_finding_its_relabel_answered_is_counted_apart_and_not_listed() {
    let root = fixture("claims-report-answered");
    put(&root, "a.rs", "fn a() {}\n");
    let q = root.join("research/questions");
    let mut cur = Cur::default();
    let mut index = Map::new();
    for (qual, line) in [("a", "a - GUESS: beside one tree"), ("b", "b - NONE")] {
        let u = Rc::new(unit(qual, &[line], &[]));
        let claim = u.claims[0].clone();
        let body = crate::claims::index::body_of(&root, &u).unwrap();
        index.insert(
            u.key(&claim),
            json!({"verdict": "MISLABELED", "note": "the label should be GUESS", "code": u.code(&claim), "body": body,
                "claim": claim.normalized(), "said": format!("{qual} - NONE"), "research": ""}),
        );
        cur.insert(Row {
            key: u.key(&claim),
            code: u.code(&claim),
            unit: u,
            claim,
            research: String::new(),
        });
    }
    let said = |all: bool| report(&cur, &index, &q, &Map::new(), &HashSet::new(), all).unwrap();
    assert_eq!(
        said(false),
        "claims: 2 in scope; MISLABELED 1, ANSWERED 1; owed 0\n  MISLABELED     a.rs::b#b - the label should be GUESS\n(1 MISLABELED findings answered by their claim's relabel not listed: make claims-report ALL=1 lists them)"
    );
    assert_eq!(
        said(true),
        "claims: 2 in scope; MISLABELED 1, ANSWERED 1; owed 0\n  ANSWERED       a.rs::a#a - the label should be GUESS\n  MISLABELED     a.rs::b#b - the label should be GUESS"
    );
}

// A form problem of a split procedure document's section refuses when only its part changed (the problem names the document's own path,
// the change its part's), and the base tree holds the parts the document is read whole from.
#[test]
fn a_split_procedure_document_s_part_carries_its_form_problems_and_its_base() {
    let root = fixture("claims-report-split");
    crate::claims::tests::split_buildings(&root);
    crate::claims::tests::commit_as_origin(&root, "split");
    let into = crate::checks::scratch("claims-report-split-base");
    base_tree(&root, "HEAD", &into).unwrap();
    assert!(into.join("map-data/buildings/drawing/part-1.md").is_file());
    let part = "map-data/buildings/drawing/part-1.md";
    let text = std::fs::read_to_string(root.join(part)).unwrap();
    put(
        &root,
        part,
        &text.replace("No claim here.", "No claim here yet."),
    );
    commit_all(&root, "the part alone");
    let pairs = crate::claims::scope::all_units(&root, false).unwrap();
    let got = delta_form_problems(&root, &pairs);
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].starts_with("map-data/buildings/drawing.md:14 Deep: no claim"));
}

// Catches a base unpacked without the map data's folder.
#[test]
fn a_base_tree_holds_the_map_data_s_files() {
    let root = crate::record::testkit::record("claims-report-moved");
    let into = crate::checks::scratch("claims-report-moved-base");
    base_tree(&root, "HEAD", &into).unwrap();
    assert!(into.join(crate::record::testkit::WELL).is_file());
}
