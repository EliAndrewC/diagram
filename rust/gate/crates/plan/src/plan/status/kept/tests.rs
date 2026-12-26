use l7r_gate_core::ci::fixtures::task_files;
use serde_json::{json, Value};

use super::super::super::history::History;
use super::super::super::sections::{block_digest, blocks, digest, task_sections};
use super::super::super::tests::{feature_at, git, repo};
use super::super::delta_keys;
use super::*;
use l7r_records::features::review_record;

const PLAN: &str = "# p\n\n## Shared\n\nthe well\n\n## D3 - a rule\n\nz\n\n## D4 - another\n\ny\n\n### T05 the bath\n\n- a tub\n";

fn at(key: &str) -> String {
    let all = blocks(PLAN);
    block_digest(&all.iter().find(|(k, ..)| k == key).unwrap().1)
}

fn on(sha: &str, verdict: &str) -> Value {
    json!({"sha256": sha, "verdict": verdict})
}

// Catches a verdict given in one tree unseen in the next, and one given on another text of a block taken for this plan's.
// Asserts PLAN_REVIEWED_BEFORE_TICK.one_record_every_tree.
#[test]
fn each_tree_reads_the_verdict_on_the_text_it_holds() {
    let root = repo();
    let tree = json!({
        "blocks": {"## Shared": on(&at("## Shared"), "CLEAR")},
        "tasks": {"T08": {"as": "procedure", "verdict": "CLEAR"}},
    });
    let bath = json!({"verdict": "CLEAR", "section_sha256": digest(task_sections(PLAN)["T05"].as_bytes())});
    let dir = feature_at(&root, Some(PLAN), Some(&tree), "243-x");
    task_files(&dir, "- [ ] T05 a\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "develop"]);
    let own = json!({
        "blocks": {
            "preamble": on(&at("preamble"), "CLEAR"),
            "## Shared": on(&at("## Shared"), "BLOCKED"),
            "## D4 - another": on("another text", "BLOCKED"),
            "## D7 - in another tree": on("d7", "CLEAR"),
        },
        "tasks": {"T09": {}},
        "earlier": {
            "blocks": {
                "## D4 - another": [on("a third", "BLOCKED"), on(&at("## D4 - another"), "CLEAR")],
                "## D3 - a rule": [on(&at("## D3 - a rule"), "CLEAR")],
            },
            "tasks": {"T05": [bath]},
        },
    });
    let path = review_record::path(&dir);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, own.to_string()).unwrap();
    let read: Value = serde_json::from_str(&reviewed(&dir).unwrap()).unwrap();
    assert_eq!(read["blocks"]["## D4 - another"]["verdict"], "CLEAR");
    assert_eq!(read["blocks"]["## D3 - a rule"]["verdict"], "CLEAR");
    assert_eq!(read["blocks"]["## Shared"]["verdict"], "BLOCKED");
    assert_eq!(read["tasks"]["T05"]["verdict"], "CLEAR");
    assert_eq!(read["tasks"]["T09"], json!({}));
    assert!(read["tasks"].get("T08").is_none());
    // the block another tree added is no removal of this one's; one this tree's own commit held is
    let owed = || delta_keys(&dir, &History::new(&dir.join("plan.md"), "HEAD"));
    assert_eq!(owed(), ["## Shared"]);
    let cut = PLAN.replace("## D4 - another\n\ny\n\n", "");
    std::fs::write(dir.join("plan.md"), cut).unwrap();
    assert_eq!(owed(), ["(removed) ## D4 - another", "## Shared"]);
}

// Catches a checked-in `plan-review.json` beside the plan read as the feature's review where no record stands outside git.
// Asserts PLAN_REVIEWED_BEFORE_TICK.one_record_every_tree.
#[test]
fn a_checked_in_record_is_not_read_at_the_tree() {
    let root = repo();
    let dir = feature_at(&root, Some(PLAN), None, "243-x");
    std::fs::write(dir.join(review_record::FILE), "{\"blocks\": {}}").unwrap();
    assert_eq!(reviewed(&dir), None);
}

// Catches a record read through its plan where nothing asks it, one that is no JSON hidden, and a map the record lacks.
// Asserts PLAN_REVIEWED_BEFORE_TICK.one_record_every_tree.
#[test]
fn a_record_alone_is_read_as_it_is() {
    let unasked = || -> [String; 2] { unreachable!("no other entry to give way to") };
    let text = |s: &str| Some(s.to_owned());
    assert_eq!(at_texts(None, unasked), None);
    assert_eq!(at_texts(text("own"), unasked), text("own"));
    assert_eq!(at_texts(text("{ }"), unasked), text("{ }"));
    let plan = || [PLAN.to_owned(), String::new()];
    let shared = on(&at("## Shared"), "CLEAR");
    let own = json!({"earlier": {"blocks": {"## Shared": [shared.clone()]}}});
    let read = at_texts(Some(own.to_string()), plan).unwrap();
    let read: Value = serde_json::from_str(&read).unwrap();
    assert_eq!(read["blocks"], json!({"## Shared": shared}));
}
