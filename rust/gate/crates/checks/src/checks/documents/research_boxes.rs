// A ticked `research: physical` task carries its research boxes ticked (`docs/process/feature-work/part-1.md`).
//
// This check stands in the `checks` crate, and not in `task_tick` where the tick's own box rule is, because it reads every
// `specs/*/tasks.md`. A crate declares what its tests read, so there every tick or `make task-add` anywhere would run all of that crate's
// tests again. This crate declares the whole tree already (`reads = ["."]`), so the test costs its own run here and nothing more.
//
// A requirement that someone must remember to meet is sometimes missed, so this one is a shape that can be checked. Every feature's task
// says `research: rendering | physical | procedure`, and a `physical` task - one about how a place was built, farmed, planted, bounded or
// lived in - carries the boxes `research pass`, `source-reader confirmed` and `recorded and cited`, with `quote-check confirmed` and
// `source-applicability confirmed` in the features filed since those two were asked. The check fails when a task marked `[x]` and
// `research: physical` has a box unticked or missing. A task without a `research:` line is older than the rule and is not judged.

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

// Every ticked `research: physical` task whose boxes are not all ticked: three, a fourth from feature `QUOTE_BOX_FROM` and a fifth from
// `APPLICABILITY_BOX_FROM`. Each is named after `at` (the file, in the test over the tree).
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
            // a box answered `deferred: UNRESEARCHED` on its line is answered, whatever the research switch says now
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

// No crate of the task gate declares a read under `specs/`, so a tick or `make task-add` leaves their kept test results standing. Of the
// gate's crates only `task_brief`, whose tests read the Makefile and what a light tree is told to run, and `task_add`, whose tests read the close-out workflow, declare a read
// at all.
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
    let told = r#"reads = ["Makefile", "docs/process/procedures/", "scripts/container/builder/common.md"]"#;
    assert_eq!(reads("task_brief"), told);
    for dir in ["task", "task_base", "task_tree", "task_tick"] {
        assert_eq!(reads(dir), "", "{dir}");
    }
    // its test of the tasks the close-out workflow files
    let workflow = r#"reads = [".claude/workflows/close-out.js"]"#;
    assert_eq!(reads("task_add"), workflow);
}

// FR-008's one end-to-end test (ask:449-T167-realtree): the live tree's every `specs/*/tasks.md`, each ticked physical task read for its
// research boxes.
#[test]
fn every_ticked_physical_task_has_its_research_boxes_ticked() {
    let specs = root().join("specs");
    // every feature, in either layout of `specs/`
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
        // the ticked tasks archived in `tasks-done.md` owe their boxes as they did in `tasks.md`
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

// A box answered `deferred: UNRESEARCHED` on its line is answered, whatever the research switch says now: a task ticked while research was
// deferred stays green once the switch reopens.
#[test]
fn a_box_answered_deferred_is_no_violation() {
    let text = "- [x] T01 **x**\n      research: physical\n      - [ ] research pass  - [ ] source-reader confirmed  deferred: UNRESEARCHED (on make research-backlog)\n      - [x] recorded and cited\n";
    assert!(violations(text, 0, "").is_empty());
    assert_eq!(
        violations(&text.replace("  deferred: UNRESEARCHED", ""), 0, "").len(),
        2
    );
}
