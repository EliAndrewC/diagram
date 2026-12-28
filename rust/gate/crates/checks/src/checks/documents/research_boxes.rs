// A ticked `research: physical` task carries its research boxes ticked (`docs/process/feature-work/part-1.md`).
//
// This check stands in the `checks` crate, and not in `task_tick` where the tick's own box rule is, because it reads every
// `specs/open/features/*/tasks.md`. A crate declares what its tests read, so there every tick or `make task-add` anywhere would run all of that crate's
// tests again. This crate declares the whole tree already (`reads = ["."]`), so the test costs its own run here and nothing more.
//
// A requirement that someone must remember to meet is sometimes missed, so this one is a shape that can be checked. Every feature's task
// says `research: rendering | physical | procedure | sources` (`sources` alone or beside `physical`), and a `physical` task - one about how a place was built, farmed, planted, bounded or
// lived in - carries the boxes `research pass`, `source-reader confirmed` and `recorded and cited`, with `quote-check confirmed` and
// `source-applicability confirmed` in the features filed since those two were asked. The check fails when a task marked `[x]` and
// `research: physical` has a box missing, or one unticked that carries no answer of
// `l7r_lane_facts::research_boxes`. A task without a `research:` line is older than the rule and is not judged.

use std::path::{Path, PathBuf};

use l7r_lane_facts::research_boxes::answers;
use l7r_records::features::task_view;

use super::{re, read};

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
    let task = re(r"(?m)^- \[(?P<tick>[ x])\] (?P<id>[ST]\d+[a-z]?)\b");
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
            // PROCESS: RESEARCH_WAITS_ON_SWITCH.boxes_answered, RECORD_CHECKS_OWED_BY_WORDS.box_none_owed
            // a box answered `deferred: UNRESEARCHED` on its line, whatever the research switch says now, or `none owed: <why>`
            let answered = body.lines().any(|l| answers(l, b));
            if !answered && !body.contains(&format!("- [x] {b}")) {
                bad.push(format!("{at}{id}: `{b}` not ticked"));
            }
        }
    }
    bad
}

// What each crate of the task gate may declare that its tests read. None declares a read under `specs/`, so a tick or `make task-add`
// leaves their kept test results standing. `task_brief`'s tests read the make files and what a light tree is told to run, `task_add`'s the
// close-out workflow, whose tasks it files, and the questions it writes into a task, and `task_tree`'s the recipe of `procedure-take`.
const TASK_READS: [(&str, &str); 6] = [
    (
        "task_brief",
        r#"reads = ["Makefile", "scripts/make/", "docs/process/procedures/", "docs/instructions/builder/light.md"]"#,
    ),
    (
        "task_add",
        r#"reads = [".claude/workflows/close-out.js", "docs/process/question-lists/", "docs/process/tooling-checklist.md"]"#,
    ),
    ("task", ""),
    ("task_base", ""),
    ("task_tree", r#"reads = ["Makefile", "scripts/make/"]"#),
    ("task_tick", ""),
];

// Each crate of the task gate whose declared reads are not its row's.
fn reads_moved(root: &Path) -> Vec<String> {
    let mut bad = Vec::new();
    for (krate, told) in TASK_READS {
        let manifest = read(&root.join(format!("rust/gate/crates/{krate}/Cargo.toml")));
        let has = manifest
            .lines()
            .find(|l| l.starts_with("reads = "))
            .unwrap_or_default();
        if has != told {
            bad.push(format!("rust/gate/crates/{krate}/Cargo.toml declares `{has}`, and TASK_READS says `{told}` - a read under specs/ would run all of the crate's tests again at every tick: take it out, or change the row (rust/gate/crates/checks/src/checks/documents/research_boxes.rs)"));
        }
    }
    bad
}

// The scan: every feature's ticked physical tasks, open or closed, and the standalone ones, and the task crates' declared reads.
pub(in crate::checks) fn scan(root: &Path) -> Vec<String> {
    let mut homes: Vec<PathBuf> = l7r_records::features::feature_dirs(&root.join("specs"))
        .into_iter()
        .filter(|d| l7r_records::features::spec_dir::has_tasks(d))
        .collect();
    homes.sort();
    let mut bad = reads_moved(root);
    if homes.is_empty() {
        bad.push(
            "no feature with a task found under specs/?*/features/ - the repository's root resolved wrong"
                .to_owned(),
        );
    }
    // the standalone tasks' home has no list: every one of its tasks is a file
    homes.push(l7r_records::features::spec_dir::dir(
        root,
        l7r_text::names::STANDALONE,
    ));
    for home in &homes {
        let dir = home.file_name().unwrap_or_default().to_string_lossy();
        let number = dir.split('-').next().and_then(|n| n.parse().ok());
        // a directory with no number owes every box
        let feature = number.unwrap_or(u32::MAX);
        // the ticked tasks archived in `tasks-done.md` owe their boxes as they did in `tasks.md`
        let mut text = l7r_records::features::tasks::all_text(home).unwrap_or_default();
        let place = l7r_records::features::lookup::place_of(home).1;
        // a task that is a file of its own has its boxes in the file, so it is judged apart from the lists
        for file in task_view::of_dir(home).iter().filter(|f| !f.open) {
            let line = task_view::line(file);
            text = text.replacen(&line, "", 1);
            let own = line + &task_view::boxes(file);
            bad.extend(violations(&own, feature, &format!("{} ", file.path)));
        }
        bad.extend(violations(&text, feature, &format!("{place}/tasks.md ")));
    }
    bad
}

#[cfg(test)]
mod tests {
    use super::*;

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

    // Asserts RESEARCH_WAITS_ON_SWITCH.boxes_answered.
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

    // Asserts RECORD_CHECKS_OWED_BY_WORDS.box_none_owed.
    // Catches the answer refused, or taken with no reason or for the search pass.
    #[test]
    fn a_check_s_box_answered_none_owed_is_no_violation() {
        let text = "- [x] T01 **x**\n      research: physical\n      - [x] research pass  - [ ] source-reader confirmed  none owed: no note was added or changed  - [x] recorded and cited\n";
        assert_eq!(violations(text, 0, ""), Vec::<String>::new());
        let bare = text.replace(" no note was added or changed", "");
        let own = text.replace(
            "[x] research pass",
            "[ ] research pass  none owed: the record answers it",
        );
        for (text, name) in [(bare, "source-reader confirmed"), (own, "research pass")] {
            assert_eq!(
                violations(&text, 0, ""),
                [format!("T01: `{name}` not ticked")]
            );
        }
    }

    // Would catch a scan that read `tasks.md` alone, or a task crate that came to declare a read under `specs/`.
    #[test]
    fn the_scan_reads_each_feature_s_open_and_archived_tasks_and_the_task_crates_reads() {
        let dir = crate::checks::scratch("research-boxes");
        for (krate, told) in TASK_READS {
            crate::checks::tests::put(
                &dir,
                &format!("rust/gate/crates/{krate}/Cargo.toml"),
                &format!("[package]\n{told}\n"),
            );
        }
        let ticked = "- [x] T02 **x**\n      research: physical\n      - [x] research pass\n      - [x] source-reader confirmed\n";
        crate::checks::tests::put(
            &dir,
            "specs/open/features/100-a/tasks.md",
            "- [ ] T01 **x**\n",
        );
        assert_eq!(scan(&dir), Vec::<String>::new());
        crate::checks::tests::put(&dir, "specs/open/features/100-a/tasks-done.md", ticked);
        crate::checks::tests::put(
            &dir,
            "rust/gate/crates/task/Cargo.toml",
            "reads = [\"specs/\"]\n",
        );
        let said = scan(&dir);
        assert_eq!(said.len(), 2, "{said:?}");
        assert!(said[0].starts_with("rust/gate/crates/task/Cargo.toml declares `reads"));
        assert!(said[1].ends_with("tasks.md T02: `recorded and cited` not ticked"));
    }

    // Would catch a scan that passed over a finished task that is a file of its own, a feature's or a standalone one, or that read its
    // line without the boxes its file holds.
    #[test]
    fn the_scan_reads_the_boxes_of_a_task_s_own_file() {
        let dir = crate::checks::scratch("research-boxes-files");
        let put = |rel: &str, text: &str| crate::checks::tests::put(&dir, rel, text);
        for (krate, told) in TASK_READS {
            let manifest = format!("[package]\n{told}\n");
            put(&format!("rust/gate/crates/{krate}/Cargo.toml"), &manifest);
        }
        let file = |id: &str, mark: &str| {
            format!("---\nid: {id}\ntitle: a\nresearch: physical\n---\n\n      - [x] research pass  - [x] source-reader confirmed\n      - [x] quote-check confirmed  - [x] source-applicability confirmed  - [{mark}] recorded and cited\n")
        };
        put("specs/open/features/300-a/tasks.md", "- [ ] T01 **x**\n");
        let own = "specs/open/features/300-a/tasks/closed/F300.T02.md";
        let alone = "specs/closed/standalone-tasks/S5.md";
        put(own, &file("F300.T02", "x"));
        put(alone, &file("S5", "x"));
        // an open one may still owe its boxes
        put("specs/open/standalone-tasks/S6.md", &file("S6", " "));
        assert_eq!(scan(&dir), Vec::<String>::new());
        put(own, &file("F300.T02", " "));
        put(alone, &file("S5", " "));
        let owed = [(own, "T02"), (alone, "S5")]
            .map(|(at, id)| format!("{at} {id}: `recorded and cited` not ticked"));
        assert_eq!(scan(&dir), owed);
    }
}
