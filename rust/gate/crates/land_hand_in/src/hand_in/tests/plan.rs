// A builder's plan section may carry its feature's plan.md past the md-size bar on the base, by itself or with the sections that landed
// there since its tree was handed out. The hand-in then rolls the plan over into its `plan/` parts (`plan_parts`) before the first
// pass, so that the commit holds plan.md within the bar and every section is read back whole. Committed past the bar, it would turn the
// next lane gate red.

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_records::features::archive::{plan_parts, MD_BOUND};

use super::{clear, commit, handed, handed_out, landed, pool, DONE};

const PLAN: &str = "specs/open/features/9001-x/plan.md";

// Task `n`'s open section, about 2,600 bytes.
fn section(n: usize) -> String {
    format!(
        "### T{n:02} (an open section)\n\n{}\n",
        "An open section's line, its task not yet built.\n".repeat(54)
    )
}

// Asserts MARKDOWN_SIZE_CAPPED.one_writer_rolls.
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
        &[
            (PLAN, &plan),
            (
                "specs/open/features/9001-x/tasks.md",
                "- [ ] T01 one\n- [ ] T02 two\n",
            ),
        ],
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
    assert!(said.stdout.contains("hand-in: specs/open/features/9001-x/plan.md was past the 20000-byte md-size bar, so it rolled over (make plan-split, 477 T328): its oldest open sections moved whole into specs/open/features/9001-x/plan/01-"), "{}", said.stdout);
    let size = git(&root, &["cat-file", "-s", &format!("{DONE}:{PLAN}")]);
    assert!(size.parse::<usize>().unwrap() <= MD_BOUND, "{size}");
    let whole = plan_parts::full_with(&|rel: &str| {
        Some(
            git(
                &root,
                &["show", &format!("{DONE}:specs/open/features/9001-x/{rel}")],
            ) + "\n",
        )
    });
    assert!(whole.contains("### T07 (an open section)"), "{whole}");
    // T01 is ticked by its hand-in, its filled section archived with it in the same commit
    let done = git(
        &root,
        &[
            "show",
            &format!("{DONE}:specs/open/features/9001-x/plan-done.md"),
        ],
    );
    let filled_in = done.contains("### T01 Approach (checklist part A)");
    assert!(filled_in, "{done}");
}

// Task `n`'s open box, about 900 bytes.
fn task(n: usize) -> String {
    format!(
        "- [ ] T{n:02} an open task {}\n      research: rendering\n",
        "word ".repeat(170)
    )
}

// A builder's tree adds boxes that carry its feature's tasks.md past the md-size bar. The hand-in rolls it over into its `tasks/` parts
// (`tasks_parts`) as it rolls the plan, so that the commit holds tasks.md within the bar and every box is read back whole.
// Asserts MARKDOWN_SIZE_CAPPED.one_writer_rolls.
#[test]
fn a_hand_in_rolls_a_tasks_md_past_the_bar_over_into_its_parts() {
    use l7r_records::features::archive::tasks_parts;
    const TASKS: &str = "specs/open/features/9001-x/tasks.md";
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
    assert!(said.stdout.contains("hand-in: specs/open/features/9001-x/tasks.md was past the 20000-byte md-size bar, so it rolled over (477 T330): its oldest open tasks moved whole into specs/open/features/9001-x/tasks/01-"), "{}", said.stdout);
    let size = git(&root, &["cat-file", "-s", &format!("{DONE}:{TASKS}")]);
    assert!(size.parse::<usize>().unwrap() <= MD_BOUND, "{size}");
    let whole = tasks_parts::full_with(&|rel: &str| {
        Some(
            git(
                &root,
                &["show", &format!("{DONE}:specs/open/features/9001-x/{rel}")],
            ) + "\n",
        )
    });
    // every box read back whole but T01's, which its hand-in ticked and archived in the same commit
    assert_eq!(whole, grown.replacen(&task(1), "", 1));
}

// The request.md of the hand-in's feature, past the md-size bar, is split into its `request/` parts as the plan and the tasks roll
// over, so that the commit holds it within the bar and the GM's words are read back whole.
// Asserts MARKDOWN_SIZE_CAPPED.units_moved_whole.
#[test]
fn a_hand_in_splits_a_request_md_past_the_bar_into_its_parts() {
    const REQUEST: &str = "specs/open/features/9001-x/request.md";
    let (_dir, root, tree) = pool("hand-in-request-split");
    commit(
        &root,
        "the tasks",
        &[(
            "specs/open/features/9001-x/tasks.md",
            "- [ ] T01 one\n- [ ] T02 two\n",
        )],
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
    assert!(said.stdout.contains("hand-in: specs/open/features/9001-x/request.md was past the 20000-byte md-size bar, so it was split (make request-split, 477 T294): its oldest dated sections moved whole into specs/open/features/9001-x/request/01-"), "{}", said.stdout);
    let size = git(&root, &["cat-file", "-s", &format!("{DONE}:{REQUEST}")]);
    assert!(size.parse::<usize>().unwrap() <= MD_BOUND, "{size}");
    // every dated section of the GM's words in the commit, the index or a part
    let held = git(
        &root,
        &[
            "grep",
            "-F",
            "the GM's words",
            DONE,
            "--",
            "specs/open/features/9001-x/",
        ],
    );
    assert!(held.lines().count() >= 3, "{held}");
    assert!(git(
        &root,
        &[
            "ls-tree",
            "--name-only",
            DONE,
            "specs/open/features/9001-x/request/"
        ]
    )
    .contains("request/01-"));
}

// A hand-in's request.md within the md-size bar is committed as it stands, no part cut and nothing said of it.
#[test]
fn a_hand_in_leaves_a_request_md_within_the_bar_whole() {
    const REQUEST: &str = "specs/open/features/9001-x/request.md";
    let (_dir, root, tree) = pool("hand-in-request-within");
    commit(
        &root,
        "the tasks",
        &[(
            "specs/open/features/9001-x/tasks.md",
            "- [ ] T01 one\n- [ ] T02 two\n",
        )],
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
    assert!(!tree.join("specs/open/features/9001-x/request").exists());
}

const INDEX: &str = "rust/gate/crates/demo/CLAUDE.md";
const CARRY: &str = "rust/gate/crates/demo/guide/01-carry-rows.md";

// A row of the demo crate's table for `path`, about 1,000 bytes.
fn row(path: &str, n: usize) -> String {
    format!(
        "|  | `{path}` (9001 T{n:02}): {} |  |\n",
        "a row's account of its module ".repeat(32)
    )
}

// A crate index of `rows`, with a parts table that names its carry part.
fn index(rows: &str) -> String {
    format!("# `rust/gate/crates/demo/` - the `demo` crate\n\nOne entry a line.\n\n| part | its rows |\n|---|---|\n| this file | every other row |\n| [`guide/01-carry-rows.md`](guide/01-carry-rows.md) | the carry (`carry.rs`, `carry/`) |\n\n| crate | look here when | builds on |\n|---|---|---|\n| `demo` | the crate | core |\n{rows}")
}

// A builder's rows carry a crate's row-index CLAUDE.md past the md-size bar. The hand-in moves them by topic from where they were
// written: a row of a topic that a guide/ part lists into that part, the largest other topic into a new part that the index lists. So
// the commit holds the index within the bar and every row once.
// Asserts MARKDOWN_SIZE_CAPPED.row_index_rolled_by_topic.
#[test]
fn a_hand_in_rolls_a_crate_index_past_the_bar_into_its_topics_parts() {
    let (_dir, root, tree) = pool("hand-in-guide-roll");
    let old: String = (1..=4).map(|n| row(&format!("kept_{n}.rs"), n)).collect();
    let carry_part = "Load this file when: the carry.\n\n| crate | look here when | builds on |\n|---|---|---|\n";
    commit(
        &root,
        "the crate's index",
        &[
            (INDEX, &index(&old)),
            (CARRY, &format!("{carry_part}{}", row("carry.rs", 50))),
            (
                "specs/open/features/9001-x/tasks.md",
                "- [ ] T01 one\n- [ ] T02 two\n",
            ),
        ],
    );
    handed_out(&root, &tree);
    let added: String = (5..=8)
        .map(|n| row(&format!("carry/step_{n}.rs"), n))
        .chain((9..=24).map(|n| row(&format!("widget/part_{n}.rs"), n)))
        .collect();
    let grown = index(&format!("{old}{added}"));
    assert!(grown.len() > MD_BOUND, "{}", grown.len());
    put(&tree, INDEX, &grown);
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let said = handed(&tree, "clone", &clear);
    landed(&said);
    assert!(said.stdout.contains("hand-in: rust/gate/crates/demo/CLAUDE.md, a crate's row index, rolled over by topic (477 T423): rows moved into rust/gate/crates/demo/guide/01-carry-rows.md, rust/gate/crates/demo/guide/02-widget-rows.md"), "{}", said.stdout);
    let show = |rel: &str| git(&root, &["show", &format!("{DONE}:{rel}")]);
    let (at_index, at_carry) = (show(INDEX), show(CARRY));
    let widget = show("rust/gate/crates/demo/guide/02-widget-rows.md");
    assert!(at_index.len() <= MD_BOUND, "{}", at_index.len());
    assert!(
        at_index.contains("| [`guide/02-widget-rows.md`](guide/02-widget-rows.md) |"),
        "{at_index}"
    );
    for n in 1..=24 {
        let held = [&at_index, &at_carry, &widget]
            .iter()
            .filter(|t| t.contains(&format!("(9001 T{n:02})")))
            .count();
        assert_eq!(held, 1, "row {n}");
    }
    assert!(at_carry.contains("`carry/step_8.rs`"), "{at_carry}");
    assert!(widget.starts_with("Load this file when:"), "{widget}");
    assert!(widget.contains("`widget/part_24.rs`"), "{widget}");
}

// A hand-in that changes a crate's row index within the bar rolls nothing over and says nothing of it.
#[test]
fn a_hand_in_leaves_a_crate_index_within_the_bar_whole() {
    let (_dir, root, tree) = pool("hand-in-guide-within");
    commit(
        &root,
        "the crate's index",
        &[
            (INDEX, &index(&row("kept_1.rs", 1))),
            (
                "specs/open/features/9001-x/tasks.md",
                "- [ ] T01 one\n- [ ] T02 two\n",
            ),
        ],
    );
    handed_out(&root, &tree);
    let grown = index(&format!("{}{}", row("kept_1.rs", 1), row("kept_2.rs", 2)));
    put(&tree, INDEX, &grown);
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let said = handed(&tree, "clone", &clear);
    landed(&said);
    assert!(
        !said.stdout.contains("rolled over by topic"),
        "{}",
        said.stdout
    );
    assert_eq!(
        git(&root, &["show", &format!("{DONE}:{INDEX}")]),
        grown.trim_end()
    );
}

// The coordinator filed T01's box and its plan stub after the tree was handed out, so the builder wrote its own section in a tree that
// never held the stub. The hand-in lays the work onto a base that holds the stub, and the filled section takes the stub's place, so
// that nobody has to merge the two by hand. A stub with no other section of its task (a build half's) is kept.
#[test]
fn a_hand_in_s_filled_section_takes_the_place_of_its_task_s_stub_filed_meanwhile() {
    let (_dir, root, tree) = pool("hand-in-stub-place");
    let tasks = "specs/open/features/9001-x/tasks.md";
    commit(
        &root,
        "the plan",
        &[(PLAN, "# Plan\n\n"), (tasks, "- [ ] T01 one\n")],
    );
    handed_out(&root, &tree);
    let stub = l7r_gate_plan::plan::template::stubs("T01")[1].clone();
    commit(
        &root,
        "T01's stub filed",
        &[(PLAN, &format!("# Plan\n\n{stub}"))],
    );
    put(&tree, PLAN, "# Plan\n\n### T01 (the fix)\n\nFilled in.\n");
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let said = handed(&tree, "clone", &clear);
    landed(&said);
    // the tick archived T01's sections with its box, so the whole plan is plan.md and plan-done.md, and the feature closed
    let whole = ["plan.md", "plan-done.md"]
        .map(|f| {
            git(
                &root,
                &["show", &format!("{DONE}:specs/closed/features/9001-x/{f}")],
            )
        })
        .concat();
    let stood = whole.contains("<why: the finding");
    assert!(!stood, "the stub stands beside the filled section: {whole}");
    assert!(
        whole.contains("Filled in."),
        "the filled section is lost: {whole}"
    );
    let told = "hand-in: specs/open/features/9001-x/plan.md: T01's unfilled stub dropped - its filled section takes its place (477 T542)";
    assert!(said.stdout.contains(told), "{}", said.stdout);
}

// The builder's tree rolled a plan over while the base ticked T02, so T02's unfilled stub comes in a part file the base never held, out
// of reach of the section merge that drops it from plan.md. The hand-in drops it, in its own feature's plan and in another's that it
// changed, with the part this empties. The stub of a task still open stands, and the archived section is untouched.
#[test]
fn a_hand_in_brings_back_no_stub_of_a_task_the_base_ticked_and_archived_meanwhile() {
    use l7r_records::features::archive::plan_parts::{END, MARK};
    let (_dir, root, tree) = pool("hand-in-stub-back");
    let stub = |t: &str| l7r_gate_plan::plan::template::stubs(t)[1].clone();
    let head = "# Plan\n\n## Task sections\n\n";
    let dirs = ["specs/open/features/9001-x", "specs/open/features/9002-y"];
    let commit_all = |subject: &str, files: &[(&str, &str)]| {
        for (name, text) in files {
            for d in dirs {
                put(&root, &format!("{d}/{name}"), text);
            }
        }
        commit(&root, subject, &[]);
    };
    let plan = format!("{head}{}\n{}", stub("T02"), stub("T03"));
    let open = "- [ ] T01 one\n- [ ] T02 two\n- [ ] T03 three\n";
    commit_all("the stubs filed", &[("plan.md", &plan), ("tasks.md", open)]);
    handed_out(&root, &tree);
    // the base ticks T02: its built section archived, its stub gone from the plan
    let built = "# Plan, done\n\n### T02 (the fix)\n\nBuilt.\n";
    commit_all(
        "T02 built and ticked",
        &[
            ("plan.md", &format!("{head}{}", stub("T03"))),
            ("tasks.md", "- [ ] T01 one\n- [ ] T03 three\n"),
            ("tasks-done.md", "# Tasks, done\n\n- [x] T02 two\n"),
            ("plan-done.md", built),
        ],
    );
    // the tree's roll-over of the same plan, a part for each stub
    let listed = format!("{head}{MARK}\n- `plan/01-t02.md`\n- `plan/02-t03.md`\n{END}\n");
    for d in dirs {
        put(&tree, &format!("{d}/plan.md"), &listed);
        for (name, t) in [("01-t02", "T02"), ("02-t03", "T03")] {
            let part = format!("<!-- Part of {d}/plan.md -->\n\n{}", stub(t));
            put(&tree, &format!("{d}/plan/{name}.md"), &part);
        }
    }
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let said = handed(&tree, "clone", &clear);
    landed(&said);
    for d in dirs {
        let show = |rel: &str| git(&root, &["show", &format!("{DONE}:{d}/{rel}")]) + "\n";
        let whole = plan_parts::full_with(&|rel: &str| Some(show(rel)));
        assert!(
            !whole.contains("### T02"),
            "{d}: T02's stub is back: {whole}"
        );
        assert!(whole.contains("### T03 Approach"), "{d}: {whole}");
        let parts = git(
            &root,
            &["ls-tree", "--name-only", DONE, &format!("{d}/plan/")],
        );
        assert_eq!(parts, format!("{d}/plan/02-t03.md"));
        assert_eq!(plan_parts::listed(&show("plan.md")), ["plan/02-t03.md"]);
        let done = show("plan-done.md");
        assert_eq!(done.matches("### T02").count(), 1, "{done}");
        let told = format!("hand-in: {d}/plan/01-t02.md: the unfilled stub of T02 dropped - the base has closed it and holds no open section of it (494 T68)");
        assert!(said.stdout.contains(&told), "{}", said.stdout);
    }
}
