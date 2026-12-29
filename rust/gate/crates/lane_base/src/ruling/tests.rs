// The round arbiter's ruling on a batch: the batch a text names, the trees read, the first ruling recorded.

use karo_gate_core::ci::{
    fixtures::{put, repo, scratch},
    layout_world::coordinator_of,
};

use super::*;

#[test]
fn a_batch_is_named_as_a_whole_name() {
    for text in ["lane-13's", "(lane-13)", "x lane-130 lane-13"] {
        assert!(names_batch(text, "lane-13"), "{text}");
    }
    for text in ["lane-130", "a-lane-13", "lane-13_b", "lane-1"] {
        assert!(!names_batch(text, "lane-13"), "{text}");
    }
}

#[test]
fn a_ruling_is_read_from_the_verb_s_tree_then_the_coordinator_s() {
    let dir = repo("lane-ruling");
    let top = dir.path().canonicalize().unwrap();
    let common = top.join(".git");
    assert_eq!(roots(&common, &top.join("map-data")), [top.clone()]);
    let coordinator = coordinator_of(&top);
    let both = roots(&common, &top);
    assert_eq!(both, [top.clone(), coordinator.clone()]);
    // a directory of no repository is read itself
    let bare = scratch("lane-ruling-bare");
    let bare_roots = roots(&common, &bare);
    assert_eq!(bare_roots, [bare.path().to_path_buf(), coordinator.clone()]);

    let rows = "specs/open/features/477-x/arbiter.jsonl";
    put(
        &top,
        rows,
        "{\"trigger\": \"ask:lane-1\", \"ruling\": \" \"}\n",
    );
    assert_eq!(ruling(&both, "ask:lane-1"), None);
    put(
        &coordinator,
        rows,
        "{\"trigger\": \"ask:lane-1\", \"ruling\": \"accept\"}\n",
    );
    assert_eq!(ruling(&both, "ask:lane-1").unwrap()["ruling"], "accept");
    assert_eq!(ruling(&both, "ask:lane-2"), None);
    // one filed with the standalone tasks
    put(
        &top,
        "specs/open/standalone-tasks/arbiter.jsonl",
        "{\"trigger\": \"ask:lane-2\", \"ruling\": \"continue\"}\n",
    );
    assert_eq!(ruling(&both, "ask:lane-2").unwrap()["ruling"], "continue");
}

#[test]
fn a_reason_names_its_trigger_less_the_punctuation_round_it() {
    let trigger = trigger_of("on the ruling (ask:lane-1-closing), accepted");
    assert_eq!(trigger.as_deref(), Some("ask:lane-1-closing"));
    assert_eq!(trigger_of("no trigger, an ask: alone"), None);
    let no = refuse("no\n".into(), 2);
    assert_eq!(
        (no.stdout.as_str(), no.stderr.as_str(), no.code),
        ("", "no\n", 2)
    );
}
