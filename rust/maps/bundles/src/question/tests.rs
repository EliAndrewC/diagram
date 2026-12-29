// What a question to the round arbiter is given, on a scratch repository.

use karo_gate_core::ci::fixtures::put;
use karo_gate_core::record::bundle::tests::held as scratch;

use super::*;

#[test]
fn a_question_names_a_route_claims_and_a_fit_failure() {
    let root = scratch("question-claims");
    let file = |name: &str, text: &str| (name.to_owned(), text.to_owned());
    let (a, b) = (
        file("/e/route-a.txt", "the route"),
        file("/e2/route-a.txt", "the pool held"),
    );
    assert!(pool_unstated("which word?", &[]).is_empty());
    assert_eq!(
        pool_unstated("does the route regress the maps?", &[a.clone()]),
        vec![
            "the question names a route or a regression and states no pool result",
            &format!("{}: a route's evidence states no pool result", a.0)
        ]
    );
    assert!(pool_unstated("does the route regress the maps?", &[b]).is_empty());
    // a question that names the map data's folder is one of the maps
    let why = "does the route change map-data/knobs.json?";
    assert!(!pool_unstated(why, std::slice::from_ref(&a)).is_empty());
    // the claims the section reads are a Rust file's
    put(&root, "rust/phases/src/lib.rs", "impl Mod {\n    // Research: cap - research/questions/0094-trade.html: ROUND_CAP is 12 ft\n    pub const ROUND_CAP: u32 = 12;\n}\n\n// Research: o - GUESS: about 3 households\npub fn other() {}\n\n// Research: t - CONVENTION: nothing named\npub struct Third;\n");
    put(
        &root,
        "docs/generated/claims-index.json",
        "{\"rust/phases/src/lib.rs::Mod.ROUND_CAP#cap\": {\"verdict\": \"IN-STEP\"}}\n",
    );
    assert!(claims_section(&root, &["nothing named here".to_owned()])
        .unwrap()
        .is_empty());
    let got = claims_section(
        &root,
        &["Is `ROUND_CAP` 12 ft, or 3 households, or 99 px?".to_owned()],
    )
    .unwrap();
    assert!(got[0].contains("- `rust/phases/src/lib.rs::Mod.ROUND_CAP#cap` - a research page: `cap - research/questions/0094-trade.html: ROUND_CAP is 12 ft` (last verdict IN-STEP)") && got[0].contains("- `3 households`: `rust/phases/src/lib.rs::other#o` - GUESS: `o - GUESS: about 3 households` (last verdict none)") && got[0].contains("- `99 px`: no claim states it"), "{got:?}");
    assert!(claims_section(&root, &["`Nothing`".to_owned()])
        .unwrap()
        .is_empty());
    let said = refusal(why, &[a]);
    let held_2 = said.contains("states no pool result. Roll the pool under every route");
    assert!(held_2, "{said}");
    assert_eq!(refusal("which word?", &[]), "");
    let both = sections(&root, &["two knots here, at 12 ft".to_owned()]).unwrap();
    let held_3 =
        both[0].starts_with("## The room table") && both[1].starts_with("## The numbers it names");
    assert!(held_3, "{both:?}");
    assert!(sections(&root, &[]).unwrap().is_empty());
}

#[test]
fn a_claim_with_no_index_is_shown() {
    let root = scratch("question-no-index");
    put(&root, "rust/phases/src/lib.rs", "impl Mod {\n    // Research: cap - research/questions/0094-trade.html: ROUND_CAP is 12 ft\n    pub const ROUND_CAP: u32 = 12;\n}\n");
    let got = claims_section(&root, &["the ROUND_CAP of it".to_owned()]).unwrap();
    assert!(got[0].contains("ROUND_CAP"), "{got:?}");
}
