// A ticked `research: physical` task carries its research boxes ticked (`docs/process/feature-work/part-1.md`, GM 2026-08-27) - the port of
// `tests/test_task_research_boxes.py` by feature 449 T131. Moved here from the `task` crate by 477 T121: its one test over the live
// tree reads every `specs/*/tasks.md`, and in `task` it made that crate declare `specs/`, so every tick or `make task-add` anywhere
// ran all of `task`'s tests again (773 compiled-nothing reruns, 8,414 s, 2026-11-27 to 2026-12-07,
// `docs/records/measurements/2026-12-07/477-t120-binary-key/record.md`). This crate declares the whole tree already (`reads = ["."]`), so the
// test costs its own run here and nothing more; the rule has no other reader, the tick's box rule being `task`'s `tick/text.rs`.
//
// THE REQUIREMENT IS A SHAPE, NOT A MEMORY. *"anytime we have a documented requirement that requires that we remember to do something,
// then there is always a chance that it will be skipped."* So every feature's task says `research: rendering | physical | procedure`, and a
// `physical` task - one about how a place was built, farmed, planted, bounded or lived in - carries `research pass`, `source-reader
// confirmed`, `recorded and cited`; from feature 194 a fourth, `quote-check confirmed` (GM 2026-09-06, "quote what you cite"); from 211
// a fifth, `source-applicability confirmed` (GM 2026-09-07). This reads every `specs/*/tasks.md` and fails when a task marked `[x]` and
// `research: physical` has a box unticked or missing. Entries without a `research:` line are older than the rule and are not judged; the
// rule binds from the day it was made, and each later box from its own feature, older task files being history.

use std::path::PathBuf;

use l7r_lane::switches::DEFERRED_ANSWER;

use super::{re, read, root};

const BOXES: [&str; 3] = [
    "research pass",
    "source-reader confirmed",
    "recorded and cited",
];
const QUOTE_BOX: &str = "quote-check confirmed";
const QUOTE_BOX_FROM: u32 = 194;
const APPLICABILITY_BOX: &str = "source-applicability confirmed";
const APPLICABILITY_BOX_FROM: u32 = 211;

// `(task id, ticked, the entry's body up to the next task or heading)`.
fn entries(text: &str) -> Vec<(String, bool, String)> {
    let task = re(r"(?m)^- \[(?P<tick>[ x])\] (?P<id>T\d+)\b");
    let head = re(r"(?m)^## ");
    let starts: Vec<_> = task.captures_iter(text).map_while(Result::ok).collect();
    let mut out = Vec::new();
    for (k, m) in starts.iter().enumerate() {
        let at = m.get(0).map_or(0, |g| g.start());
        let end = starts
            .get(k + 1)
            .and_then(|n| n.get(0))
            .map_or(text.len(), |g| g.start());
        let mut body = &text[at..end];
        if let Some(h) = head.find(&body[1..]).ok().flatten() {
            body = &body[..=h.start()];
        }
        out.push((
            m.name("id").map_or("", |g| g.as_str()).to_owned(),
            m.name("tick").is_some_and(|g| g.as_str() == "x"),
            body.to_owned(),
        ));
    }
    out
}

// Every ticked `research: physical` task whose boxes are not all ticked - three, four from feature 194, five from 211.
// Each named after `at` (the file, in the test over the tree).
fn violations(text: &str, feature: u32, at: &str) -> Vec<String> {
    let kind = re(r"(?m)^\s+research:\s*(\w+)");
    let mut boxes: Vec<&str> = BOXES.to_vec();
    if feature >= QUOTE_BOX_FROM {
        boxes.push(QUOTE_BOX);
    }
    if feature >= APPLICABILITY_BOX_FROM {
        boxes.push(APPLICABILITY_BOX);
    }
    let mut bad = Vec::new();
    for (id, ticked, body) in entries(text) {
        let physical = kind
            .captures(&body)
            .ok()
            .flatten()
            .and_then(|c| c.get(1))
            .is_some_and(|g| g.as_str() == "physical");
        if !physical || !ticked {
            continue;
        }
        for b in &boxes {
            let open = format!("- [ ] {b}");
            // answered `deferred: UNRESEARCHED` on its line (451 T244): answered, whatever the research switch says now
            let deferred = body
                .lines()
                .any(|l| l.contains(&open) && l.contains(DEFERRED_ANSWER));
            if !deferred && !body.contains(&format!("- [x] {b}")) {
                bad.push(format!("{at}{id}: `{b}` not ticked"));
            }
        }
    }
    bad
}

// 477 T121: the task gate's tests read nothing under `specs/` of the live tree (this module's test, which does, moved here), so no
// manifest of its crates declares a read there and a tick or `make task-add` leaves their kept results standing. Since 497 T92 the
// gate is six crates, `task_brief` the one whose tests read the Makefile and `task_add` the close-out workflow (500 T42).
#[test]
fn the_task_crate_declares_no_read_of_specs() {
    let reads = |dir: &str| {
        let manifest = read(&root().join(format!("rust/gate/crates/{dir}/Cargo.toml")));
        manifest
            .lines()
            .find(|l| l.starts_with("reads = "))
            .unwrap_or_default()
            .to_owned()
    };
    assert_eq!(reads("task_brief"), r#"reads = ["Makefile"]"#);
    for dir in ["task", "task_base", "task_tree", "task_tick"] {
        assert_eq!(reads(dir), "", "{dir}");
    }
    // its test of the close-out workflow's filings (500 T42)
    let workflow = r#"reads = [".claude/workflows/close-out.js"]"#;
    assert_eq!(reads("task_add"), workflow);
}

// FR-008's one end-to-end test (ask:449-T167-realtree): the live tree's every `specs/*/tasks.md`, each ticked physical task read for its
// research boxes.
#[test]
fn every_ticked_physical_task_has_its_research_boxes_ticked() {
    let specs = root().join("specs");
    // every feature, in either layout (498 T04)
    let mut files: Vec<PathBuf> = l7r_records::features::feature_dirs(&specs)
        .into_iter()
        .map(|d| d.join("tasks.md"))
        .filter(|p| p.is_file())
        .collect();
    files.sort();
    // no specs/*/tasks.md found: the repo root resolved wrong
    assert!(!files.is_empty());
    let mut bad = Vec::new();
    for f in &files {
        let dir = f
            .parent()
            .unwrap()
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        let n: u32 = dir.split('-').next().unwrap().parse().unwrap();
        // the ticked tasks archived in tasks-done.md owe their boxes as they did in tasks.md (feature 449 T142)
        bad.extend(violations(
            &l7r_records::features::tasks::all_text(f.parent().unwrap()).unwrap(),
            n,
            &format!(
                "{}/tasks.md ",
                l7r_records::features::lookup::place_of(f.parent().unwrap()).1
            ),
        ));
    }
    // a ticked physical task owes its research boxes (`docs/process/feature-work/part-1.md`): each named in the failure
    assert_eq!(bad, Vec::<String>::new());
}

#[test]
fn the_rule_fires_on_a_ticked_physical_task_with_an_open_box() {
    let text = "- [x] T01 **x**\n      research: physical\n      - [x] research pass  - [ ] source-reader confirmed  - [x] recorded and cited\n";
    assert_eq!(
        violations(text, 0, ""),
        vec!["T01: `source-reader confirmed` not ticked"]
    );
    assert!(violations(&text.replace("[ ] source", "[x] source"), 0, "").is_empty());
    // an OPEN task may still owe its boxes
    assert!(violations(&text.replace("- [x] T01", "- [ ] T01"), 0, "").is_empty());
    let rendering = text.replace("physical", "rendering").replace(
        "- [x] research pass  - [ ] source-reader confirmed  - [x] recorded and cited",
        "",
    );
    assert!(violations(&rendering, 0, "").is_empty());
    // a heading ends the entry: a box below it is not the task's
    let headed = "- [x] T01 **x**\n      research: physical\n## Next\n      - [x] research pass  - [x] source-reader confirmed  - [x] recorded and cited\n";
    assert_eq!(violations(headed, 0, "").len(), 3);
}

#[test]
fn the_fourth_and_fifth_boxes_bind_from_their_features() {
    let four = "- [x] T01 **x**\n      research: physical\n      - [x] research pass  - [x] source-reader confirmed  - [x] recorded and cited  - [x] quote-check confirmed\n";
    assert!(violations(four, 210, "").is_empty());
    assert_eq!(
        violations(four, 211, ""),
        vec!["T01: `source-applicability confirmed` not ticked"]
    );
    assert!(violations(
        &format!("{four}      - [x] source-applicability confirmed\n"),
        211,
        ""
    )
    .is_empty());
    assert!(violations(&four.replace("  - [x] quote-check confirmed", ""), 193, "").is_empty());
}

// 451 T244: a box answered `deferred: UNRESEARCHED` on its line is answered, whatever the research switch says now - a task ticked while
// research was deferred stays green once the switch reopens; its answer is the history.
#[test]
fn a_box_answered_deferred_is_no_violation() {
    let text = "- [x] T01 **x**\n      research: physical\n      - [ ] research pass  - [ ] source-reader confirmed  deferred: UNRESEARCHED (on make research-backlog)\n      - [x] recorded and cited\n";
    assert!(violations(text, 0, "").is_empty());
    assert_eq!(
        violations(&text.replace("  deferred: UNRESEARCHED", ""), 0, "").len(),
        2
    );
}
