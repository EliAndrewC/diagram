// Each hand-in commits its own tick, the move of its task's own file to the closed ones. Two hand-ins of one feature racing for
// `staging`'s tip so tick a file each: the loser's commit, carried onto the winner's, leaves both ticked and the third open.

use karo_gate_core::ci::fixtures::{git, put, task_file, task_text};

use super::{clear, filed, handed, handed_out, landed, DONE, HOME};

// Asserts TASK_TICK_BRANCH.tick_in_hand_in.
#[test]
fn two_hand_ins_racing_for_staging_each_tick_their_own_task() {
    let (_dir, root, t01, t02) = super::staged::two("hand-in-two-ticks");
    let open = ["T01 one", "T02 two", "T03 three"];
    filed(&root, "the tasks", &open, &[]);
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    handed_out(&root, &t01);
    handed_out(&root, &t02);
    put(&t01, "rust/a.rs", "fn a() {}\n");
    put(&t02, "rust/b.rs", "fn b() {}\n");
    // T02's hand-in moves `staging` between T01's commit and its swap: T01's is carried onto it
    let once = std::rc::Rc::new(std::cell::Cell::new(false));
    let (t02_, once_) = (t02.clone(), std::rc::Rc::clone(&once));
    let _seam = super::staged::Seam::set(move || {
        if !once_.replace(true) {
            landed(&super::staged::second(&t02_));
        }
    });
    let said = handed(&t01, &clear);
    landed(&said);
    assert!(said.stdout.contains("after a lost swap"), "{}", said.stdout);
    let tip = git(&root, &["rev-parse", "refs/heads/staging"]);
    assert_eq!(tip, git(&root, &["rev-parse", DONE]));
    let all = karo_records::features::tasks::all_text_at(&root, &tip, "9001");
    for task in ["T01", "T02"] {
        assert!(karo_records::features::tasks::archived(&all, task), "{all}");
    }
    assert!(all.contains("- [ ] T03 "), "{all}");
}

// A hand-in whose message builds another task inside it (`make builder-done ALSO=`'s `Built here:` line) ticks that task too.
// Asserts TASK_TICK_BRANCH.tick_in_hand_in.
#[test]
fn a_task_built_inside_the_hand_in_is_ticked_with_it() {
    let (_dir, root, tree) = super::pool("hand-in-tick-inside");
    let open = ["T01 one", "T02 two", "T03 three"];
    filed(&root, "the tasks", &open, &[]);
    handed_out(&root, &tree);
    put(&tree, "rust/a.rs", "fn a() {}\n");
    let args = ["T01".to_owned(), "9001".to_owned()];
    let msg = "9001 T01: the work\n\nBuilt here: T02 - built in full by this hand-in (make builder-done ALSO=)";
    let common = root.join(".git");
    let list = ["9001 T01", "9001 T02", "9001 T03"].map(str::to_owned);
    karo_lane::pool_hold::run::write_priority(&common, &list, "u").unwrap();
    super::at_head(&tree);
    landed(&super::run(&args, &tree, (msg, "", ""), &clear));
    // and both leave the priority, whose first places are for open tasks
    assert_eq!(karo_lane::pool_hold::first::names(&common), ["9001 T03"]);
    let all = karo_records::features::tasks::all_text_at(&root, DONE, "9001");
    for task in ["T01", "T02"] {
        assert!(karo_records::features::tasks::archived(&all, task), "{all}");
    }
    assert!(
        !karo_records::features::tasks::archived(&all, "T03"),
        "{all}"
    );
}

// A hand-in of a feature's last open task writes the report its closing tick asks (by the writer of `make feature-report WRITE=1`) into
// its one commit, beside its work and its tick.
// Asserts TASK_TICK_BRANCH.tick_in_hand_in.
// Asserts FEATURE_CLOSES_WITH_REPORT.hand_in_writes_report.
#[test]
fn a_hand_in_closing_its_feature_commits_its_work_tick_and_report_together() {
    let (_dir, root, tree) = super::pool("hand-in-tick-closing");
    filed(&root, "the tasks", &["T01 one"], &[]);
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    handed_out(&root, &tree);
    put(&tree, "rust/a.rs", "fn a() {}\n");
    landed(&handed(&tree, &clear));
    let tip = git(&root, &["rev-parse", "refs/heads/staging"]);
    assert_eq!(tip, git(&root, &["rev-parse", DONE]));
    let names = git(&root, &["show", "--name-only", "--format=", &tip]);
    for path in [
        "rust/a.rs",
        "specs/closed/features/9001-x/tasks/closed/F9001.T01.md",
        "specs/closed/features/9001-x/report.md",
    ] {
        assert!(names.lines().any(|l| l == path), "{path}: {names}");
    }
    let all = karo_records::features::tasks::all_text_at(&root, DONE, "9001");
    assert!(
        karo_records::features::tasks::archived(&all, "T01"),
        "{all}"
    );
}

// In the open folder, that feature goes to the closed ones in the same commit; one that cannot move commits nothing.
// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
// Asserts TASK_TICK_BRANCH.tick_in_hand_in.
#[test]
fn a_hand_in_closing_its_feature_in_the_open_folder_moves_it_to_the_closed_ones() {
    let open = "specs/open/features/9001-x";
    let world = |tag: &str, more: &[(&str, &str)]| {
        let (dir, root, tree) = super::pool(tag);
        filed(&root, "the new layout", &["T01 one"], more);
        git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
        handed_out(&root, &tree);
        put(&tree, "rust/a.rs", "fn a() {}\n");
        (dir, root, tree)
    };
    let (_dir, root, tree) = world("hand-in-shelved", &[]);
    let said = handed(&tree, &clear);
    landed(&said);
    let all = git(&root, &["ls-tree", "-r", "--name-only", DONE, "specs/"]);
    assert!(
        all.contains("specs/closed/features/9001-x/report.md"),
        "{all}"
    );
    assert!(!all.contains(open), "{all}");
    // a file stands where the folder of the closed ones would be made
    let (_dir, root, tree) = world("hand-in-unmoved", &[("specs/closed", "x\n")]);
    let said = handed(&tree, &clear);
    assert_ne!(said.code, 0);
    assert!(
        said.stderr.contains("specs/closed/features: "),
        "{}",
        said.stderr
    );
    assert!(!super::holds(&root, DONE));
}

// A hand-in whose tick refuses commits nothing: the work stands applied and uncommitted, and the tick's words are said. A task that its
// message builds inside it and its feature does not hold is such a refusal.
// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
// Asserts TASK_TICK_BRANCH.tick_in_hand_in.
#[test]
fn a_hand_in_whose_tick_refuses_commits_nothing() {
    let (_dir, root, tree) = super::pool("hand-in-tick-refused");
    filed(&root, "the tasks", &["T01 one", "T02 two"], &[]);
    handed_out(&root, &tree);
    put(&tree, "rust/a.rs", "fn a() {}\n");
    let args = ["T01".to_owned(), "9001".to_owned()];
    let msg = "9001 T01: the work\n\nBuilt here: T05 - built in full by this hand-in (make builder-done ALSO=)";
    super::at_head(&tree);
    let said = super::run(&args, &tree, (msg, "", ""), &clear);
    super::nothing_done(
        &root,
        &said,
        2,
        "hand-in: refused by the tick - nothing committed",
    );
    super::has(&said.stderr, "9001 T05's tick refused:");
    // the work staged as the hand-in staged it; T01's tick, run before T05's refused, wrote nothing that stays (its archive part)
    assert_eq!(git(&tree, &["status", "--porcelain"]), "A  rust/a.rs");
    assert!(tree.join(task_file(HOME, "T01")).is_file());
}

// Writes T01's plan section, which names two tasks as built here, and its review's verdict: CLEAR where `clear`, else BLOCKED.
fn section(tree: &std::path::Path, clear: bool) {
    let own =
        "### T01 (the host)\n\nBuilt here: T02 - the same work\nBuilt here: T03 - ticked since\n";
    task_text(tree, HOME, "T01", own);
    put(tree, &format!("{HOME}/plan.md"), "# Plan\n");
    let plan = karo_records::features::archive::plan_parts::full(&tree.join(HOME));
    let text = karo_os::plan_text::task_sections(&plan)["T01"].clone();
    let sha = karo_base::sha256::hex(text.as_bytes());
    let verdict = if clear { "CLEAR" } else { "BLOCKED" };
    let review = serde_json::json!({"tasks": {"T01": {"verdict": verdict, "section_sha256": sha}}});
    karo_records::features::testkit::review(&tree.join(HOME), review.to_string());
}

// T01's tree, its section as [`section`] writes it and its brief of `kind`.
fn host(
    tag: &str,
    clear_section: bool,
    kind: &str,
) -> (super::TempDir, std::path::PathBuf, std::path::PathBuf) {
    let (dir, root, tree) = super::pool(tag);
    karo_gate_core::ci::fixtures::tasks_done(&root, HOME, &["T03 three"]);
    let open = ["T01 one", "T02 two", "T04 four"];
    filed(&root, "the tasks", &open, &[]);
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    handed_out(&root, &tree);
    let brief =
        serde_json::json!({"event": "brief", "tree": tree, "detail": "9001 T01", "kind": kind});
    put(&root, ".git/builder-pool.log", &format!("{brief}\n"));
    put(&tree, "rust/a.rs", "fn a() {}\n");
    section(&tree, clear_section);
    (dir, root, tree)
}

// What T01's hand-in from [`host`]'s tree with `msg` would tick and say: whether T02 is among the tasks it closes, and its message.
fn built_here(tag: &str, clear_section: bool, kind: &str, msg: &str) -> (bool, String) {
    let (_dir, _root, tree) = host(tag, clear_section, kind);
    let mut f = super::found_saying(&tree, msg);
    super::super::section_built::named(&mut f);
    let body = f.message();
    let closed = super::super::own_tick::closed(&f, &body);
    (closed.iter().any(|(_, task)| task == "T02"), body)
}

// Asserts TASK_TICK_BRANCH.tick_in_hand_in.
#[test]
fn a_hand_in_adds_what_its_clear_section_names_and_nothing_where_its_own_tick_waits() {
    let msg = "9001 T01: the work";
    let line = "Built here: T02 - as T01's plan section says";
    // one whole hand-in: what the section names is ticked in its commit and said there
    let (_dir, root, tree) = host("hand-in-section", true, "fix");
    landed(&super::handed_saying(&tree, &clear, msg));
    let all = karo_records::features::tasks::all_text_at(&root, DONE, "9001");
    let ticked = karo_records::features::tasks::archived(&all, "T02");
    let body = git(&root, &["log", "-1", "--format=%B", DONE]);
    assert!(ticked && body.contains(line), "{body}");
    // T03, ticked already, is named by no line
    assert_eq!(body.matches("Built here:").count(), 1, "{body}");
    // one ALSO= names too is named once, in ALSO's words
    let also = karo_gate_task_brief::builder_done::also(msg, "T02").unwrap();
    let (ticked, body) = built_here("hand-in-section-also", true, "fix", &also);
    assert!(ticked && !body.contains(line), "{body}");
    assert_eq!(body.matches("Built here:").count(), 1, "{body}");
    // a section not CLEAR, a task its message leaves open, a build half: none added
    let left = format!("{msg}\n\nLeaves open: T01 -> T04");
    for (tag, clear_section, kind, msg) in [
        ("hand-in-section-unclear", false, "fix", msg),
        ("hand-in-section-left", true, "fix", left.as_str()),
        ("hand-in-section-half", true, "build-half", msg),
    ] {
        let (ticked, body) = built_here(tag, clear_section, kind, msg);
        assert!(!ticked && !body.contains("Built here:"), "{tag}: {body}");
    }
}

// A standalone task's section naming another as built here has it ticked too: the first look, at the host's own file, lets it through. One
// that names none adds none.
// Asserts TASK_TICK_BRANCH.tick_in_hand_in.
#[test]
fn a_standalone_hand_in_adds_what_its_own_section_names() {
    use karo_gate_task_brief::builder_done::{found, Words};
    let (_dir, root, tree) = super::pool("hand-in-section-standalone");
    let held = karo_text::builder_pool::Tree {
        tree: tree.clone(),
        feature: "standalone".to_owned(),
        tasks: vec!["S1".to_owned()],
        since: String::new(),
    };
    super::register(&root, held);
    let home = tree.join("specs/open/standalone-tasks");
    handed_out(&root, &tree);
    let write = |id: &str, text: &str| {
        let text = format!("---\nid: {id}\ntitle: one\ntype: Lane\n---\n\n{text}");
        put(&home, &format!("{id}.md"), &text);
    };
    write("S2", "none\n");
    let asked = |own: &str| {
        write("S1", own);
        let plan = karo_records::features::task_view::with_sections(
            String::new(),
            &karo_records::features::task_view::of_dir(&home),
            true,
        );
        let text = karo_os::plan_text::task_sections(&plan)["S1"].clone();
        let sha = karo_base::sha256::hex(text.as_bytes());
        let review =
            serde_json::json!({"tasks": {"S1": {"verdict": "CLEAR", "section_sha256": sha}}});
        karo_records::features::testkit::review(&home, review.to_string());
        let args = ["S1".to_owned(), "standalone".to_owned()];
        let words = Words {
            msg: "S1: the work",
            guard: "",
            model: "",
        };
        let mut f = found(&args, &tree, words).unwrap();
        super::super::section_built::named(&mut f);
        f.message().contains("Built here: S2")
    };
    assert!(asked("### S1 (the host)\n\nBuilt here: S2 - its half\n"));
    assert!(!asked("### S1 (the host)\n\nalone\n"));
}
