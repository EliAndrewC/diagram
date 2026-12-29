use super::{holds, lists, tags, turned, unpointed, Listed};
use crate::features::task_file;
use crate::features::task_view::line;
use crate::features::tasks::POINTER;

fn task(id: &str, block: &str, section: &str) -> Listed {
    Listed {
        id: id.to_owned(),
        block: block.to_owned(),
        section: section.to_owned(),
    }
}

fn ids() -> Vec<String> {
    ["T04", "T05", "T06"].map(str::to_owned).to_vec()
}

// The line a turned task's file reads as.
fn read_back(t: &super::Turned) -> String {
    let name = format!("{}.md", t.field("id"));
    line(&task_file::Listed {
        path: format!("specs/open/features/498-x/tasks/{name}"),
        open: t.open,
        task: task_file::read(&name, &t.written()),
    })
}

#[test]
fn a_line_and_its_section_are_the_file() {
    let block = "- [ ] T06 [kind: speed/tooling] [bugfix] (waits: T04-T05 land) the title\n      research: rendering\n      a note\n";
    let t = turned(
        "498",
        &task("T06", block, "### T06 (x)\n\nBody\n\n"),
        &ids(),
    );
    assert_eq!(t.written(), "---\nid: F498.T06\ntitle: the title\nwaits-on: F498.T04, F498.T05\nkind: speed/tooling\nbugfix: yes\nresearch: rendering\n---\n\n      a note\n\n### T06 (x)\n\nBody\n");
    assert_eq!(read_back(&t), "- [ ] T06 [kind: speed/tooling] [bugfix] [research: rendering] [touches: none] (waits: T04, T05 land) the title\n      research: rendering\n".replace("[research: rendering] ", ""));
    assert_eq!(t.field("none"), "");
}

#[test]
fn a_closed_line_s_end_is_a_field() {
    let t = turned(
        "498",
        &task(
            "T06",
            "- [x] T06 a thing built inside T04\n      verify: DONE. seen\n      verify: twice\n",
            "",
        ),
        &ids(),
    );
    assert_eq!(
        (
            t.open,
            t.field("title"),
            t.field("built-inside"),
            t.field("verify")
        ),
        (false, "a thing", "T04", "DONE. seen")
    );
    assert_eq!(t.text, "      verify: twice\n");
    let t = turned(
        "498",
        &task("T06", "- [x] T06 a thing Withdrawn 2026-12-01: no need", ""),
        &ids(),
    );
    assert_eq!(
        (t.field("title"), t.field("withdrawn")),
        ("a thing", "2026-12-01: no need")
    );
    assert_eq!(
        read_back(&t),
        "- [x] T06 [touches: none] a thing Withdrawn 2026-12-01: no need\n"
    );
    // an open line only says so
    let t = turned(
        "498",
        &task("T06", "- [ ] T06 say built inside T04\n", ""),
        &ids(),
    );
    assert_eq!(t.field("title"), "say built inside T04");
}

#[test]
fn a_wait_no_field_says_stays_in_the_title() {
    for title in [
        "(waits: a full day after T04 lands) x",
        "(waits: 2026-12-25T00:00Z) x",
        "(waits: T99 lands) x",
    ] {
        let t = turned(
            "498",
            &task("T06", &format!("- [ ] T06 {title}\n"), ""),
            &ids(),
        );
        assert_eq!((t.field("title"), t.field("waits-on")), (title, ""));
    }
    let t = turned(
        "498",
        &task("T06", "- [ ] T06 x (waits: T04 lands)\n", ""),
        &ids(),
    );
    assert_eq!((t.field("title"), t.field("waits-on")), ("x", "F498.T04"));
}

#[test]
fn a_moved_task_s_tags_are_read_past_its_old_name() {
    let t = turned(
        "462",
        &task(
            "T509",
            "- [ ] T509 (451 T509) [perf] [research: none] x\n      research: two\n",
            "",
        ),
        &ids(),
    );
    assert_eq!(
        (t.field("title"), t.field("perf"), t.field("research")),
        ("(451 T509) x", "yes", "none")
    );
    assert_eq!(t.text, "      research: two\n");
    let t = turned("462", &task("T509", "- [ ] T509 [perf]\n", ""), &ids());
    assert_eq!(t.field("title"), "T509");
}

#[test]
fn an_unknown_bracket_stays_and_a_misspelled_one_is_said() {
    let (fields, title, warned) = tags("[P] [knd: a/b] [perf] x");
    assert_eq!(fields, [("perf".to_owned(), "yes".to_owned())]);
    assert_eq!(title, "[P] [knd: a/b] x");
    assert!(warned.contains("`kind` misspelled"), "{warned}");
    // the mark by which the lane's runner starts a task on Sonnet
    let (fields, title, _) = tags("[mechanical] y");
    assert_eq!(fields, [("mechanical".to_owned(), "yes".to_owned())]);
    assert_eq!(title, "y");
}

#[test]
fn a_feature_s_lists_come_apart() {
    let tasks = "# Tasks\n\n- [ ] T04 a\n      n\n- [ ] T05 b\n\n```\n- [ ] T07 quoted\n```\n\n- [ ] GM review\n\n- [ ] T06 c\n";
    let plan = "# Plan\n\n## Decisions\n\nd\n\n### T04, T05 (bundle)\n\nboth\n\n### T06 (c)\n\nsix\n\n### T06 Approach (part A)\n\nmore\n\n## After T08\n\nz\n";
    let got = lists(tasks, plan, &[task("T08", "- [x] T08 done\n", "old\n")]);
    let want = [
        task(
            "T04",
            "- [ ] T04 a\n      n\n",
            "### T04, T05 (bundle)\n\nboth\n\n",
        ),
        task("T05", "- [ ] T05 b\n", ""),
        task(
            "T06",
            "- [ ] T06 c\n",
            "### T06 (c)\n\nsix\n\n### T06 Approach (part A)\n\nmore\n\n",
        ),
        task("T08", "- [x] T08 done\n", "old\n"),
    ];
    assert_eq!(got.tasks, want);
    assert_eq!(
        got.tasks_rest,
        "# Tasks\n\n```\n- [ ] T07 quoted\n```\n\n- [ ] GM review\n"
    );
    assert_eq!(
        got.plan_rest,
        "# Plan\n\n## Decisions\n\nd\n\n## After T08\n\nz\n"
    );
    let only = lists("- [ ] T04 a\n", "", &[]);
    assert_eq!(
        (only.tasks_rest.as_str(), only.plan_rest.as_str()),
        ("", "")
    );
}

#[test]
fn the_archive_s_pointer_goes() {
    assert_eq!(
        unpointed(&format!("# T\n\n{POINTER}\n\nrest\n")),
        "# T\n\nrest\n"
    );
    assert_eq!(unpointed("# T\n"), "# T\n");
}

#[test]
fn an_id_is_held_past_its_zeros() {
    assert!(holds(["T006"], "T6"));
    assert!(!holds(["T06a"], "T6"));
}
