// The ties that came onto `develop` between two looks, in a made-up project that bakes cakes.

use karo_gate_split::sides::Side;
use karo_lane_facts::watch_filing;
use serde_json::{json, Value};

use super::super::{git, line, new_ties, rows};
use super::World;

const TIN: &str = "tools/tin.rs";

fn bakery(tag: &str) -> World {
    let w = World::new(tag);
    let [factory, project, settings] = [0, 1, 2].map(|n| Side::ALL[n].name());
    let sides = format!(
        r#"{{"{factory}": ["tools/"], "{project}": ["cakes/"], "{settings}": [".settings/"]}}"#
    );
    w.file(".settings/split/sides.json", &sides);
    w.file(".settings/split/by-hand.json", "[]");
    w.file(".settings/split/words.json", r#"{"cakes": ["marzipan"]}"#);
    w.file(TIN, "// marzipan stood\n");
    w.commit("the bakery");
    w
}

// Would catch a tie that landed past the step unseen, filed without the commit that added it, filed again by the next look, or one that stood filed.
// Asserts MAP_DECISIONS_MARKED_APART.new_tie_refused.
#[test]
fn a_tie_past_the_step_is_filed_once_with_its_commit() {
    let w = bakery("pace-ties");
    let filed = || watch_filing::waiting(&w.place.common);
    let first = w.look("2026-12-26T00:00:00Z");
    assert_eq!((&first["ties"]["new"], filed().len()), (&json!([]), 0));
    w.file(TIN, "// marzipan stood\n// marzipan came\n");
    w.commit("past the step");
    let tip = || git(&w.place.tree, &["rev-parse", "HEAD"]).unwrap();
    let by = tip();
    w.file(TIN, "// tin\n// marzipan stood\n// marzipan came\n");
    w.file("shelf/a.sh", "ls\n");
    w.commit("a line above");
    let new = tip();
    let look = w.look("2026-12-26T04:00:00Z");
    let wanted = [
        format!(
            "tools/tin.rs:3: names the project's `marzipan`, by {}",
            by.trim()
        ),
        format!(
            "shelf/a.sh: a new code file that .settings/split/ puts on no side, by {}",
            new.trim()
        ),
    ];
    assert_eq!(look["ties"]["new"], json!(wanted));
    let task = &filed()[0];
    assert!(
        task.first && task.title.starts_with("2 new tie(s)"),
        "{task:?}"
    );
    assert!(
        wanted.iter().all(|l| task.note.contains(l)),
        "{}",
        task.note
    );
    assert!(line(rows(&w.place.common).last().unwrap()).contains("  new-ties 2"));
    let next = w.look("2026-12-26T08:00:00Z");
    assert_eq!((&next["ties"]["new"], filed().len()), (&json!([]), 1));
}

// Would catch a tie that landed before the first look never filed, and one filed twice where a look is cut off after its filing and `develop` moves on.
// Asserts MAP_DECISIONS_MARKED_APART.new_tie_refused.
#[test]
fn a_look_cut_off_after_its_filing_files_the_same_ties_once() {
    let w = World::new("pace-ties-cut");
    let sides = format!(r#"{{"{}": ["tools/"]}}"#, Side::ALL[0].name());
    w.file(".settings/split/by-hand.json", "[]");
    w.file(".settings/split/words.json", r#"{"cakes": ["marzipan"]}"#);
    w.file(".settings/split/sides.json", &sides);
    let stood = w.lands(TIN, "tin", "2026-12-25T13:00:00Z");
    w.lands(TIN, "marzipan", "2026-12-25T22:00:00Z");
    let first = w.look("2026-12-26T00:00:00Z");
    assert_eq!(first["ties"]["from"], json!(stood));
    assert_eq!(first["ties"]["new"].as_array().unwrap().len(), 1);
    // cut off before its row was written
    std::fs::remove_file(w.place.common.join("karo-lane/pace.jsonl")).unwrap();
    w.lands("tools/pan.rs", "marzipan too", "2026-12-26T00:01:00Z");
    let again = w.look("2026-12-26T00:05:00Z");
    assert_eq!(again["ties"]["new"].as_array().unwrap().len(), 2);
    let filed = watch_filing::waiting(&w.place.common);
    assert_eq!(filed.len(), 1);
    assert!(filed[0].title.starts_with("2 new tie(s)"));
}

// Would catch a look that cannot read the ties taken for one that found none.
// Asserts MAP_DECISIONS_MARKED_APART.new_tie_refused.
#[test]
fn a_look_that_cannot_read_the_ties_says_so() {
    let w = bakery("pace-ties-lack");
    w.look("2026-12-26T00:00:00Z");
    w.file(".settings/split/words.json", "[]");
    w.file(TIN, "// tin\n");
    w.commit("a list spoiled");
    let look = w.look("2026-12-26T04:00:00Z");
    assert_eq!(
        (&look["ties"], &look["lacks"]),
        (&Value::Null, &json!([new_ties::INPUT]))
    );
    let none = json!({"ties": {"to": "0".repeat(40)}});
    assert!(new_ties::read(&w.place.common, &[none], "").is_err());
    assert!(new_ties::read(w.t.path(), &[], "").unwrap().is_null());
    assert_eq!(new_ties::line(&look), None);
}
