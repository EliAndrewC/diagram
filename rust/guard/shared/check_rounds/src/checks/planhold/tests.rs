use std::path::Path;

use serde_json::{json, Value};

use super::{
    dispatched_tree, hold, launched, live, owes_restore, purge, refusal, restore, returned,
    snapshot, tree_key,
};
use crate::checks::handle::blocked_text;
use karo_os::testkit::{dir, memory_clone_at as clone_at};

const PLAN: &str = "# plan\n\n## T01 the bath\n\nheld body of the section stands here\n\n## T02 other\n\nother text\n";

fn feature(root: &Path) {
    std::fs::create_dir_all(root.join("specs/open/features/900-a")).unwrap();
    std::fs::write(root.join("specs/open/features/900-a/plan.md"), PLAN).unwrap();
}

fn running(task: &str, blocks: &[&str], t: f64) -> Value {
    json!({"feature": "900-a", "task": task, "blocks": blocks, "t": t, "state": "running", "aid": "ag"})
}

// Asserts CHECKS_DECIDE_THEN_FREEZE.plan_text_held.
#[test]
fn a_dispatch_takes_a_hold() {
    let d = dir("hold");
    let bundle = d.join("plan-900-a-T01");
    std::fs::create_dir_all(&bundle).unwrap();
    let mut state = json!({});
    hold(&mut state, "t0", "no bundle", 1.0, None);
    assert_eq!(state, json!({}));
    let prompt = format!("Read {}/MANIFEST.md", bundle.display());
    hold(&mut state, "t1", &prompt, 1.5, None);
    assert_eq!(
        state["plan_holds"]["t1"],
        json!({"feature": "900-a", "task": "T01", "blocks": [], "t": 1.5, "state": "pending"})
    );
    // a task's bundle keyed by its tree, `plan-<feature>-<task>-<8 hex>`, takes the same hold
    let keyed = format!("Read {}/plan-900-a-T01-0123abcd/MANIFEST.md", d.display());
    hold(&mut state, "t5", &keyed, 1.5, None);
    assert_eq!(
        state["plan_holds"]["t5"],
        json!({"feature": "900-a", "task": "T01", "blocks": [], "t": 1.5, "state": "pending"})
    );
    // the tree its call ran in, the one its write-back runs in
    hold(&mut state, "t4", &prompt, 1.5, Some(&d));
    let root = state["plan_holds"]["t4"]["root"].clone();
    assert_eq!(root, json!(d.to_string_lossy()));
    let blocks = d.join("plan-900-a-blocks-x");
    std::fs::create_dir_all(&blocks).unwrap();
    // the key as plan.md holds it, a quote, a backslash and a non-ASCII letter kept; a comment with no digest is no key
    let sha = "0123abcd".repeat(8);
    let text = format!("<!-- block \"## A \"q\"\" sha256 {sha} -->\nnot one\n<!-- block \"x\" sha256\n<!-- block \"k\\z caf\u{e9}\" sha256 {sha} -->\n");
    std::fs::write(blocks.join("blocks.md"), text).unwrap();
    hold(
        &mut state,
        "t2",
        &format!("x {}/MANIFEST.md y", blocks.display()),
        2.0,
        None,
    );
    assert_eq!(
        state["plan_holds"]["t2"]["blocks"],
        json!(["## A \"q\"", "k\\z caf\u{e9}"])
    );
    hold(
        &mut state,
        "t3",
        &format!("{}-gone/plan-900-a-blocks-y/MANIFEST.md", d.display()),
        2.0,
        None,
    );
    assert_eq!(state["plan_holds"]["t3"]["blocks"], json!([]));
    launched(&mut state, "t1", "ag1", true, "");
    launched(&mut state, "nope", "ag1", true, "");
    launched(&mut json!({}), "x", "y", true, "");
    launched(&mut json!({}), "x", "y", false, "");
    assert_eq!(state["plan_holds"]["t1"]["state"], json!("running"));
    returned(&mut state, "ag1");
    returned(&mut json!({}), "ag1");
    assert!(state["plan_holds"].get("t1").is_none());
}

// Asserts CHECKS_DECIDE_THEN_FREEZE.dead_hold_dropped.
#[test]
fn a_hold_is_live_or_dead_by_its_age() {
    assert!(live(&running("T01", &[], 100.0), 1000.0));
    assert!(!live(&running("T01", &[], 0.0), 5000.0));
    assert!(!live(&json!({"state": "pending", "t": 0.0}), 10.0));
    let mut state = json!({"plan_holds": {"a": {"state": "pending", "t": 0.0}, "b": {"state": "pending", "t": 950.0}, "c": {"state": "running", "t": 0.0}, "d": {"state": "running", "t": -1000.0}}});
    purge(&mut state, 1000.0);
    // a running hold past HOLD_MAX_S goes too
    let keys: Vec<&String> = state["plan_holds"].as_object().unwrap().keys().collect();
    assert_eq!(keys, ["b", "c"]);
    purge(&mut json!({}), 1.0);
}

// Would catch a hold that outlives its review where no hook booked the return (526 T12's round 1, 2026-12-24): its agent's own record
// says it finished, yet the hold refuses a write, or writes the reviewed text back over the next round's.
// Asserts CHECKS_DECIDE_THEN_FREEZE.dead_hold_dropped.
#[test]
fn a_hold_whose_agent_finished_unseen_holds_nothing() {
    let root = clone_at("finished");
    feature(&root);
    let meta = root.join("agent-ag.meta.json");
    let plan = root.join("specs/open/features/900-a/plan.md");
    let mut state = json!({"plan_holds": {"h": running("T01", &[], 900.0)}});
    let transcript = root.join("agent-ag.jsonl");
    launched(&mut state, "h", "ag", true, &transcript.to_string_lossy());
    assert_eq!(state["plan_holds"]["h"]["meta"], json!(meta));
    // no record, one that cannot be read and one of an agent still at work each leave the hold live
    for record in [None, Some("{"), Some("{\"finished\": false}")] {
        if let Some(r) = record {
            std::fs::write(&meta, r).unwrap();
        }
        assert!(live(&state["plan_holds"]["h"], 1000.0));
    }
    snapshot(&mut state, Some(&root), 1000.0);
    std::fs::write(&plan, PLAN.replace("held body", "CHANGED body")).unwrap();
    assert!(owes_restore(&state, Some(&root), "call"));
    std::fs::write(&meta, "{\"finished\": true}").unwrap();
    assert!(!live(&state["plan_holds"]["h"], 1000.0));
    // the end of a call begun under the hold writes nothing back
    assert!(!owes_restore(&state, Some(&root), "call"));
    assert_eq!(restore(&mut state, Some(&root), "call"), "");
    assert!(std::fs::read_to_string(&plan).unwrap().contains("CHANGED"));
    // and the next call's start drops the hold with its kept text
    snapshot(&mut state, Some(&root), 1001.0);
    assert_eq!(state, json!({"plan_holds": {}}));
}

// Asserts CHECKS_DECIDE_THEN_FREEZE.held_text_restored.
#[test]
fn a_snapshot_is_written_back_when_held_text_changes() {
    let root = clone_at("restore");
    feature(&root);
    let mut state = json!({"plan_holds": {"h1": running("T01", &[], 900.0), "dead": running("T01", &[], 0.0), "p": {"feature": "x", "state": "pending", "t": 999.0}}});
    snapshot(&mut state, None, 1000.0);
    assert!(state.get("plan_snaps").is_none());
    snapshot(&mut state, Some(&root), 1000.0);
    assert!(state["plan_snaps"][tree_key(&root)]["h1"][0]
        .as_str()
        .unwrap()
        .contains("held body"));
    assert_eq!(state["plan_holds"].as_object().unwrap().len(), 3);
    // kept once a hold and tree: a later call's start takes nothing, and an unchanged end keeps it while the hold is open
    let kept = state["plan_snaps"].clone();
    snapshot(&mut state, Some(&root), 1500.0);
    assert_eq!(state["plan_snaps"], kept);
    assert_eq!(restore(&mut state, Some(&root), "unrelated"), "");
    let unchanged = restore(&mut state, Some(&root), "call");
    assert_eq!(unchanged, "");
    assert_eq!(state["plan_snaps"], kept);
    snapshot(&mut state, Some(&root), 1000.0);
    std::fs::write(
        root.join("specs/open/features/900-a/plan.md"),
        PLAN.replace("held body", "CHANGED body"),
    )
    .unwrap();
    let msg = restore(&mut state, Some(&root), "again");
    assert!(
        msg.contains("T01's section of specs/open/features/900-a/plan.md")
            && msg.contains("(agent ag)")
    );
    assert!(
        std::fs::read_to_string(root.join("specs/open/features/900-a/plan.md"))
            .unwrap()
            .contains("held body")
    );
    let mut none = json!({"plan_snaps": {"x": {"gone": ["a"]}}, "plan_holds": {"h1": running("T01", &[], 1.0)}});
    assert_eq!(restore(&mut none, None, "x"), "");
    assert!(none.get("plan_snaps").is_none());
    let mut other_snap = json!({"plan_snaps": {"keep": {"h1": []}, "drop": {"gone": []}}, "plan_holds": {"h1": running("T01", &[], 1.0)}});
    restore(&mut other_snap, None, "absent");
    assert!(
        other_snap["plan_snaps"].get("keep").is_some()
            && other_snap["plan_snaps"].get("drop").is_none()
    );
    assert_eq!(restore(&mut json!({}), Some(&root), "x"), "");
    let mut gone_hold = json!({"plan_snaps": {"x": {"gone": ["a"]}}});
    assert_eq!(restore(&mut gone_hold, Some(&root), "x"), "");
}

// Asserts CHECKS_DECIDE_THEN_FREEZE.held_text_restored.
#[test]
fn a_held_block_is_written_back() {
    let root = clone_at("blocks");
    feature(&root);
    let mut state =
        json!({"plan_holds": {"h": running("", &["## T01 the bath", "## T02 other"], 900.0)}});
    snapshot(&mut state, Some(&root), 1000.0);
    let edited = PLAN
        .replace("held body", "X body")
        .replace("other text", "Y text");
    std::fs::write(root.join("specs/open/features/900-a/plan.md"), &edited).unwrap();
    let msg = restore(&mut state, Some(&root), "c");
    assert!(msg.contains("2 block(s) of specs/open/features/900-a/plan.md"));
    assert_eq!(
        std::fs::read_to_string(root.join("specs/open/features/900-a/plan.md")).unwrap(),
        PLAN
    );
    let mut one_same =
        json!({"plan_holds": {"h": running("", &["## T01 the bath", "## T02 other"], 900.0)}});
    snapshot(&mut one_same, Some(&root), 1000.0);
    std::fs::write(
        root.join("specs/open/features/900-a/plan.md"),
        PLAN.replace("other text", "Y text"),
    )
    .unwrap();
    assert!(!restore(&mut one_same, Some(&root), "c").is_empty());
    assert_eq!(
        std::fs::read_to_string(root.join("specs/open/features/900-a/plan.md")).unwrap(),
        PLAN
    );
    // a held block's heading renamed: the blocks left are not paired by order, which would write T01's old text over T02's block
    let mut renamed =
        json!({"plan_holds": {"h": running("", &["## T01 the bath", "## T02 other"], 900.0)}});
    snapshot(&mut renamed, Some(&root), 1000.0);
    let tub = PLAN.replace("## T01 the bath", "## T01 the tub");
    std::fs::write(
        root.join("specs/open/features/900-a/plan.md"),
        tub.replace("other text", "Y text"),
    )
    .unwrap();
    let msg = restore(&mut renamed, Some(&root), "c");
    let renamed_plan =
        std::fs::read_to_string(root.join("specs/open/features/900-a/plan.md")).unwrap();
    assert_eq!(renamed_plan, tub, "{msg}");
    let named = msg.contains(
        "written back: `## T02 other`; NOT written back: `## T01 the bath` (gone from the plan)",
    );
    assert!(named, "{msg}");
    std::fs::write(root.join("specs/open/features/900-a/plan.md"), PLAN).unwrap();
    let mut missing_plan = json!({"plan_holds": {"h": {"feature": "no", "task": "T01", "t": 1.0, "state": "running"}}, "plan_snaps": {"c": {"h": ["old"]}}});
    assert_eq!(restore(&mut missing_plan, Some(&root), "c"), "");
    let mut gone_task =
        json!({"plan_holds": {"h": running("T09", &[], 1.0)}, "plan_snaps": {"c": {"h": ["old"]}}});
    let msg = restore(&mut gone_task, Some(&root), "c");
    let gone = msg.contains("T09's section")
        && msg.contains("NOTHING of it is written back: `old` (gone from the section)");
    assert!(gone, "{msg}");
    let mut empty_before =
        json!({"plan_holds": {"h": running("T01", &[], 1.0)}, "plan_snaps": {"c": {"h": []}}});
    let msg = restore(&mut empty_before, Some(&root), "c");
    let added = msg.contains("T01's section") && msg.contains("NOTHING of it is written back: `## T01 the bath` (new to the section since the call began)");
    assert!(added, "{msg}");
    assert_eq!(
        std::fs::read_to_string(root.join("specs/open/features/900-a/plan.md")).unwrap(),
        PLAN
    );
}

// Asserts CHECKS_DECIDE_THEN_FREEZE.plan_text_held.
// Asserts CHECKS_DECIDE_THEN_FREEZE.dead_hold_dropped.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one hold walked through every way a write can reach it"
)]
fn a_write_to_held_text_is_refused() {
    let root = clone_at("refusal");
    feature(&root);
    let plan = root
        .join("specs/open/features/900-a/plan.md")
        .to_string_lossy()
        .into_owned();
    let state = json!({"plan_holds": {"h": running("T01", &[], 900.0)}});
    let check = |tool: &str, ti: Value, at: f64| refusal(&state, Some(&root), tool, &ti, at);
    assert_eq!(refusal(&state, None, "Edit", &json!({}), 1.0), "");
    assert!(check(
        "Edit",
        json!({"file_path": plan, "old_string": "held body"}),
        1000.0
    )
    .contains("(agent ag)"));
    assert!(check(
        "Edit",
        json!({"file_path": plan, "old_string": "body of the"}),
        1000.0
    )
    .contains("running"));
    assert_eq!(
        check(
            "Edit",
            json!({"file_path": plan, "old_string": "other text"}),
            1000.0
        ),
        ""
    );
    assert_eq!(
        check("Edit", json!({"file_path": plan, "old_string": ""}), 1000.0),
        ""
    );
    assert_eq!(
        check(
            "Edit",
            json!({"file_path": "/elsewhere", "old_string": "held body"}),
            1000.0
        ),
        ""
    );
    let writes = check(
        "Write",
        json!({"file_path": plan, "content": "new"}),
        1000.0,
    );
    assert!(writes.contains("T01's section"));
    let keep = format!("x{PLAN}");
    assert_eq!(
        check("Write", json!({"file_path": plan, "content": keep}), 1000.0),
        ""
    );
    assert!(check(
        "MultiEdit",
        json!({"file_path": plan, "old_string": "held body"}),
        1000.0
    )
    .contains("running"));
    assert_eq!(check("Bash", json!({"command": "ls"}), 1000.0), "");
    assert_eq!(
        check(
            "Bash",
            json!({"command": "sed -i s/a/b/ specs/open/features/900-a/plan.md"}),
            1000.0
        ),
        ""
    );
    assert!(check(
        "Bash",
        json!({"command": "sed -i 's/## T01 the bath/x/' specs/open/features/900-a/plan.md"}),
        1000.0
    )
    .contains("running"));
    assert!(check(
        "Bash",
        json!({"command": "tee specs/open/features/900-a/plan.md # held body of the section stands here"}),
        1000.0
    )
    .contains("running"));
    assert!(check("Bash", json!({"command": "python3 -c 'open(\"x\", \"w\")' specs/open/features/900-a/plan.md \"held body of the\""}), 1000.0).contains("running"));
    assert_eq!(check("Read", json!({"file_path": plan}), 1000.0), "");
    let late = check(
        "Edit",
        json!({"file_path": plan, "old_string": "held body"}),
        3000.0,
    );
    // a dead hold refuses nothing and offers no escape: `purge` drops it at a hooked call's start
    assert_eq!(late, "");
    let pending = json!({"plan_holds": {"h": {"feature": "900-a", "task": "T01", "t": 999.0, "state": "pending"}}});
    let said = refusal(
        &pending,
        Some(&root),
        "Edit",
        &json!({"file_path": plan, "old_string": "held body"}),
        1000.0,
    );
    assert!(said.contains("a dispatch not yet launched"));
    // no escape passes it, so the hook offers none
    assert_eq!(blocked_text(&said), format!("BLOCKED: {said}\n"));
    let never = json!({"plan_holds": {"h": {"feature": "900-a", "task": "T01", "t": 0.0, "state": "pending"}}});
    assert_eq!(
        refusal(
            &never,
            Some(&root),
            "Edit",
            &json!({"file_path": plan, "old_string": "held body"}),
            1000.0,
        ),
        ""
    );
    let empty_block = json!({"plan_holds": {"h": {"feature": "900-a", "blocks": ["## nope"], "t": 999.0, "state": "running"}}});
    assert_eq!(
        refusal(
            &empty_block,
            Some(&root),
            "Edit",
            &json!({"file_path": plan, "old_string": "held body"}),
            1000.0,
        ),
        ""
    );
    let block = json!({"plan_holds": {"h": running("", &["## T01 the bath"], 999.0)}});
    assert!(refusal(
        &block,
        Some(&root),
        "Edit",
        &json!({"file_path": plan, "old_string": "held body"}),
        1000.0,
    )
    .contains("1 block(s)"));
    assert_eq!(
        refusal(&json!({}), Some(&root), "Edit", &json!({}), 1.0),
        ""
    );
}

// An Edit is refused when its text overlaps the held section, the section's end exclusive, so that an edit of the next section's heading
// passes.
// Asserts CHECKS_DECIDE_THEN_FREEZE.plan_text_held.
#[test]
fn an_edit_is_held_only_where_it_overlaps_the_section() {
    let root = clone_at("boundary");
    feature(&root);
    let plan = root
        .join("specs/open/features/900-a/plan.md")
        .to_string_lossy()
        .into_owned();
    let state = json!({"plan_holds": {"h": running("T01", &[], 900.0)}});
    let edit = |old: &str| {
        refusal(
            &state,
            Some(&root),
            "Edit",
            &json!({"file_path": plan, "old_string": old}),
            1000.0,
        )
    };
    // (old_string, refused): the end and the start themselves are outside; the last held byte, a start before it running in, a start
    // inside running past it, and the heading itself are inside
    let cases = [
        ("## T02 other", false),
        ("# plan\n\n", false),
        ("# plan\n\n## T01 the bath", true),
        ("\n## T02 other", true),
        ("here\n\n## T02", true),
        ("## T01 the bath", true),
    ];
    let misjudged: Vec<&(&str, bool)> = cases
        .iter()
        .filter(|(old, refused)| edit(old).contains("T01's section") != *refused)
        .collect();
    assert_eq!(misjudged, Vec::<&(&str, bool)>::new());
}

// A shell write is refused on text standing only in the held section where the write-back would catch the rest - a live hold and a
// foreground call - and on any held text otherwise. Text every section shares would refuse a write to another section.
// Asserts CHECKS_DECIDE_THEN_FREEZE.plan_text_held.
#[test]
fn a_shell_write_on_shared_text_is_refused_only_where_nothing_writes_it_back() {
    let root = clone_at("shared");
    std::fs::create_dir_all(root.join("specs/open/features/900-a")).unwrap();
    let budget = "8. **The budget.** One landing.";
    std::fs::write(
        root.join("specs/open/features/900-a/plan.md"),
        format!("# plan\n\n## T01 the bath\n\nheld body of the section stands here\n\n{budget}\n\n## T02 other\n\nother text\n\n{budget}\n"),
    )
    .unwrap();
    let shared = format!("printf '%s\\n' '{budget}' | tee -a specs/open/features/900-a/plan.md");
    let unique = "tee specs/open/features/900-a/plan.md # held body of the section stands here";
    let heading = "sed -i 's/## T01 the bath/x/' specs/open/features/900-a/plan.md";
    let pending = json!({"feature": "900-a", "task": "T01", "t": 990.0, "state": "pending"});
    let dead = running("T01", &[], -1000.0);
    // (hold, command, run_in_background, refused)
    let cases = [
        (running("T01", &[], 900.0), shared.as_str(), false, false),
        (
            running("", &["## T01 the bath"], 900.0),
            shared.as_str(),
            false,
            false,
        ),
        (running("T01", &[], 900.0), shared.as_str(), true, true),
        (pending.clone(), shared.as_str(), false, true),
        (dead, shared.as_str(), false, false),
        (running("T01", &[], 900.0), unique, false, true),
        (
            running("", &["## T01 the bath"], 900.0),
            unique,
            false,
            true,
        ),
        (running("T01", &[], 900.0), heading, false, true),
        (pending, unique, true, true),
    ];
    // the cases misjudged, by their place in `cases`
    let misjudged: Vec<usize> = (0..cases.len())
        .filter(|&i| {
            let (h, cmd, bg, refused) = &cases[i];
            let state = json!({"plan_holds": {"h": h}});
            let ti = json!({"command": cmd, "run_in_background": bg});
            refusal(&state, Some(&root), "Bash", &ti, 1000.0).is_empty() == *refused
        })
        .collect();
    assert_eq!(misjudged, Vec::<usize>::new());
    // a task's own headings apart in the plan: each place it stands is cut out, so text the rest holds too passes
    std::fs::write(
        root.join("specs/open/features/900-a/plan.md"),
        format!("# plan\n\n## T01 the bath\n\nheld body\n\n{budget}\n\n## T02 other\n\n{budget}\n\n## T01 notes\n\nmore\n"),
    )
    .unwrap();
    let state = json!({"plan_holds": {"h": running("T01", &[], 900.0)}});
    let ti = json!({"command": shared});
    assert_eq!(refusal(&state, Some(&root), "Bash", &ti, 1000.0), "");
    // a plan gone holds nothing to judge
    std::fs::remove_file(root.join("specs/open/features/900-a/plan.md")).unwrap();
    assert_eq!(refusal(&state, Some(&root), "Bash", &ti, 1000.0), "");
}

// T01's section stands in two places: its own heading and Approach together, its part B past T02.
const SPLIT: &str = "# plan\n\n## T01 the bath\n\nheld body of the section stands here\n\n### T01 Approach\n\nthe approach held too\n\n## T02 other\n\nother text\n\n## T01 part B\n\nthe far part of the held section\n";

// The plan after `edit` of SPLIT under a live T01 hold, and the write-back's answer.
fn split_after(
    name: &str,
    edit: impl Fn(&str) -> String,
    before: Option<Value>,
) -> (String, String) {
    let root = clone_at(name);
    std::fs::create_dir_all(root.join("specs/open/features/900-a")).unwrap();
    let plan = root.join("specs/open/features/900-a/plan.md");
    std::fs::write(&plan, SPLIT).unwrap();
    let mut state = json!({"plan_holds": {"h": running("T01", &[], 900.0)}});
    snapshot(&mut state, Some(&root), 1000.0);
    if let Some(b) = before {
        state["plan_snaps"][tree_key(&root)]["h"] = b;
    }
    std::fs::write(&plan, edit(SPLIT)).unwrap();
    let msg = restore(&mut state, Some(&root), "c");
    (std::fs::read_to_string(&plan).unwrap(), msg)
}

// A task whose own headings stand apart is written back in each place it stands, and the answer says what it restored: the section joined
// stands nowhere in the plan, so replacing that would restore nothing.
// Asserts CHECKS_DECIDE_THEN_FREEZE.held_text_restored.
#[test]
fn a_split_section_is_written_back_in_each_place() {
    let far = |p: &str| p.replace("the far part", "CHANGED far part");
    let near = |p: &str| p.replace("the approach held", "CHANGED approach");
    let both = |p: &str| far(&near(p));
    for (name, edit) in [
        ("split-far", &far as &dyn Fn(&str) -> String),
        ("split-near", &near),
        ("split-both", &both),
    ] {
        let (plan, msg) = split_after(name, edit, None);
        assert_eq!(plan, SPLIT, "{name}: {msg}");
        let says = msg.contains("the held text is written back") && msg.contains("T01's section");
        assert!(says, "{name}: {msg}");
    }
    let (plan, msg) = split_after(
        "split-name",
        |p| p.replace("## T01 part B", "## T01 part C"),
        None,
    );
    assert_eq!(plan, SPLIT, "{msg}");
    let (plan, msg) = split_after(
        "split-gone-near",
        |p| p.replace("### T01 Approach\n\n", ""),
        None,
    );
    assert_eq!(plan, SPLIT, "{msg}");
    let named = msg.contains("in `## T01 the bath`") && msg.contains("1 of its 2 places");
    assert!(named, "{msg}");
}

// A write is judged against each place a split section stands, not their joined text, which stands nowhere in the plan: judged by that, a
// Write of the plan unchanged would be refused, an Edit running into the far place would go unseen, and a live foreground shell write on
// text every section shares would be refused for such a section alone.
// Asserts CHECKS_DECIDE_THEN_FREEZE.plan_text_held.
#[test]
fn a_split_section_is_judged_in_each_place() {
    let root = clone_at("split-refusal");
    std::fs::create_dir_all(root.join("specs/open/features/900-a")).unwrap();
    let budget = "8. **The budget.** One landing.";
    let body = SPLIT.replace("other text\n", &format!("other text\n\n{budget}\n"))
        + &format!("\n{budget}\n");
    let path = root.join("specs/open/features/900-a/plan.md");
    std::fs::write(&path, &body).unwrap();
    let plan = path.to_string_lossy().into_owned();
    let state = json!({"plan_holds": {"h": running("T01", &[], 900.0)}});
    let shared = format!("printf '%s\\n' '{budget}' | tee -a specs/open/features/900-a/plan.md");
    let far = body.replace("the far part", "CHANGED far part");
    let near = body.replace("the approach held", "CHANGED approach");
    // (tool, input, refused)
    let cases = [
        ("Write", json!({"file_path": plan, "content": body}), false),
        ("Write", json!({"file_path": plan, "content": far}), true),
        ("Write", json!({"file_path": plan, "content": near}), true),
        (
            "Edit",
            json!({"file_path": plan, "old_string": "other text\n\n8. **The budget.** One landing.\n\n## T01 part B"}),
            true,
        ),
        (
            "Edit",
            json!({"file_path": plan, "old_string": "approach held too\n\n## T02 other"}),
            true,
        ),
        (
            "Edit",
            json!({"file_path": plan, "old_string": "the far part"}),
            true,
        ),
        (
            "Edit",
            json!({"file_path": plan, "old_string": "other text"}),
            false,
        ),
        ("Bash", json!({"command": shared}), false),
        (
            "Bash",
            json!({"command": shared, "run_in_background": true}),
            true,
        ),
        (
            "Bash",
            json!({"command": "sed -i 's/## T01 part B/x/' specs/open/features/900-a/plan.md"}),
            true,
        ),
    ];
    // the cases misjudged, by their place in `cases`
    let misjudged: Vec<usize> = (0..cases.len())
        .filter(|&i| {
            let (tool, ti, refused) = &cases[i];
            refusal(&state, Some(&root), tool, ti, 1000.0).is_empty() == *refused
        })
        .collect();
    assert_eq!(misjudged, Vec::<usize>::new());
}

// The first held heading gone leaves the text under it outside the section, and the next heading heads the place: writing the old text over
// that place would stand the held body twice, so nothing is written back and the answer says so.
// Asserts CHECKS_DECIDE_THEN_FREEZE.held_text_restored.
#[test]
fn a_first_heading_gone_is_not_written_twice() {
    let cut = |p: &str| p.replace("## T01 the bath\n\n", "");
    let (plan, msg) = split_after("split-gone-first", cut, None);
    let kept = cut(SPLIT);
    assert_eq!(plan, kept, "{msg}");
    let nothing =
        msg.contains("NOTHING of it is written back: `## T01 the bath` (gone from the section)");
    assert!(nothing, "{msg}");
}

// A held heading gone from the plan restores the places still standing and names the one it could not, and a write that restores nothing
// says so: no text is dropped or duplicated.
// Asserts CHECKS_DECIDE_THEN_FREEZE.held_text_restored.
#[test]
fn a_place_no_write_back_can_find_is_named() {
    let cut = |p: &str| {
        p.replace("## T01 part B\n\n", "")
            .replace("held body", "CHANGED body")
    };
    let (plan, msg) = split_after("split-gone-far", cut, None);
    let kept = cut(SPLIT).replace("CHANGED body", "held body");
    assert_eq!(plan, kept, "{msg}");
    let partial = msg.contains("written back: `## T01 the bath`")
        && msg.contains("NOT written back: `## T01 part B` (gone from the section)");
    assert!(partial, "{msg}");
    let legacy = Some(json!([karo_os::plan_text::task_sections(SPLIT)["T01"]]));
    let (plan, msg) = split_after(
        "split-legacy",
        |p| p.replace("the far part", "CHANGED far part"),
        legacy,
    );
    let unchanged = SPLIT.replace("the far part", "CHANGED far part");
    assert_eq!(plan, unchanged, "{msg}");
    let nothing = msg.contains("NOTHING of it is written back")
        && !msg.contains("the held text is written back");
    assert!(nothing, "{msg}");
}

// A hold is the tree's it was taken in: a clone's worktrees share its check state, so a hold that reached them all would be snapshotted,
// written back and refused on a worktree's own plan. A hold that recorded no root reaches every tree.
// Asserts CHECKS_DECIDE_THEN_FREEZE.plan_text_held.
// Asserts CHECKS_DECIDE_THEN_FREEZE.held_text_restored.
#[test]
fn a_hold_is_written_back_and_refused_in_its_own_tree_alone() {
    let clone = clone_at("tree-clone");
    let other = clone_at("tree-other");
    let budget = "8. **The budget.** One landing.";
    let ours = format!("# plan\n\n## T01 the bath\n\nheld body of the section stands here\n\n{budget}\n\n## T02 other\n\nother text\n\n{budget}\n");
    let theirs = ours.replace("held body", "the other tree's body");
    for (root, plan) in [(&clone, &ours), (&other, &theirs)] {
        std::fs::create_dir_all(root.join("specs/open/features/900-a")).unwrap();
        std::fs::write(root.join("specs/open/features/900-a/plan.md"), plan).unwrap();
    }
    let read = |root: &Path| {
        std::fs::read_to_string(root.join("specs/open/features/900-a/plan.md")).unwrap()
    };
    let mut rooted = running("T01", &[], 900.0);
    rooted["root"] = json!(clone.to_string_lossy());
    let legacy = running("T01", &[], 900.0);
    // the snapshot: none in the other tree, one in the clone
    let mut state = json!({"plan_holds": {"h": rooted}});
    snapshot(&mut state, Some(&other), 1000.0);
    let none_there = state.get("plan_snaps").is_none();
    assert!(none_there, "{state}");
    snapshot(&mut state, Some(&clone), 1000.0);
    let taken = state["plan_snaps"][tree_key(&clone)]["h"][0]
        .as_str()
        .unwrap_or("")
        .contains("held body");
    assert!(taken, "{state}");
    // the write-back: the clone's snapshot under no id is not written over the other tree's plan, and is in the clone
    let mut cross = state.clone();
    let said = restore(&mut cross, Some(&other), "");
    let there = read(&other);
    assert!(said.is_empty() && there == theirs, "{said}");
    std::fs::write(
        clone.join("specs/open/features/900-a/plan.md"),
        ours.replace("held body", "CHANGED body"),
    )
    .unwrap();
    let said = restore(&mut state, Some(&clone), "");
    let restored = said.contains("the held text is written back") && read(&clone) == ours;
    assert!(restored, "{said}");
    // a hold with no root: snapshotted and written back in the other tree
    let mut old = json!({"plan_holds": {"h": legacy}});
    snapshot(&mut old, Some(&other), 1000.0);
    std::fs::write(
        other.join("specs/open/features/900-a/plan.md"),
        theirs.replace("the other", "CHANGED other"),
    )
    .unwrap();
    let said = restore(&mut old, Some(&other), "l");
    let restored = said.contains("the held text is written back") && read(&other) == theirs;
    assert!(restored, "{said}");
    // the refusal judges the plan of the hold's tree: the other tree's own plan is not held, the clone's is from any tree
    let rooted_state = json!({"plan_holds": {"h": state["plan_holds"]["h"].clone()}});
    let edit = |root: &Path, old: &str| json!({"file_path": root.join("specs/open/features/900-a/plan.md"), "old_string": old});
    let own = refusal(
        &rooted_state,
        Some(&other),
        "Edit",
        &edit(&other, "the other tree's body"),
        1000.0,
    );
    let held = refusal(
        &rooted_state,
        Some(&other),
        "Edit",
        &edit(&clone, "held body"),
        1000.0,
    );
    let today = refusal(
        &old,
        Some(&other),
        "Edit",
        &edit(&other, "the other tree's body"),
        1000.0,
    );
    let judged = own.is_empty() && !held.is_empty() && !today.is_empty();
    assert!(judged, "{own} | {held} | {today}");
    // a shell write in the clone: a held heading refuses it and shared text passes, the write-back behind it; one from another tree
    // the clone's hold does not judge - by a relative path it writes that tree's own plan
    let shared = json!({"command": format!("printf '%s\\n' '{budget}' | tee -a specs/open/features/900-a/plan.md")});
    let heading =
        json!({"command": "sed -i '/## T01 the bath/a x' specs/open/features/900-a/plan.md"});
    let shell = |root: &Path, ti: &Value| refusal(&rooted_state, Some(root), "Bash", ti, 1000.0);
    let (here_heading, here_shared) = (shell(&clone, &heading), shell(&clone, &shared));
    let (there_heading, there_shared) = (shell(&other, &heading), shell(&other, &shared));
    let in_clone = !here_heading.is_empty() && here_shared.is_empty();
    assert!(in_clone, "{here_heading} | {here_shared}");
    let in_other = there_heading.is_empty() && there_shared.is_empty();
    assert!(in_other, "{there_heading} | {there_shared}");
}

// A hold is the tree's its bundle was built from: a builder's dispatch runs with the session's clone as its cwd while its bundle is built
// from its worktree's plan, so a hold of the clone would blame a call there for changing the worktree's reviewed section and write the
// clone's plan back. A bundle naming no tree keeps the call's.
// Asserts CHECKS_DECIDE_THEN_FREEZE.plan_text_held.
#[test]
fn a_hold_is_the_tree_its_bundle_was_built_from() {
    let clone = clone_at("built-clone");
    let tree = clone_at("built-tree");
    let ours = PLAN.to_owned();
    let theirs = PLAN.replace("held body", "the worktree's body");
    for (root, plan) in [(&clone, &ours), (&tree, &theirs)] {
        std::fs::create_dir_all(root.join("specs/open/features/900-a")).unwrap();
        std::fs::write(root.join("specs/open/features/900-a/plan.md"), plan).unwrap();
    }
    let d = dir("built-bundle");
    let bundle = d.join("plan-900-a-T01");
    std::fs::create_dir_all(&bundle).unwrap();
    let prompt = format!("Read {}/MANIFEST.md", bundle.display());
    let manifest = |text: &str| std::fs::write(bundle.join("MANIFEST.md"), text).unwrap();
    // no MANIFEST, or one naming no tree: the call's tree
    let mut state = json!({});
    hold(&mut state, "a", &prompt, 990.0, Some(&clone));
    manifest("# Plan review bundle\n\nno tree named\n");
    hold(&mut state, "b", &prompt, 990.0, Some(&clone));
    let want = json!(clone.to_string_lossy());
    for id in ["a", "b"] {
        assert_eq!(state["plan_holds"][id]["root"], want, "{id}");
    }
    // the tree the bundle was built from, whatever tree the dispatch ran in - and with none
    manifest(&format!(
        "# Plan review bundle\n\nBuilt from the tree `{}`: record the verdict there, by the command below (451 T257).\n",
        tree.display()
    ));
    // the plan-round cap reads it from the prompt; a prompt naming no bundle has none
    assert_eq!(dispatched_tree(&prompt), Some(tree.clone()));
    assert_eq!(dispatched_tree("MODE 4: PLAN REVIEW"), None);
    let mut state = json!({});
    hold(&mut state, "h", &prompt, 990.0, Some(&clone));
    hold(&mut state, "n", &prompt, 990.0, None);
    let want = json!(tree.to_string_lossy());
    for id in ["h", "n"] {
        assert_eq!(state["plan_holds"][id]["root"], want, "{id}");
    }
    state["plan_holds"]
        .as_object_mut()
        .unwrap()
        .shift_remove("n");
    launched(&mut state, "h", "ag", true, "");
    // a call in the clone that changes the clone's own section: nothing snapshotted, nothing blamed, nothing written back
    snapshot(&mut state, Some(&clone), 1000.0);
    assert!(state.get("plan_snaps").is_none(), "{state}");
    let changed = ours.replace("held body", "the clone's own edit");
    std::fs::write(clone.join("specs/open/features/900-a/plan.md"), &changed).unwrap();
    let said = restore(&mut state, Some(&clone), "c");
    let kept = std::fs::read_to_string(clone.join("specs/open/features/900-a/plan.md")).unwrap();
    assert!(said.is_empty() && kept == changed, "{said}");
    // a call in the worktree that changes the reviewed section is written back there
    snapshot(&mut state, Some(&tree), 1000.0);
    std::fs::write(
        tree.join("specs/open/features/900-a/plan.md"),
        theirs.replace("the worktree's body", "CHANGED"),
    )
    .unwrap();
    let said = restore(&mut state, Some(&tree), "w");
    let back = std::fs::read_to_string(tree.join("specs/open/features/900-a/plan.md")).unwrap();
    let restored = said.contains("the held text is written back") && back == theirs;
    assert!(restored, "{said}");
}

// A held section rolled over into a `plan/` part is held there - an Edit of the part through it refused, a change written back into the
// part, named by the part's path.
// Asserts CHECKS_DECIDE_THEN_FREEZE.plan_text_held.
#[test]
fn a_held_section_in_a_rolled_over_part_is_held_there() {
    use karo_records::features::archive::plan_parts::{END, MARK};
    let root = clone_at("parts");
    let d = root.join("specs/open/features/900-a");
    std::fs::create_dir_all(d.join("plan")).unwrap();
    std::fs::write(
        d.join("plan.md"),
        format!("# plan\n\n{MARK}\n- `plan/01-t01.md`\n{END}\n\n## T02 other\n\nother text\n"),
    )
    .unwrap();
    let body = "<!-- Part 1 -->\n\n## T01 the bath\n\nheld body of the section stands here\n\n";
    std::fs::write(d.join("plan/01-t01.md"), body).unwrap();
    let part = d.join("plan/01-t01.md").to_string_lossy().into_owned();
    let mut state = json!({"plan_holds": {"h": running("T01", &[], 900.0)}});
    let ti = json!({"file_path": part, "old_string": "held body"});
    assert!(refusal(&state, Some(&root), "Edit", &ti, 1000.0).contains("(agent ag)"));
    let shell = |c: String| refusal(&state, Some(&root), "Bash", &json!({"command": c}), 1000.0);
    assert!(shell(format!("echo \"held body of the\" > {part}")).contains("running"));
    snapshot(&mut state, Some(&root), 1000.0);
    std::fs::write(
        d.join("plan/01-t01.md"),
        body.replace("held body", "CHANGED body"),
    )
    .unwrap();
    let msg = restore(&mut state, Some(&root), "call");
    assert!(msg.contains("of specs/open/features/900-a/plan/01-t01.md while"),);
    assert_eq!(
        std::fs::read_to_string(d.join("plan/01-t01.md")).unwrap(),
        body
    );
}

// A held plan whose feature stands in a folder by its state (`specs/open/features/`) is judged and written back there, and named by that
// path.
// Asserts CHECKS_DECIDE_THEN_FREEZE.held_text_restored.
#[test]
fn a_held_section_of_a_moved_feature_is_written_back_where_it_stands() {
    let root = karo_os::tempdir::TempDir::new("planhold-moved");
    let plan = root.join("specs/open/features/900-a/plan.md");
    std::fs::create_dir_all(plan.parent().unwrap()).unwrap();
    std::fs::write(&plan, PLAN).unwrap();
    let mut state = json!({"plan_holds": {"h": running("T01", &[], 900.0)}});
    let ti = json!({"file_path": plan, "old_string": "held body"});
    let said = refusal(&state, Some(&root), "Edit", &ti, 1000.0);
    let running = " in feature 900-a's plan.md is running (agent ag)";
    assert!(said.contains(running), "{said}");
    snapshot(&mut state, Some(&root), 1000.0);
    std::fs::write(&plan, PLAN.replace("held body", "CHANGED body")).unwrap();
    let msg = restore(&mut state, Some(&root), "call");
    let at = "of specs/open/features/900-a/plan.md while";
    assert!(msg.contains(at), "{msg}");
    assert_eq!(std::fs::read_to_string(&plan).unwrap(), PLAN);
}

// One call that changes the held text of two reviews has both written back and both named, and nothing is left for a later call's end to
// find. Would catch a restore that stops at the first hold it wrote back, the second section left changed and unnamed.
// Asserts CHECKS_DECIDE_THEN_FREEZE.held_text_restored.
#[test]
fn one_call_that_changed_two_held_sections_has_both_written_back() {
    let root = karo_os::tempdir::TempDir::new("planhold-two");
    feature(&root);
    let plan = root.join("specs/open/features/900-a/plan.md");
    let mut state =
        json!({"plan_holds": {"h1": running("T01", &[], 900.0), "h2": running("T02", &[], 900.0)}});
    snapshot(&mut state, Some(&root), 1000.0);
    let both = PLAN
        .replace("held body", "CHANGED body")
        .replace("other text", "CHANGED text");
    std::fs::write(&plan, both).unwrap();
    let msg = restore(&mut state, Some(&root), "call");
    assert_eq!(std::fs::read_to_string(&plan).unwrap(), PLAN);
    let named = msg.contains("T01's section of") && msg.contains("T02's section of");
    assert!(named && msg.lines().count() == 2, "{msg}");
    // the text is written back already, so the hook offers no escape
    assert_eq!(blocked_text(&msg), format!("BLOCKED: {msg}\n"));
    assert_eq!(restore(&mut state, Some(&root), "later"), "");
}

// The first held section's heading is gone and the second is changed: the first is named as not written back, the second is written back,
// and neither is named again. A text kept under the call's own id and its tree's both, of one hold, is answered once.
// Asserts CHECKS_DECIDE_THEN_FREEZE.held_text_restored.
#[test]
fn a_held_section_gone_does_not_keep_the_next_from_its_write_back() {
    let root = karo_os::tempdir::TempDir::new("planhold-gone-two");
    feature(&root);
    let plan = root.join("specs/open/features/900-a/plan.md");
    let mut state =
        json!({"plan_holds": {"h1": running("T01", &[], 900.0), "h2": running("T02", &[], 900.0)}});
    snapshot(&mut state, Some(&root), 1000.0);
    let kept = state["plan_snaps"][tree_key(&root)].clone();
    state["plan_snaps"]["call"] = kept;
    let gone = PLAN.replace(
        "## T01 the bath\n\nheld body of the section stands here\n\n",
        "",
    );
    std::fs::write(&plan, gone.replace("other text", "CHANGED text")).unwrap();
    let msg = restore(&mut state, Some(&root), "call");
    assert_eq!(std::fs::read_to_string(&plan).unwrap(), gone);
    let named = msg.contains("T01's section of") && msg.contains("T02's section of");
    assert!(named && msg.lines().count() == 2, "{msg}");
    assert_eq!(restore(&mut state, Some(&root), "later"), "");
}

// Catches a verdict laid to a review of another task, feature or tree, to one that has died, or to one of two that both read the text.
// Asserts CHECKS_DECIDE_THEN_FREEZE.dead_hold_dropped.
#[test]
fn the_review_recording_a_verdict_is_the_one_running_on_its_blocks() {
    let root = dir("reviewer");
    let of = |holds: Value, keys: &[&str]| {
        let state = json!({ "plan_holds": holds });
        super::reviewer(&state, &root, "900-a", keys, 10.0)
    };
    let some = Some("ag".to_owned());
    let own = running("T01", &[], 1.0);
    assert_eq!(of(json!({"a": own}), &["## T01 the bath"]), some);
    assert_eq!(of(json!({"a": own}), &["### T02, T01 (bundle)"]), some);
    assert_eq!(of(json!({"a": own}), &["## T02 other", "## Summary"]), None);
    let wide = running("", &["## Summary"], 1.0);
    assert_eq!(of(json!({"a": wide}), &["## Summary"]), some);
    assert_eq!(of(json!({"a": wide}), &["## Other"]), None);
    assert_eq!(of(json!({"a": own, "b": own}), &["## T01 the bath"]), None);
    let changed = |field: &str, to: Value| {
        let mut h = own.clone();
        h[field] = to;
        of(json!({"a": h}), &["## T01 the bath"])
    };
    assert_eq!(changed("feature", json!("901-b")), None);
    assert_eq!(changed("root", json!("/elsewhere")), None);
    assert_eq!(changed("t", json!(-2000.0)), None);
    assert_eq!(changed("aid", json!("")), None);
    assert_eq!(super::reviewer(&json!({}), &root, "900-a", &[], 10.0), None);
}
