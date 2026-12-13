//! 477 T328, RED FIRST: a builder's plan section carries its feature's plan.md past the md-size bar on the base - its own
//! section, or the sections landed there since its tree was handed out - and the hand-in rolls the plan over into its `plan/`
//! parts (477 T238's `plan_parts`) before the first pass, so the commit holds plan.md within the bar and every section read back
//! whole. Old code: committed past the bar, for the next lane gate's md-size red (477's plan.md at 48,580 bytes, 2026-12-09).

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_shared::speckit::archive::{plan_parts, MD_BOUND};

use super::{clear, commit, handed, handed_out, landed, pool, DONE};

const PLAN: &str = "specs/9001-x/plan.md";

/// Task `n`'s open section, about 2,600 bytes.
fn section(n: usize) -> String {
    format!(
        "### T{n:02} (an open section)\n\n{}\n",
        "An open section's line, its task not yet built.\n".repeat(54)
    )
}

#[test]
fn a_hand_in_rolls_a_plan_its_section_carries_past_the_bar_over_into_its_parts() {
    let (_dir, root, tree) = pool("hand-in-plan-roll");
    let plan: String = std::iter::once("# Plan\n\n".to_owned())
        .chain((1..=7).map(section))
        .collect();
    assert!(plan.len() < MD_BOUND, "{}", plan.len());
    commit(
        &root,
        "the plan",
        &[(PLAN, &plan), ("specs/9001-x/tasks.md", "- [ ] T01 one\n")],
    );
    handed_out(&root, &tree);
    // the builder fills its section, the plan past the bar
    let filled = format!(
        "{plan}### T01 Approach (checklist part A)\n\n{}\n",
        "Filled.\n".repeat(400)
    );
    assert!(filled.len() > MD_BOUND, "{}", filled.len());
    put(&tree, PLAN, &filled);
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let said = handed(&tree, "clone", &clear);
    landed(&said);
    assert!(said.stdout.contains("hand-in: specs/9001-x/plan.md was past the 20000-byte md-size bar, so it rolled over (make plan-split, 477 T328): its oldest open sections moved whole into specs/9001-x/plan/01-"), "{}", said.stdout);
    let size = git(&root, &["cat-file", "-s", &format!("{DONE}:{PLAN}")]);
    assert!(size.parse::<usize>().unwrap() <= MD_BOUND, "{size}");
    let whole = plan_parts::full_with(&|rel: &str| {
        Some(git(&root, &["show", &format!("{DONE}:specs/9001-x/{rel}")]) + "\n")
    });
    assert!(whole.contains("### T07 (an open section)"), "{whole}");
    let filled_in = whole.contains("### T01 Approach (checklist part A)");
    assert!(filled_in, "{whole}");
}

/// Task `n`'s open box, about 900 bytes.
fn task(n: usize) -> String {
    format!(
        "- [ ] T{n:02} an open task {}\n      research: rendering\n",
        "word ".repeat(170)
    )
}

/// 477 T330, RED FIRST: a builder's tree adds boxes that carry its feature's tasks.md past the md-size bar, and the hand-in rolls it
/// over into its `tasks/` parts (`tasks_parts`) as it rolls the plan, so the commit holds tasks.md within the bar and every box read
/// back whole. Old code: committed past the bar.
#[test]
fn a_hand_in_rolls_a_tasks_md_past_the_bar_over_into_its_parts() {
    use l7r_shared::speckit::archive::tasks_parts;
    const TASKS: &str = "specs/9001-x/tasks.md";
    let (_dir, root, tree) = pool("hand-in-tasks-roll");
    let head = "# Tasks\n\n## Tasks\n\n";
    let gm = "- [ ] GM review (make gm-reviewed F=9001) [lands-open]\n";
    let tasks: String = std::iter::once(head.to_owned())
        .chain((1..=18).map(task))
        .chain(std::iter::once(gm.to_owned()))
        .collect();
    assert!(tasks.len() < MD_BOUND, "{}", tasks.len());
    commit(&root, "the tasks", &[(TASKS, &tasks), (PLAN, "# Plan\n")]);
    handed_out(&root, &tree);
    let added: String = (19..=24).map(task).collect();
    let grown = tasks.replace(gm, &format!("{added}{gm}"));
    assert!(grown.len() > MD_BOUND, "{}", grown.len());
    put(&tree, TASKS, &grown);
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let said = handed(&tree, "clone", &clear);
    landed(&said);
    assert!(said.stdout.contains("hand-in: specs/9001-x/tasks.md was past the 20000-byte md-size bar, so it rolled over (477 T330): its oldest open tasks moved whole into specs/9001-x/tasks/01-"), "{}", said.stdout);
    let size = git(&root, &["cat-file", "-s", &format!("{DONE}:{TASKS}")]);
    assert!(size.parse::<usize>().unwrap() <= MD_BOUND, "{size}");
    let whole = tasks_parts::full_with(&|rel: &str| {
        Some(git(&root, &["show", &format!("{DONE}:specs/9001-x/{rel}")]) + "\n")
    });
    assert_eq!(whole, grown);
}

/// 477 T411 (RN-190), RED FIRST: the hand-in's feature's request.md past the md-size bar is split into its `request/` parts as its plan
/// and tasks roll over, so the commit holds it within the bar and the GM's words read back whole. Old code: committed past the bar.
#[test]
fn a_hand_in_splits_a_request_md_past_the_bar_into_its_parts() {
    const REQUEST: &str = "specs/9001-x/request.md";
    let (_dir, root, tree) = pool("hand-in-request-split");
    commit(
        &root,
        "the tasks",
        &[("specs/9001-x/tasks.md", "- [ ] T01 one\n")],
    );
    handed_out(&root, &tree);
    let whole: String = std::iter::once("# Feature 9001 request\n\n".to_owned())
        .chain((1..=3).map(|n| {
            format!(
                "## 2026-12-0{n}: the GM's words\n\n{}\n\n",
                "He said a thing worth keeping. ".repeat(290)
            )
        }))
        .collect();
    assert!(whole.len() > MD_BOUND, "{}", whole.len());
    put(&tree, REQUEST, &whole);
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let said = handed(&tree, "clone", &clear);
    landed(&said);
    assert!(said.stdout.contains("hand-in: specs/9001-x/request.md was past the 20000-byte md-size bar, so it was split (make request-split, 477 T294): its oldest dated sections moved whole into specs/9001-x/request/01-"), "{}", said.stdout);
    let size = git(&root, &["cat-file", "-s", &format!("{DONE}:{REQUEST}")]);
    assert!(size.parse::<usize>().unwrap() <= MD_BOUND, "{size}");
    // every dated section of the GM's words in the commit, the index or a part
    let held = git(
        &root,
        &["grep", "-c", "the GM's words", DONE, "--", "specs/9001-x/"],
    );
    let n: usize = held
        .lines()
        .filter_map(|l| l.rsplit(':').next()?.parse::<usize>().ok())
        .sum();
    assert!(n >= 3, "{held}");
    assert!(git(
        &root,
        &["ls-tree", "--name-only", DONE, "specs/9001-x/request/"]
    )
    .contains("request/01-"));
}

/// 477 T411: a hand-in's request.md within the md-size bar is committed as it stands, no part cut and nothing said of it.
#[test]
fn a_hand_in_leaves_a_request_md_within_the_bar_whole() {
    const REQUEST: &str = "specs/9001-x/request.md";
    let (_dir, root, tree) = pool("hand-in-request-within");
    commit(
        &root,
        "the tasks",
        &[("specs/9001-x/tasks.md", "- [ ] T01 one\n")],
    );
    handed_out(&root, &tree);
    let small =
        "# Feature 9001 request\n\n## 2026-12-01: the GM's words\n\nHe said a short thing.\n";
    put(&tree, REQUEST, small);
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let said = handed(&tree, "clone", &clear);
    landed(&said);
    assert!(!said.stdout.contains("request-split"), "{}", said.stdout);
    assert_eq!(
        git(&root, &["show", &format!("{DONE}:{REQUEST}")]) + "\n",
        small
    );
    assert!(!tree.join("specs/9001-x/request").exists());
}
