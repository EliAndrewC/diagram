// What a tree owes: each reason a claim is owed, the moved rows, the live rows, a unit's source span and body.

use std::collections::HashMap;
use std::rc::Rc;

use serde_json::{json, Map, Value};

use super::{
    body_of, claim_rewritten, live_rows, load_map, owed, page_blocks, relabel_answered,
    relabeled_only, research_fp, source_span, truthy, Cur, PageMemo, Row,
};
use crate::claims::grammar::parse_claim;
use crate::claims::tests::fixture;
use crate::claims::units::Unit;
use crate::record::testkit::put;

fn unit(path: &str, qual: &str, kind: &str, lines: (usize, usize), blocks: &[&str]) -> Unit {
    Unit {
        path: path.into(),
        qualname: qual.into(),
        kind: kind.into(),
        lineno: lines.0,
        end_lineno: lines.1,
        claims: Vec::new(),
        inherited: false,
        core: "core".into(),
        errors: Vec::new(),
        names: Vec::new(),
        blocks: blocks.iter().map(|b| (*b).to_owned()).collect(),
        reads: String::new(),
    }
}

fn row(key: &str, u: Unit, line: &str, research: &str) -> Row {
    let claim = parse_claim(line).unwrap();
    Row {
        key: key.into(),
        code: u.code(&claim),
        unit: Rc::new(u),
        claim,
        research: research.into(),
    }
}

fn obj(v: &Value) -> Map<String, Value> {
    v.as_object().unwrap().clone()
}

#[test]
fn python_truth_and_the_files() {
    for (v, t) in [
        (json!(null), false),
        (json!(false), false),
        (json!(0), false),
        (json!(1.5), true),
        (json!(""), false),
        (json!([1]), true),
        (json!({}), false),
    ] {
        assert_eq!(truthy(Some(&v)), t, "{v}");
    }
    assert!(!truthy(None));
    let root = fixture("claims-index-files");
    assert!(load_map(&root.join("nope.json")).unwrap().is_empty());
    put(&root, "x.json", "[]");
    assert!(load_map(&root.join("x.json")).is_err());
    put(&root, "y.json", "{");
    assert!(load_map(&root.join("y.json"))
        .unwrap_err()
        .contains("JSONDecodeError"));
    let mut memo = HashMap::new();
    let q = root.join("research/questions");
    assert_eq!(research_fp(&[], &q, &mut memo).unwrap(), "");
    let fp = research_fp(
        &[
            "research/questions/0001-gap.html".into(),
            "research/questions/0009-x.html".into(),
        ],
        &q,
        &mut memo,
    )
    .unwrap();
    assert_eq!(fp.len(), 16);
    assert_eq!(memo["0009-x.html"], "missing");
    let mut pm = PageMemo::default();
    assert_eq!(
        page_blocks("0009-x.html", &q, &mut pm).unwrap().0,
        "missing"
    );
    assert_eq!(
        page_blocks("0001-gap.html", &q, &mut pm).unwrap().1.len(),
        2
    );
    assert_eq!(pm.snapshots().len(), 2);
    std::fs::write(q.join("0003-bad.html"), [0xff_u8]).unwrap();
    assert!(page_blocks("0003-bad.html", &q, &mut pm).is_err());
}

#[test]
fn a_unit_is_shown_with_its_comments_and_its_body_fingerprinted() {
    let root = fixture("claims-index-span");
    put(&root, "m.py", "# a comment\n@dec\nclass K:\n    x = 1\n    def m(self):\n        pass\n    y = 2\n\nC = 3\n\"\"\"Research: c - NONE\"\"\"\nmore\n\nD = 4\n");
    let (first, text) = source_span(&root, &unit("m.py", "K", "class", (3, 7), &[]))
        .unwrap()
        .unwrap();
    assert_eq!(
        (first, text.as_str()),
        (1, "# a comment\n@dec\nclass K:\n    x = 1")
    );
    let (_, text) = source_span(&root, &unit("m.py", "C", "constant", (9, 9), &[]))
        .unwrap()
        .unwrap();
    assert_eq!(text, "C = 3\n\"\"\"Research: c - NONE\"\"\"\nmore");
    assert!(
        source_span(&root, &unit("gone.py", "C", "constant", (9, 9), &[]))
            .unwrap()
            .is_none()
    );
    assert!(source_span(&root, &unit("m.py", "K", "class", (99, 100), &[])).is_err());
    assert!(source_span(&root, &unit("m.py", "K", "function", (50, 50), &[])).is_err());
    assert_eq!(
        body_of(&root, &unit("gone.py", "C", "constant", (9, 9), &[])).unwrap(),
        ""
    );
    assert_eq!(
        body_of(&root, &unit("m.py", "C", "constant", (9, 9), &[]))
            .unwrap()
            .len(),
        16
    );
    std::fs::write(root.join("bad.py"), [0xff_u8]).unwrap();
    assert!(body_of(&root, &unit("bad.py", "C", "constant", (1, 1), &[])).is_err());
}

#[test]
fn each_reason_a_claim_is_owed() {
    let root = fixture("claims-index-owed");
    let q = root.join("research/questions");
    let page = "research/questions/0001-gap.html";
    let r = research_fp(&[page.into()], &q, &mut HashMap::new()).unwrap();
    let mut cur = Cur::default();
    let mk = |k: &str, kind: &str, blocks: &[&str], line: &str, research: &str| {
        row(
            &format!(
                "rust/phases/src/lib.rs::{k}#{}",
                line.split(" - ").next().unwrap()
            ),
            unit("rust/phases/src/lib.rs", k, kind, (10, 10), blocks),
            line,
            research,
        )
    };
    let rows = [
        mk("new", "function", &[], "new - NONE", ""),
        mk("code", "function", &[], "code - NONE", ""),
        mk("ctri", "function", &[], "ctri - NONE", ""),
        mk("touch", "function", &[], "touch - NONE", ""),
        mk("sect", "function", &["b"], "sect - NONE", ""),
        mk("resfull", "function", &[], &format!("resfull - {page}"), &r),
        mk("rests", "function", &[], &format!("rests - {page}"), &r),
        mk("tri", "function", &[], &format!("tri - {page}"), &r),
        mk("ok", "function", &[], "ok - NONE", ""),
    ];
    let code = |k: &str| {
        rows.iter()
            .find(|x| x.key.contains(&format!("::{k}#")))
            .unwrap()
            .code
            .clone()
    };
    let blocks = page_blocks("0001-gap.html", &q, &mut PageMemo::default())
        .unwrap()
        .clone();
    let index = json!({
        "rust/phases/src/lib.rs::code#code": {"code": "x", "claim": "something else"},
        "rust/phases/src/lib.rs::ctri#ctri": {"code": "x", "claim": "ctri - NONE"},
        "rust/phases/src/lib.rs::touch#touch": {"code": code("touch"), "triage": "touched"},
        "rust/phases/src/lib.rs::sect#sect": {"code": code("sect"), "section": "other"},
        "rust/phases/src/lib.rs::resfull#resfull": {"code": code("resfull"), "research": "old"},
        "rust/phases/src/lib.rs::rests#rests": {"code": code("rests"), "research": "old", "pages": {"0001-gap.html": blocks.0}, "rests": ["0001-gap.html:gone"]},
        "rust/phases/src/lib.rs::tri#tri": {"code": code("tri"), "research": "old", "pages": {"0001-gap.html": blocks.0}, "rests": [format!("0001-gap.html:{}", blocks.1[0].0)]},
        "rust/phases/src/lib.rs::ok#ok": {"code": code("ok"), "research": ""},
    });
    for r in rows {
        cur.insert(r);
    }
    let store = obj(&json!({blocks.0.clone(): []}));
    let due = owed(&cur, &obj(&index), Some(&q), Some(&store)).unwrap();
    let got: HashMap<String, String> = due
        .into_iter()
        .map(|(k, w)| {
            (
                k.split("::")
                    .nth(1)
                    .unwrap()
                    .split('#')
                    .next()
                    .unwrap()
                    .to_owned(),
                w,
            )
        })
        .collect();
    for (k, w) in [
        ("new", "new"),
        ("code", "code changed"),
        ("ctri", "code triage"),
        ("touch", "triage touched"),
        ("sect", "section triage"),
        ("resfull", "research changed"),
        ("rests", "rests changed"),
        ("tri", "triage"),
    ] {
        assert_eq!(got.get(k).map(String::as_str), Some(w), "{k}");
    }
    assert!(!got.contains_key("ok"));
    let none = owed(&cur, &obj(&index), None, None).unwrap();
    assert!(none
        .iter()
        .any(|(k, w)| k.contains("::tri#") && w == "research changed"));
    let live = live_rows(
        &cur,
        &obj(
            &json!({"rust/phases/src/lib.rs::ok#ok": {}, "rust/phases/src/lib.rs::ok#u": {"verdict": "UNCLAIMED"}, "gone::x#y": {"verdict": "UNCLAIMED"}, "gone::x#z": {}}),
        ),
    );
    assert_eq!(live.len(), 2);
    assert!(
        claim_rewritten(&json!({"claim": "a"}), "b")
            && !claim_rewritten(&json!({"claim": null}), "b")
            && !claim_rewritten(&json!({}), "b")
    );
}

#[test]
fn a_relabel_alone_owes_nothing_and_answers_its_mislabel() {
    let root = fixture("claims-index-relabel");
    let q = root.join("research/questions");
    let u = unit("rust/phases/src/lib.rs", "GAP", "constant", (10, 10), &[]);
    let body = body_of(&root, &u).unwrap();
    let r = row(
        "rust/phases/src/lib.rs::GAP#gap",
        u,
        "gap - NONE: relabeled",
        "",
    );
    let mut cur = Cur::default();
    cur.insert(r.clone());
    let was = json!({"code": "old", "body": body, "claim": "gap - CONVENTION: relabeled", "verdict": "MISLABELED", "research": ""});
    assert!(owed(
        &cur,
        &obj(&json!({r.key.clone(): was.clone()})),
        Some(&q),
        None
    )
    .unwrap()
    .is_empty());
    assert!(relabel_answered(&was, &r, &root).unwrap());
    let in_step = json!({"code": "old", "body": body, "claim": r.claim.normalized(), "verdict": "IN-STEP", "research": ""});
    assert!(!relabel_answered(&in_step, &r, &root).unwrap());
    assert!(
        owed(
            &cur,
            &obj(&json!({r.key.clone(): {"code": "old", "body": "other"}})),
            Some(&q),
            None
        )
        .unwrap()
        .len()
            == 1
    );
    assert_eq!(
        owed(&cur, &obj(&json!({r.key.clone(): {}})), Some(&q), None).unwrap()[0].1,
        "new"
    );
    // a Rust unit's constant reads recorded on its row (feature 449 T166): the body the same, a value it reads changed is code
    // changed, not a relabel; the same reads, or a row recorded before T166 with none, is the relabel it was
    let mut reading = r.clone();
    let mut u = (*reading.unit).clone();
    u.reads = "now".into();
    reading.unit = std::rc::Rc::new(u);
    let same = json!({"code": "old", "body": body, "claim": reading.claim.normalized(), "verdict": "IN-STEP", "research": ""});
    let mut moved = same.clone();
    moved["reads"] = json!("then");
    let mut kept = same.clone();
    kept["reads"] = json!("now");
    assert!(!relabeled_only(&moved, &reading, &root).unwrap());
    assert!(relabeled_only(&kept, &reading, &root).unwrap());
    assert!(relabeled_only(&same, &reading, &root).unwrap());
}

#[test]
fn a_key_with_no_unit_moves_nowhere_and_a_page_with_no_rests_is_triaged() {
    let root = fixture("claims-index-more");
    let q = root.join("research/questions");
    let mut cur = Cur::default();
    let r = row(
        "nocolon",
        unit("a.rs", "x", "function", (1, 1), &[]),
        "x - research/questions/0001-gap.html",
        "new",
    );
    cur.insert(r.clone());
    assert!(super::moved(&cur, &obj(&json!({"a.rs::x#x": {"code": r.code}}))).is_empty());
    let blocks = page_blocks("0001-gap.html", &q, &mut PageMemo::default())
        .unwrap()
        .clone();
    let was = json!({"code": r.code, "research": "old", "pages": {"0001-gap.html": blocks.0}});
    let store = obj(&json!({blocks.0.clone(): []}));
    let due = owed(&cur, &obj(&json!({"nocolon": was})), Some(&q), Some(&store)).unwrap();
    assert_eq!(due[0].1, "triage");
}

// 0027 as `off_the_dike`'s account cites it, a page its backing never names.
const DIKES: &str = "research/questions/0027-polder-dikes.drawing.html";

#[test]
fn an_edit_of_a_page_a_claim_cites_only_in_its_account_owes_the_claim() {
    // 449 T249: off_the_dike's claims cited 0027 in their accounts, backed by 0019 and 0081 alone; an edit of 0027 owed no claim
    let page = |text: &str| format!("<h2 id=\"polder-dikes\">Polder dikes</h2>\n<p>{text}</p>\n");
    let root = crate::claims::tests::fixture_with("claims-index-cited", &|r| {
        put(r, DIKES, &page("The dike is 12 ft broad."));
    });
    let q = root.join("research/questions");
    let mut u = unit(
        "rust/phases/src/driver/polder.rs",
        "off_the_dike",
        "function",
        (1, 1),
        &[],
    );
    let line = format!("straight at the widest - research/questions/0001-gap.html: the village off its dike; {DIKES}: the face pushed out");
    u.claims = vec![parse_claim(&line).unwrap()];
    let cur = super::rows_of(vec![(u.clone(), Vec::new())], &q).unwrap();
    let row = cur.iter().next().unwrap().clone();
    let mut memo = PageMemo::default();
    let gap = page_blocks("0001-gap.html", &q, &mut memo).unwrap().clone();
    let dikes = page_blocks("0027-polder-dikes.drawing.html", &q, &mut memo)
        .unwrap()
        .clone();
    let rest = format!("0027-polder-dikes.drawing.html:{}", dikes.1[0].0);
    let was = json!({"code": row.code, "research": row.research, "pages": {"0001-gap.html": gap.0, "0027-polder-dikes.drawing.html": dikes.0}, "rests": [rest]});
    let index = obj(&json!({row.key.clone(): was}));
    let store = obj(&json!({gap.0.clone(): [], dikes.0.clone(): []}));
    let before = owed(&cur, &index, Some(&q), Some(&store)).unwrap();
    assert!(before.is_empty(), "{before:?}");
    put(&root, DIKES, &page("The dike is 20 ft broad."));
    let cur = super::rows_of(vec![(u, Vec::new())], &q).unwrap();
    let due = owed(&cur, &index, Some(&q), Some(&store)).unwrap();
    let why: Vec<&str> = due.iter().map(|(_, w)| w.as_str()).collect();
    assert_eq!(why, ["rests changed"]);
}

const MAG: &str = "research/questions/0090-magistrates-compounds-jinya-and-yamen.drawing.html";
const WELLS: &str = "research/questions/0196-communal-wells-ido.drawing.html";
// The 12 claims 451 T192's sample named: label, class, drawing page, the item named.
const SAMPLE: [(&str, &str, &str, &str); 12] = [
    (
        "divider gate on the axis",
        "GUESS",
        MAG,
        "middle-gate-behind-hall",
    ),
    (
        "well curb size about 4 ft",
        "GUESS",
        WELLS,
        "curb-s-exact-size",
    ),
    (
        "well gear about three in four by the water's depth",
        "GUESS",
        WELLS,
        "about-three-wells-four",
    ),
    (
        "well depth by the ground",
        "GUESS",
        WELLS,
        "valley-shallow-upland-deep",
    ),
    (
        "an indoor well hangs its pulley from the beams",
        "GUESS",
        WELLS,
        "well-indoors-kitchen-s",
    ),
    (
        "a roof over about one well in three",
        "GUESS",
        WELLS,
        "roof-one-well-in-three",
    ),
    (
        "posting wealth knob",
        "GUESS",
        MAG,
        "poor-office-drawn-poor",
    ),
    (
        "no well at a hilltop shrine",
        "GUESS",
        WELLS,
        "hilltop-shrine-no-well",
    ),
    (
        "water depth from the landform",
        "GUESS",
        WELLS,
        "valley-shallow-upland-deep",
    ),
    (
        "an indoor well's gear",
        "GUESS",
        WELLS,
        "well-indoors-kitchen-s",
    ),
    (
        "the middle gate beside the office hall",
        "DEVIATION",
        MAG,
        "middle-gate-beside-hall",
    ),
    (
        "water depth from the landform",
        "GUESS",
        WELLS,
        "valley-shallow-upland-deep",
    ),
];

// Feature 451 T204: the 12 claims 451 T192's sample named (10 doc sections, 2 Rust items; GUESS or DEVIATION on the drawing pages of
// 0090 and 0196), each recorded before it named its item, so the stored claim holds its class word: naming the item, the class kept,
// owes nothing, where all 12 owed `code changed`; the class changed with the naming, or the account, still owes.
#[test]
fn naming_the_item_of_a_classed_claim_owes_nothing() {
    let root = fixture("claims-index-relabel");
    let q = root.join("research/questions");
    let u = unit("rust/phases/src/lib.rs", "GAP", "constant", (10, 10), &[]);
    let body = body_of(&root, &u).unwrap();
    let key = "rust/phases/src/lib.rs::GAP#gap";
    let was_of = |line: &str| json!({"code": "old", "body": body, "claim": parse_claim(line).unwrap().normalized(), "verdict": "IN-STEP", "research": ""});
    let owes = |claim_row: &Row, was: &Value| {
        let mut cur = Cur::default();
        cur.insert(claim_row.clone());
        owed(&cur, &obj(&json!({key: was.clone()})), Some(&q), None).unwrap()
    };
    // a doc section's claim (10 of the 12) stores no body and no claim: its code is the claim alone
    let section = unit(
        "docs/guidance/maps/buildings.md",
        "Wells",
        "section",
        (1, 1),
        &[],
    );
    let section_was =
        |line: &str| json!({"code": section.code(&parse_claim(line).unwrap()), "research": ""});
    for (label, class, page, id) in SAMPLE {
        let before = format!("{label} - {class} {page}: as drawn");
        let named = format!("{label} - {class} {page}#{id}: as drawn");
        let was = was_of(&before);
        let named_row = row(key, u.clone(), &named, "");
        assert!(relabeled_only(&was, &named_row, &root).unwrap(), "{label}");
        assert!(owes(&named_row, &was).is_empty(), "{label}");
        let doc = row(key, section.clone(), &named, "");
        assert!(owes(&doc, &section_was(&before)).is_empty(), "{label}");
    }
    let before = format!("gear - GUESS {WELLS}: as drawn");
    let was = was_of(&before);
    for changed in [
        format!("gear - DEVIATION {WELLS}#x: as drawn"),
        format!("gear - {WELLS}#x: as drawn"),
        format!("gear - GUESS {WELLS}#x: drawn otherwise"),
    ] {
        let named_row = row(key, u.clone(), &changed, "");
        let relabel = relabeled_only(&was, &named_row, &root).unwrap();
        assert!(!relabel, "{changed}");
        assert_eq!(owes(&named_row, &was).len(), 1, "{changed}");
        let doc = row(key, section.clone(), &changed, "");
        assert_eq!(owes(&doc, &section_was(&before)).len(), 1, "{changed}");
    }
}

// Feature 451 T213 (the cascade test's T400 miss, `emit.rs::grounds#office front, residence rear`): a MISLABELED claim whose body is
// unchanged passes as relabeled only where its backing alone changed - the class or the question cited, its account kept; an account
// restated with the relabel is owed its check, as any claim's would be. A row storing no claim is no relabel.
#[test]
fn a_mislabeled_claim_s_restated_account_is_owed() {
    let root = fixture("claims-index-relabel");
    let q = root.join("research/questions");
    let u = unit("rust/phases/src/lib.rs", "GAP", "constant", (10, 10), &[]);
    let body = body_of(&root, &u).unwrap();
    let key = "rust/phases/src/lib.rs::GAP#gap";
    let was = json!({"code": "old", "body": body, "claim": format!("gap - DEVIATION {WELLS}: the court north"), "verdict": "MISLABELED", "research": ""});
    let owes = |line: &str| {
        let r = row(key, u.clone(), line, "");
        let mut cur = Cur::default();
        cur.insert(r.clone());
        let n = owed(&cur, &obj(&json!({key: was.clone()})), Some(&q), None)
            .unwrap()
            .len();
        (n, relabel_answered(&was, &r, &root).unwrap())
    };
    // the prescribed relabel: the class flipped, or the question cited changed, the account word for word
    assert_eq!(owes(&format!("gap - {WELLS}: the court north")), (0, true));
    assert_eq!(owes("gap - CONVENTION: the court north"), (0, true));
    // the account restated with it, or on its own: owed, and no relabel answers the MISLABELED verdict
    assert_eq!(
        owes(&format!("gap - {WELLS}: the residence behind")),
        (1, false)
    );
    assert_eq!(
        owes(&format!("gap - DEVIATION {WELLS}: the residence behind")),
        (1, false)
    );
    assert_eq!(owes(&format!("gap - {WELLS}")), (1, false));
    let mut bare = was.clone();
    bare.as_object_mut().unwrap().remove("claim");
    let r = row(
        key,
        u.clone(),
        &format!("gap - {WELLS}: the court north"),
        "",
    );
    assert!(!relabeled_only(&bare, &r, &root).unwrap());
}

// Feature 451 T221 (the shrine-tree trio and `audit/palette.rs`, `make claims-report` of 2026-11-24: four MISLABELED lines printed
// beside `owed 0`, each claim corrected since its verdict). A finding's row keeps the claim as it was said, class word and all, and its
// unit's claim labels: a relabel the fingerprint cannot see - a claim on a tagged item drops its class word - answers its MISLABELED
// verdict, a unit that gained a claim since owes the finding again, and a MISLABELED claim that only named its item stands.
#[test]
fn a_corrected_claim_s_finding_is_answered_or_owed_again() {
    let root = fixture("claims-index-relabel");
    let q = root.join("research/questions");
    let u = unit("rust/phases/src/lib.rs", "GAP", "constant", (10, 10), &[]);
    let body = body_of(&root, &u).unwrap();
    let key = "rust/phases/src/lib.rs::GAP#gap";
    let read = |line: &str, was: &Value| {
        let r = row(key, u.clone(), line, "");
        let mut cur = Cur::default();
        cur.insert(r.clone());
        let index = obj(&json!({key: was.clone()}));
        (
            owed(&cur, &index, Some(&q), None).unwrap().len(),
            relabel_answered(was, &r, &root).unwrap(),
            super::answered(&cur, &index, &root).unwrap().len(),
        )
    };
    // the trio: judged MISLABELED citing the page as a finding, relabeled a GUESS on the page's tagged item - the stored claim and the
    // fingerprint read the same before and after
    let then = parse_claim(&format!("gap - {WELLS}: beside one tree")).unwrap();
    let now = format!("gap - GUESS {WELLS}#tree: beside one tree");
    let now_row = row(key, u.clone(), &now, "");
    let mut was = json!({"code": now_row.code, "body": body, "claim": then.normalized(), "verdict": "MISLABELED", "research": "",
        "said": then.unanchored(), "siblings": super::siblings_of(&now_row.unit)});
    assert_eq!(then.normalized(), now_row.claim.normalized());
    assert_eq!(read(&now, &was), (0, true, 1));
    // the claim as it was judged, and the claim with its item named and nothing else: the finding stands
    assert_eq!(
        read(&format!("gap - {WELLS}: beside one tree"), &was),
        (0, false, 0)
    );
    assert_eq!(
        read(&format!("gap - {WELLS}#tree: beside one tree"), &was),
        (0, false, 0)
    );
    // a row recorded before T221 kept no such line: a class word its fingerprint drops cannot be told from the one it was judged
    // with, so it stands until it is judged again
    was.as_object_mut().unwrap().remove("said");
    assert_eq!(read(&now, &was), (0, false, 0));
    // naming the item of a MISLABELED claim, its class kept, answered the verdict before T221 (the stored claim read rewritten)
    let classed = parse_claim(&format!("gap - GUESS {WELLS}: beside one tree")).unwrap();
    let old = json!({"code": "old", "body": body, "claim": classed.normalized(), "verdict": "MISLABELED", "research": ""});
    assert_eq!(read(&now, &old), (0, false, 0));
    // palette.rs: the claim as judged, its unit given the claims the finding asked for - owed again; an IN-STEP row is not
    let mut grown = u.clone();
    grown.claims = vec![
        then.clone(),
        parse_claim("kura - GUESS: a storehouse drawn as a kura").unwrap(),
    ];
    let owes = |verdict: &str, siblings: Option<String>| {
        let r = row(key, grown.clone(), &then.line, "");
        let mut was = json!({"code": r.code, "body": body, "claim": then.normalized(), "verdict": verdict, "research": ""});
        if let Some(s) = siblings {
            was["siblings"] = json!(s);
        }
        let mut cur = Cur::default();
        cur.insert(r);
        owed(&cur, &obj(&json!({key: was})), Some(&q), None).unwrap()
    };
    let alone = super::siblings_of(&u);
    assert_eq!(
        owes("MISLABELED", Some(alone.clone())),
        [(key.to_owned(), super::SIBLINGS.to_owned())]
    );
    assert!(owes("MISLABELED", Some(super::siblings_of(&grown))).is_empty());
    assert!(owes("MISLABELED", None).is_empty());
    assert!(owes("IN-STEP", Some(alone)).is_empty());
    // 417 T33's kind (feature 451 T220): a `fix: code` drift judged against an engine that has since moved is owed again
    let known = |drawn: &str| {
        let r = row(key, u.clone(), &then.line, "");
        let was = json!({"code": r.code, "body": body, "claim": then.normalized(), "verdict": "DRIFTED", "research": "",
            "note": "known (417 T33): the porch is drawn 8 by 6 ft; fix: code; effect: a short porch", "drawn": drawn});
        let mut cur = Cur::default();
        cur.insert(r);
        owed(&cur, &obj(&json!({key: was})), Some(&q), None).unwrap()
    };
    assert!(known(&super::super::drawn::drawn_by(&root)).is_empty());
    assert_eq!(
        known("an engine since changed"),
        [(key.to_owned(), super::super::drawn::DRAWN.to_owned())]
    );
}

// 500 T03: a block's curly quotation is written as itself, as the index is, so the house-style delta check reads the record's
// quotation as one (an escaped `\u201c` left a British word quoted in a why.md a finding in `docs/process/claims-blocks.json`).
#[test]
fn the_store_keeps_a_block_s_quotation_marks() {
    let dir = crate::checks::scratch("claims-store-quotes");
    let path = dir.join("docs/process/claims-blocks.json");
    let store: super::Store =
        Map::from_iter([("ab12".to_owned(), json!("the “Centre Works” compiler"))]);
    super::save_store(&path, &store).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert_eq!(text, "{\n\"ab12\": \"the “Centre Works” compiler\"\n}\n");
    assert_eq!(load_map(&path).unwrap(), store);
}
