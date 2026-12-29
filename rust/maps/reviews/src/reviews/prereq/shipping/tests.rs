// The push's one reading of every owed unit, on scratch repositories.

use serde_json::json;

use super::super::super::tests::{bare, map, put, sheet};
use super::super::content_key;
use super::*;

fn unit(check: &str, subject: &str, on: &str) -> Unit {
    Unit {
        check: check.to_owned(),
        subject: subject.to_owned(),
        on: on.to_owned(),
        occasion: "a new sheet".to_owned(),
    }
}

// Every state a unit can be in when the gate asks, one line each in the units' order: a column read wrong would ship a sheet no review
// read, or refuse one that was reviewed.
// Asserts REVIEW_OWED_ON_OCCASION.ships_on_verdict.
#[test]
fn a_line_a_unit_says_its_map_its_verdict_and_whether_it_is_carried() {
    let r = bare("shipping");
    sheet(&r, "pool", "c", &["gate"]);
    map(&r, "pool", "m", &["well"]);
    let (c, m) = (content_key(&r, "c"), content_key(&r, "m"));
    let record = |unit: &str, verdict: &str, key: &str| {
        put(
            &r,
            &format!(".git/review-verdicts/{unit}.json"),
            &json!({"verdict": verdict, "engine_key": "K0", "content_key": key}).to_string(),
        );
    };
    record("building-review--c", "PASS", &c);
    record("glyph-check--gate--c", "NEEDS-WORK", "another");
    record("settlement-review--m", "NOT-REVIEWABLE", &m);
    // a record that cannot be read, and a unit whose size is asked of no one map
    put(&r, ".git/review-verdicts/glyph-check--well--m.json", "{");
    // the review tree's snapshot is what its review read, whatever the sheet holds now
    let snap = ".git/review-snapshot/glyph-check--wall--c";
    put(
        &r,
        &format!("{snap}/tree.json"),
        &json!({"commit": "c1", "key": "K1", "tree": "/r", "on": "c"}).to_string(),
    );
    put(&r, &format!("{snap}/clone/c.svg"), "<svg/>");
    let copy = folder_key(&r.join(snap).join("clone"), "c");
    record("glyph-check--wall--c", "PASS", &copy);
    let units = [
        unit("building-review", "c", "c"),
        unit("glyph-check", "gate", "c"),
        unit("glyph-check", "wall", "c"),
        unit("glyph-check", "well", "m"),
        unit("settlement-review", "m", "m"),
        unit("size-audit", "side gate", "gone"),
    ];
    let sheet_kind = walk(&r).folder("c").unwrap().kind.tag();
    let want = format!(
        "building-review--c\t{sheet_kind}\tPASS\tK0\t{c}\tyes\ta new sheet\n\
         glyph-check--gate--c\t{sheet_kind}\tNEEDS-WORK\tK0\t{c}\tno\ta new sheet\n\
         glyph-check--wall--c\t{sheet_kind}\tPASS\tK0\t{copy}\tyes\ta new sheet\n\
         glyph-check--well--m\thamlet\t-\t-\t{m}\tno\ta new sheet\n\
         settlement-review--m\thamlet\tNOT-REVIEWABLE\tK0\t{m}\tno\ta new sheet\n\
         size-audit--side-gate\t-\tnone\t-\t-\tno\ta new sheet\n"
    );
    assert_eq!(rows(&r, &units), want);
}
