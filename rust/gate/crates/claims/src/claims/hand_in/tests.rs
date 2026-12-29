// The claims gate on a hand-in's tree: every claim recorded on `origin/main`, another task's staged work committed above it as the
// hand-in's base, and the builder's work applied on that base, uncommitted.

use std::path::Path;

use crate::claims::carry::touches_engine;
use crate::claims::report::delta_form_problems;
use crate::claims::tests::{claims, commit_as_origin, fixture, record_all, split_buildings};
use crate::claims::units::Unit;
use karo_gate_core::ci::fixtures::{commit_all, git, put};

const LIB: &str = "rust/phases/src/lib.rs";
const METHOD: &str = "rust/phases/src/lib.rs::Thing.m#method guess";
const REACH: &str = "rust/phases/src/lib.rs::reach#reach";

fn edit(root: &Path, from: &str, to: &str) {
    let text = std::fs::read_to_string(root.join(LIB)).unwrap();
    assert!(text.contains(from));
    put(root, LIB, &text.replace(from, to));
}

// A tree where another task's staged work changed `Thing.m`'s code, so that its claim is owed, and the builder's work changed `reach`'s.
// Returns the tree's root and the hand-in's base.
fn staged_below(tag: &str) -> (karo_os::tempdir::TempDir, String) {
    let root = fixture(tag);
    record_all(&root);
    commit_as_origin(&root, "recorded");
    edit(&root, "a[1] + 42", "a[1] + 43");
    commit_all(&root, "another task's staged batch");
    let base = git(&root, &["rev-parse", "HEAD"]).trim().to_owned();
    edit(&root, "x + GAP + y", "x + GAP + y * 1.0");
    (root, base)
}

// What `claims gate` refuses as owed, and all it says, given `top`: `--delta-base=...`, or nothing for a call that names no base.
fn refused(root: &Path, top: &[&str]) -> (Vec<String>, String) {
    let mut args = top.to_vec();
    args.push("gate");
    let out = claims(root, &args).stdout;
    let lines = out
        .lines()
        .filter_map(|l| l.strip_prefix("claims-gate: REFUSED owed ("))
        .map(|l| l.split_once("): ").unwrap().1.to_owned())
        .collect();
    (lines, out)
}

// A claim owed by other staged work is not refused at a hand-in but said to be the landing's, and one the work touches is refused there.
// Both are refused at a landing, which names no base, an empty one, or one that names no commit.
#[test]
fn at_a_hand_in_only_the_claims_its_work_touches_are_refused_owed() {
    // Asserts RESEARCH_CLAIMS_CHECKED.hand_in_own_claims.
    let (root, base) = staged_below("claims-hand-in-owed");
    let given = format!("--delta-base={base}");
    let (owed, out) = refused(&root, &[&given]);
    assert_eq!(owed, vec![REACH.to_owned()], "{out}");
    let lane = format!("claims-gate: pre-existing: owed below the hand-in base, the landing's to ask (461 T40; code triage): {METHOD}");
    assert!(out.contains(&lane), "{out}");
    assert!(!out.contains("pre-existing: owed ("), "{out}");
    for top in [&[][..], &["--delta-base="], &["--delta-base=no-such-rev"]] {
        let (owed, out) = refused(&root, top);
        assert_eq!(owed, vec![METHOD.to_owned(), REACH.to_owned()], "{out}");
    }
}

// A claim owed at the base that the work touches again is the builder's, and so is one that the work adds.
#[test]
fn a_claim_owed_at_the_base_and_touched_by_the_work_is_the_builder_s() {
    // Asserts RESEARCH_CLAIMS_CHECKED.hand_in_own_claims.
    let (root, base) = staged_below("claims-hand-in-touched");
    edit(&root, "a[1] + 43", "a[1] + 44");
    edit(
        &root,
        "pub fn helper() -> u32 {",
        "// Research: helped - GUESS: one\npub fn helper() -> u32 {",
    );
    let (owed, out) = refused(&root, &[&format!("--delta-base={base}")]);
    let all = [METHOD, "rust/phases/src/lib.rs::helper#helped", REACH].map(str::to_owned);
    assert_eq!(owed, all, "{out}");
}

// The claims of a procedure section whose text the work edits are the builder's, the document whole or split into parts; those of a section
// that other staged work edited are the landing's. A section's claim is fingerprinted by its own line alone, so its code does not move.
#[test]
fn a_section_the_work_edits_is_the_builder_s_and_one_edited_below_it_the_landing_s() {
    // Asserts RESEARCH_CLAIMS_CHECKED.hand_in_own_claims.
    const WHOLE: &str = "map-data/buildings/drawing.md";
    const PART: &str = "map-data/buildings/drawing/part-1.md";
    let height = "map-data/buildings/drawing.md::Walls#wall height".to_owned();
    for (tag, doc) in [("claims-hand-in-doc", WHOLE), ("claims-hand-in-part", PART)] {
        let root = fixture(tag);
        if doc == PART {
            split_buildings(&root);
        }
        record_all(&root);
        commit_as_origin(&root, "recorded");
        let base = git(&root, &["rev-parse", "HEAD"]).trim().to_owned();
        let text = std::fs::read_to_string(root.join(doc)).unwrap();
        let edited = text.replace("Walls stand.", "Walls lean.");
        assert_ne!(edited, text);
        put(&root, doc, &edited);
        let (owed, out) = refused(&root, &[&format!("--delta-base={base}")]);
        assert!(owed.contains(&height), "{doc}: {out}");
        commit_all(&root, "the same edit, staged by another task");
        let below = git(&root, &["rev-parse", "HEAD"]).trim().to_owned();
        let (owed, out) = refused(&root, &[&format!("--delta-base={below}")]);
        assert!(owed.is_empty() && out.contains(&height), "{doc}: {out}");
    }
}

// Against the base that a hand-in names, another task's staged engine code is not counted as the work's, and a fault of form is reported
// only in the work's own files.
#[test]
fn at_a_hand_in_the_engine_and_the_form_problems_are_the_work_s() {
    let root = fixture("claims-hand-in-delta");
    edit(&root, "a[1] + 42", "a[1] + 43");
    put(&root, "a.rs", "x\n");
    commit_all(&root, "another task's staged batch");
    let base = git(&root, &["rev-parse", "HEAD"]).trim().to_owned();
    put(&root, "b.rs", "x\n");
    let at = |f: &dyn Fn() -> bool| karo_gate_core::delta_base::with(&base, f);
    assert!(touches_engine(&root));
    assert!(!at(&|| touches_engine(&root)));
    let bad = |path: &str| Unit {
        path: path.into(),
        qualname: "a".into(),
        kind: "function".into(),
        lineno: 1,
        end_lineno: 1,
        claims: Vec::new(),
        inherited: false,
        core: String::new(),
        errors: vec!["bad".into()],
        names: Vec::new(),
        blocks: Vec::new(),
        reads: String::new(),
    };
    let pairs = vec![(bad("a.rs"), Vec::new()), (bad("b.rs"), Vec::new())];
    let file = |p: &[String]| p.iter().map(|x| x[..4].to_owned()).collect::<Vec<_>>();
    assert_eq!(file(&delta_form_problems(&root, &pairs)), ["a.rs"]);
    let work = karo_gate_core::delta_base::with(&base, || delta_form_problems(&root, &pairs));
    assert_eq!(file(&work), ["b.rs"]);
}

// A section's `fix: code` finding, owed because the engine moved, is the landing's where the work leaves the engine as the base held it and
// the builder's where the work moved it. The engine is compared once for all such claims, and not at all for a claim owed for another
// reason.
#[test]
fn a_claim_owed_because_the_engine_moved_is_the_builder_s_only_where_the_work_moved_it() {
    // Asserts RESEARCH_CLAIMS_CHECKED.hand_in_own_claims.
    use std::rc::Rc;

    use super::{split, Base};
    use crate::claims::drawn::DRAWN;
    use crate::claims::grammar::parse_claim;
    use crate::claims::index::{Cur, Index, Row};

    let claim = parse_claim("porch - GUESS: drawn 8 by 6 ft").unwrap();
    let unit = Unit {
        path: "map-data/buildings/drawing.md".into(),
        qualname: "Genkan".into(),
        kind: "section".into(),
        lineno: 1,
        end_lineno: 2,
        claims: Vec::new(),
        inherited: false,
        core: "core".into(),
        errors: Vec::new(),
        names: Vec::new(),
        blocks: Vec::new(),
        reads: String::new(),
    };
    let mut cur = Cur::default();
    for key in [
        "map-data/buildings/drawing.md::Genkan#porch",
        "map-data/buildings/drawing.md::Genkan#other",
    ] {
        cur.insert(Row {
            key: key.into(),
            code: unit.code(&claim),
            unit: Rc::new(unit.clone()),
            claim: claim.clone(),
            research: String::new(),
        });
    }
    let index = Index::new();
    let tree = |tag: &str, genkan: &str| {
        let root = crate::checks::scratch(tag);
        put(
            &root,
            "rust/building_maps/src/compound/layout.rs",
            &format!("const GENKAN: (f64, f64) = {genkan};\n"),
        );
        root
    };
    let at_base = tree("claims-hand-in-drawn-base", "(8.0, 6.0)");
    let base = Base {
        rows: &cur,
        index: &index,
        tree: &at_base,
    };
    let due = || {
        vec![
            (
                "map-data/buildings/drawing.md::Genkan#porch".to_owned(),
                DRAWN.to_owned(),
            ),
            (
                "map-data/buildings/drawing.md::Genkan#other".to_owned(),
                DRAWN.to_owned(),
            ),
            (
                "map-data/buildings/drawing.md::Genkan#gone".to_owned(),
                "code changed".to_owned(),
            ),
        ]
    };
    let gone = vec![due().remove(2)];
    let kept = tree("claims-hand-in-drawn-kept", "(8.0, 6.0)");
    assert_eq!(
        split(&kept, due(), &cur, &index, &base),
        (gone.clone(), due()[..2].to_vec())
    );
    let moved = tree("claims-hand-in-drawn-moved", "(12.0, 9.0)");
    assert_eq!(
        split(&moved, due(), &cur, &index, &base),
        (due(), Vec::new())
    );
}

const BOUND_ONE: &str = "rust/phases/src/lib.rs::reach#reach";

// What one case changes of the claim's row and its unit.
type Edit = fn(&mut crate::claims::index::Row, &mut Unit);

// The claim of [`a_claim_the_work_moves_in_any_one_thing_an_owed_reason_reads_is_the_builder_s`] as the base held it, `edit` applied.
fn reach_row(edit: Edit) -> crate::claims::index::Row {
    use crate::claims::grammar::parse_claim;

    let claim = parse_claim("reach - GUESS: within the gap").unwrap();
    let mut unit = Unit {
        path: "rust/phases/src/lib.rs".into(),
        qualname: "reach".into(),
        kind: "function".into(),
        lineno: 1,
        end_lineno: 2,
        claims: vec![claim.clone()],
        inherited: false,
        core: "core".into(),
        errors: Vec::new(),
        names: Vec::new(),
        blocks: Vec::new(),
        reads: "GAP".into(),
    };
    let mut row = crate::claims::index::Row {
        key: BOUND_ONE.into(),
        code: "code".into(),
        unit: std::rc::Rc::new(unit.clone()),
        claim,
        research: "research".into(),
    };
    edit(&mut row, &mut unit);
    row.unit = std::rc::Rc::new(unit);
    row
}

// A claim owed at the base is the landing's only where the work leaves it as the base held it in everything that can make a claim owed: its
// code, its text, its section's text, its research, the constants its unit reads, its unit's other claims and its index row. Moving any
// one of them makes it the builder's.
#[test]
fn a_claim_the_work_moves_in_any_one_thing_an_owed_reason_reads_is_the_builder_s() {
    // Asserts RESEARCH_CLAIMS_CHECKED.hand_in_own_claims.
    use super::{split, Base};
    use crate::claims::grammar::parse_claim;
    use crate::claims::index::{Cur, Index, Row};

    let one = |r: Row| {
        let mut cur = Cur::default();
        cur.insert(r);
        cur
    };
    let indexed = |code: &str| {
        let mut index = Index::new();
        index.insert(BOUND_ONE.into(), serde_json::json!({ "code": code }));
        index
    };
    let (at_base, base_index) = (one(reach_row(|_, _| {})), indexed("code"));
    let nowhere = Path::new("/nonexistent");
    let base = Base {
        rows: &at_base,
        index: &base_index,
        tree: nowhere,
    };
    let due = vec![(BOUND_ONE.to_owned(), "code triage".to_owned())];
    let builders = (due.clone(), Vec::new());
    let moved: [(&str, Edit); 6] = [
        ("code", |r, _| r.code = "code moved".into()),
        ("claim text", |r, _| {
            r.claim = parse_claim("reach - GUESS: past the gap").unwrap();
        }),
        ("research", |r, _| r.research = "research moved".into()),
        ("section text", |_, u| u.core = "section moved".into()),
        ("constant reads", |_, u| u.reads = "GAP, FAR".into()),
        ("other claims", |_, u| {
            u.claims.push(parse_claim("far - GUESS: one").unwrap());
        }),
    ];
    for (what, edit) in moved {
        let now = one(reach_row(edit));
        let got = split(nowhere, due.clone(), &now, &base_index, &base);
        assert_eq!(got, builders, "{what}");
    }
    let now = one(reach_row(|_, _| {}));
    let answered = indexed("answered");
    assert_eq!(
        split(nowhere, due.clone(), &now, &answered, &base),
        builders
    );
    assert_eq!(
        split(nowhere, due.clone(), &now, &base_index, &base),
        (Vec::new(), due)
    );
}
