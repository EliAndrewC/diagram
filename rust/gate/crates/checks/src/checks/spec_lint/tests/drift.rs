// Five ways the lint could fall short of SPEC_LINTED_BEFORE_REVIEW's text, each case written by breaking the rule in a way that would
// slip through, or by good work that would be refused.

use super::super::super::scratch;
use super::super::{
    check_duplicate_tasks, check_orphans, check_stale_tasks, checks_one_to_four, cli, defined,
    introduced, read, GOOD, TASK,
};
use super::{feature, git, owned, put, texts};
use l7r_gate_core::ci::fixtures::task_files;
use l7r_gate_core::ci::fixtures::tasks_as_lines;

const SPEC: &str = "# x\n\n## Summary\n\nA thing.\n\n## Functional requirements\n\n**FR-001** A thing.\n\n## Success criteria\n\n**SC-001** (FR-001) It holds.\n";

// (1) The base's findings read the base's tree: withdrawn text the change itself puts back, whose marker main already holds, is the
// change's finding under `--delta` and `--touched` alike, and text main already held stays main's.
// Asserts SPEC_LINTED_BEFORE_REVIEW.landed_spec_delta.
#[test]
fn withdrawn_text_the_change_puts_back_is_the_change_s() {
    let root = scratch("spec-lint-base-tree");
    task_files(&root.join("specs/open/features/200-ours"), TASK);
    put(&root, "specs/open/features/200-ours/spec.md", SPEC);
    put(
        &root,
        "specs/open/features/200-ours/research.md",
        "WITHDRAWN: the cobbled lane rule\n",
    );
    put(&root, "docs/old.md", "main kept the cobbled lane rule\n");
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "landed"]);
    git(&root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let top = root.display().to_string();
    // the change leaves the withdrawn text alone: main's own standing copy is not its
    task_files(
        &root.join("specs/open/features/200-ours"),
        &format!("{TASK}- [ ] T02 more (FR-001)\n"),
    );
    assert_eq!(cli(&owned(&["--delta", &top])).code, 0);
    put(
        &root,
        "specs/open/features/200-ours/spec.md",
        &SPEC.replace("A thing.\n\n## F", "Keep the cobbled lane rule.\n\n## F"),
    );
    for flag in ["--delta", "--touched"] {
        let done = cli(&owned(&[flag, &top]));
        assert_eq!(done.code, 1, "{flag}: {}", done.stdout);
        let named = done.stdout.contains("spec.md:5: withdrawn text");
        assert!(named, "{flag}: {}", done.stdout);
        let one = done.stdout.contains("spec-lint: 1 finding(s)");
        assert!(one, "{flag}: {}", done.stdout);
    }
}

// (2) A criterion runs past the line its bold span closes on, to the next criterion or the paragraph's end.
// Asserts SPEC_LINTED_BEFORE_REVIEW.requirements_matched.
#[test]
fn a_wrapped_criterion_names_its_requirement_on_its_next_line() {
    let spec = "## Functional requirements\n\n**FR-001** A thing.\n\n**FR-002** Another.\n\n## Success criteria\n\n- **SC-001** It holds, as\n  FR-001 asks.\n- **SC-002** The gate is green\n  (spec-wide).\n- **SC-003** Names nothing.\n- **SC-004** It holds too, as\n  FR-002 asks.\n";
    let (_dir, dir) = feature(spec, Some(TASK), None);
    let spec = dir.join("spec.md");
    let got = check_orphans(&[(spec.clone(), read(&spec))]);
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].contains(":13: SC-003 names no FR"), "{got:?}");
}

// (3) Only a number standing alone - another feature's - lets the id after it pass; an FR or SC id's own digits do not.
// Asserts SPEC_LINTED_BEFORE_REVIEW.task_ids_defined.
#[test]
fn an_undefined_id_after_another_id_is_named() {
    let tasks =
        "- [ ] T01 (FR-001 FR-404) and (SC-001 FR-405)\n- [ ] T02 (385 FR-013) and 385's FR-014\n";
    let (_dir, dir) = feature(SPEC, Some(tasks), None);
    let spec = dir.join("spec.md");
    let stale = |id: &str| {
        let task = dir.join(format!("tasks/F999.{id}.md"));
        check_stale_tasks(&spec, &defined(&read(&spec)), &task, &read(&task))
    };
    assert_eq!(stale("T02"), Vec::<String>::new());
    let got = stale("T01");
    assert_eq!(got.len(), 2, "{got:?}");
    let both = got[0].contains(":3: cites FR-404") && got[1].contains(":3: cites FR-405");
    assert!(both, "{got:?}");
}

// (4) Check 7's `(line N)` for a lone tasks.md is a location too: a line added above an old duplicate leaves it old, and a third
// copy is still new.
// Asserts SPEC_LINTED_BEFORE_REVIEW.landed_spec_delta.
#[test]
fn an_old_duplicate_moved_down_a_line_is_not_new() {
    let (_dir, dir) = feature(GOOD, None, None);
    tasks_as_lines(&dir, "- [ ] T93 a\n- [ ] T93 b\n");
    let tasks = dir.join("tasks.md");
    let before = check_duplicate_tasks(&texts(&[tasks.clone()]));
    std::fs::write(&tasks, "- [ ] T92 new\n- [ ] T93 a\n- [ ] T93 b\n").unwrap();
    let now = check_duplicate_tasks(&texts(&[tasks.clone()]));
    let moved = now[0].contains("(line 2)") && before[0].contains("(line 1)");
    assert!(moved, "{now:?} {before:?}");
    assert_eq!(introduced(now, &before), Vec::<String>::new());
    std::fs::write(&tasks, "- [ ] T93 a\n- [ ] T93 b\n- [ ] T93 c\n").unwrap();
    let again = check_duplicate_tasks(&texts(&[tasks]));
    assert_eq!(introduced(again, &before).len(), 1);
}

// (5) An SVG is text: withdrawn text in its title is found; a PNG is still left alone.
// Asserts SPEC_LINTED_BEFORE_REVIEW.withdrawn_gone.
#[test]
fn withdrawn_text_in_an_svg_is_found() {
    let (root, dir) = feature(GOOD, Some(TASK), Some("WITHDRAWN: the 22 ft clearance\n"));
    put(
        &root,
        "map.svg",
        "<svg><title>the 22 ft clearance</title></svg>\n",
    );
    put(&root, "map.png", "the 22 ft clearance\n");
    let got = checks_one_to_four(&dir);
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].contains("map.svg:1: withdrawn text"), "{got:?}");
}
