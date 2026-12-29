// Tests of `karo-gate task-add`: the next id, the file it writes, the template and its questions of performance work, and each refusal and
// raise.

use karo_gate_core::ci::fixtures::put;
use karo_gate_core::ci::fixtures::task_files;
use karo_gate_task_tree::told::Told;

use super::{lacks_red_exit, next_id};
use crate::held::{described, layout_world, published};
pub(super) use crate::world::common_of;

// An environment of the given names, a filing's type and its sort of work given where `pairs` gives no type: an open feature's task owes
// them, and a test that asks of something else leaves them out. One with a benefit is a speed-up too. One that asks of a filing with no type says `("TASK_TYPE", "")`.
pub(super) fn env_of(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
    let has = |name: &str| pairs.iter().any(|(k, _)| *k == name);
    let (typed, speed) = (has("TASK_TYPE"), has("TASK_BENEFIT"));
    let given = crate::tests::env_of(pairs);
    // a tooling filing names its process rule; one that tests a filing without says so
    let tooling = |(k, v): &(&str, &str)| *k == "TASK_KIND" && v.trim().ends_with("/tooling");
    let ruled = pairs.iter().any(tooling) && !has("NO_RULE");
    move |k| {
        given(k).or_else(|| {
            if k == "TASK_RULE" {
                return ruled.then(|| "none: a test's own task".to_owned());
            }
            let left = match k {
                "TASK_TYPE" if speed => "Lane, Speed-up",
                "TASK_TYPE" => "Lane",
                "TASK_SORT" => "changed",
                _ => return None,
            };
            (!typed).then(|| left.to_owned())
        })
    }
}

// [`super::cli`] with an environment that names nothing, so that a variable the session exports, such as `QUICK_OK`, changes no
// test. A test that wants a variable names it to `cli_with`.
fn cli(words: &[String], cwd: &std::path::Path, title: &str) -> crate::Reply {
    super::cli_with(words, cwd, title, &env_of(&[]))
}

// [`super::cli_kind_with`], its `PRIORITY=no` given where `env` names none: what each asks beside it is asked of a filing that
// says it.
fn cli_no_priority(
    words: &[String],
    cwd: &std::path::Path,
    title: &str,
    env: crate::tick::Env,
) -> crate::Reply {
    let said = answered(title, env);
    super::cli_kind_with(words, cwd, title, &said)
}

// `env`, a filing of `title`, with what a test that asks of something else leaves out: no priority, and code to land with no part of it
// apart, but where the title or its kind is one a builder that compiles nothing takes.
fn answered<'a>(title: &'a str, env: crate::tick::Env<'a>) -> impl Fn(&str) -> Option<String> + 'a {
    let light = karo_queue::builder_queue::light::line(title)
        || env("TASK_KIND").is_some_and(|k| k.starts_with("docs"));
    move |k| {
        let left = match k {
            "TASK_PRIORITY" => "no",
            "TASK_RESEARCH" => "rendering",
            "TASK_LANDS_CODE" if !light => "the gate's code",
            "TASK_DOCS_MINUTES" => "0",
            _ => return env(k),
        };
        env(k).or_else(|| Some(left.to_owned()))
    }
}

// The test's files committed, and `origin/main` and `develop` moved to them: the next id is read from both and from `main` too, and one left
// at the fixture's first commit would still hold the fixture's own ids.
pub(super) fn landed(root: &std::path::Path) {
    crate::git(root, &["add", "-A"]);
    crate::git(root, &["commit", "-qm", "the test's files"]);
    published(root);
    crate::git(root, &["update-ref", "refs/heads/develop", "HEAD"]);
}

pub(super) fn words(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| (*s).to_owned()).collect()
}

// Feature 9001's open tasks in the tree `root` as a list's lines, each task's own file among them, a `touches` that names nothing and the
// questions of [`env_of`]'s own type left out.
pub(super) fn listed(root: &std::path::Path) -> String {
    let lines =
        karo_records::features::task_view::open_tasks(&root.join("specs/open/features/9001-x"));
    lines
        .replace("[touches: none] ", "")
        .replace("[questions: Aim, Lane] ", "")
}

// Feature 9001's plan.md in the tree `root` with the text of each open task's own file after it.
pub(super) fn sections(root: &std::path::Path) -> String {
    use karo_records::features::task_view::{of_dir, with_sections};
    let d = root.join("specs/open/features/9001-x");
    let plan = std::fs::read_to_string(d.join("plan.md")).unwrap_or_default();
    with_sections(plan, &of_dir(&d), true)
}

#[test]
fn a_task_takes_the_next_id_and_its_file_holds_its_title_and_its_section() {
    let (_dir, root) = quick_repo("task-add");
    let d = root.join("specs/open/features/9001-x");
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [x] T01 done\n- [ ] T02 quotes (385 T147)\n- [ ] GM review (make gm-reviewed F=9001)\n",
    );
    put(
        &root,
        "specs/open/features/9001-x/plan.md",
        "## T03 a section\n\n## T04 - the close\n",
    );
    put(
        &root,
        "specs/open/features/9001-x/plan-done.md",
        "  - [X] T07b archived\n",
    );
    own_file::put_lists(&root);
    landed(&root);
    assert_eq!(next_id(&d).unwrap(), "T08");
    // an id archived in tasks-done.md is taken
    put(
        &root,
        "specs/open/features/9001-x/tasks-done.md",
        "- [x] T09 archived\n",
    );
    assert_eq!(next_id(&d).unwrap(), "T10");
    std::fs::remove_file(d.join("tasks-done.md")).unwrap();
    research::judged(&root);
    let said = cli(
        &words(&["9001", "--physical", "--performance"]),
        &root,
        " [benefit: 3 min/day, GUESS] the next thing ",
    );
    assert_eq!(said.code, 0, "{}", said.stderr);
    // the ticked T01 is left for the writer onto staging to archive
    assert_eq!(said.stdout, "task-add: T08 filed in specs/open/features/9001-x/tasks/F9001.T08.md\ntask-add: make quick's checks over it: clean (3 run)\n");
    // the lists stay as they were, the ticked T01 a file of its own
    let bare = bytes(&root);
    assert!(String::from_utf8(bare.0.unwrap())
        .unwrap()
        .starts_with("- [ ] GM review "));
    assert_eq!(bare.1.unwrap(), b"## T03 a section\n\n## T04 - the close\n");
    let tasks = listed(&root);
    let line = "- [ ] T08 [perf] [benefit: 3 min/day, GUESS] [questions: Aim, Lane, Speed-up] [rule: unsettled] the next thing\n      research: physical\n";
    assert!(tasks.contains(line), "{tasks}");
    let plan = sections(&root);
    let own = std::fs::read_to_string(d.join("tasks/F9001.T08.md")).unwrap();
    assert!(own.contains("      - [ ] research pass  - [ ] source-reader confirmed"));
    assert!(plan.contains("### T08 (<why:"), "{plan}");
    assert!(plan.contains("### T08 Questions: Speed-up, other work ("));
    // a title that names no kind is asked every item of the approach checklist
    assert!(plan.contains("\n7. **The search smell.**"));
    // a section of the caller's, its item 6 lacking the red exit: warned, filed
    // Asserts PLAN_LINTED_BEFORE_REVIEW.red_exit_routed.
    put(
        &root,
        "section.md",
        "### {T} Approach\n\n6. **The exits.** Green: done.\n",
    );
    let own = cli(&words(&["9001", "--section", "section.md"]), &root, "mine");
    assert_eq!(own.code, 0);
    assert!(
        own.stderr.contains("checklist item 6 routes no red exit")
            && !own.stdout.contains("template")
    );
    assert!(sections(&root).contains("### T09 Approach\n\n6. **The exits.** Green: done.\n"));
    // a title over several lines (a carried finding's list) is filed as one line, its box whole
    let joined = cli(
        &words(&["9001"]),
        &root,
        "rows in:\n- 06:5 a.rs;\n\n  - 06:7 b.rs.\n",
    );
    assert_eq!(joined.code, 0, "{}", joined.stderr);
    assert!(listed(&root)
        .contains("- [ ] T10 [rule: unsettled] rows in: - 06:5 a.rs; - 06:7 b.rs.\n      research: rendering\n"));
}

// The id takes the feature's own width: the widest of its zero-padded ids, or two digits where it has none. In a feature numbered
// from T001 a T76 would read as another task than T076 to a reader, a brief and a tick.
#[test]
fn the_id_takes_the_feature_s_own_width() {
    let (_dir, root) = quick_repo("task-add-width");
    let d = root.join("specs/open/features/9001-x");
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [x] T001 first\n- [ ] T075 a unit\n- [ ] T37 filed by hand\n",
    );
    assert_eq!(next_id(&d).unwrap(), "T076");
    // past the width: as wide as the number is
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [x] T001 first\n- [ ] T099 a unit\n",
    );
    assert_eq!(next_id(&d).unwrap(), "T100");
    // no zero-padded id: two digits
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [x] T10 a\n- [ ] T11 b\n",
    );
    assert_eq!(next_id(&d).unwrap(), "T12");
}

// A split archive's ids are read from its index: the tree's, and the one on `main` and `origin/main` once the tree's is gone.
#[test]
fn a_split_archive_s_ids_are_read_from_its_index_here_and_on_the_refs() {
    let (_dir, root) = quick_repo("task-add-split");
    let d = root.join("specs/open/features/9001-x");
    put(
        &root,
        "specs/open/features/9001-x/tasks-done.md",
        "- [x] T20 archived\n",
    );
    karo_records::features::archive::fold(&d, true).unwrap();
    assert!(!d.join("tasks-done.md").exists());
    // the tree's index alone: neither ref holds one, so each show of it fails
    assert_eq!(next_id(&d).unwrap(), "T21");
    landed(&root);
    std::fs::remove_dir_all(d.join("archive")).unwrap();
    // the refs' index, the tree holding none
    assert_eq!(next_id(&d).unwrap(), "T21");
}

// Asserts PLAN_LINTED_BEFORE_REVIEW.red_exit_routed: `make task-add` reads item 6 as `make decide` and `make plan-delta` do - the
// whole item, either command routing it.
#[test]
fn the_red_exit_is_read_as_the_plan_lint_reads_it() {
    let block = |six: &str| {
        format!("### {{T}} Approach (checklist part A)\n\n5. **The order.** x\n{six}\n7. **The search smell.** none\n")
    };
    assert!(!lacks_red_exit(&block(
        "6. **The exits.** Green: landed. Red: raised with the GM's words (`make budget-change`)."
    )));
    assert!(!lacks_red_exit(&block(
        "6. **The exits.** Green: landed.\n   Red: ruled through `make arbiter-ask`."
    )));
    assert!(lacks_red_exit(&block(
        "6. **The exits.** Green: landed. Red: set down."
    )));
    // the command named in a later item routes nothing
    assert!(lacks_red_exit(&block(
        "6. **The exits.** Green: landed.\n7. `make arbiter-ask`"
    )));
}

#[test]
fn each_refusal_and_raise() {
    let (_dir, root) = quick_repo("task-add-refusals");
    let d = root.join("specs/open/features/9001-x");
    let usage = |args: &[&str], title: &str| cli(&words(args), &root, title).code;
    assert_eq!(usage(&["9001"], "  "), 2);
    assert_eq!(usage(&[], "t"), 2);
    assert_eq!(usage(&["9001", "extra"], "t"), 2);
    assert_eq!(usage(&["9001", "--section"], "t"), 0);
    let none = cli(&words(&["99999"]), &root, "t");
    assert!(
        none.code == 2
            && none
                .stderr
                .contains("no single feature 99999 with a plan.md under")
    );
    // the builder of a lane repair, briefed F=main, is told the feature to file under
    let main = cli(&words(&["main"]), &root, "t");
    assert_eq!((main.code, main.stderr.as_str()), (2, "task-add: F=main is a lane repair's holder, no feature of its own: file a defect of the lane, its repairs or the builders' tooling under F=477 (the follow-ups of 468, the landing lane's, closed), and one in a feature's own code under that feature (`git log -1 --format=%s -- <path>` names it)\n"));
    let missing = cli(&words(&["9001", "--section", "nope.md"]), &root, "t");
    assert_eq!(
        (missing.code, missing.stderr.as_str()),
        (2, "task-add: SECTION=nope.md is not a file\n")
    );
    // a SECTION= file that is not UTF-8 raises
    put(&root, "bad.md", "x");
    std::fs::write(root.join("bad.md"), [0xff]).unwrap();
    let bad = ["9001", "--section", "bad.md"];
    assert_eq!(cli(&words(&bad), &root, "t").code, 1);
    // so does an archive the id is read from
    std::fs::write(d.join("plan-done.md"), [0xff]).unwrap();
    assert_eq!(cli(&words(&["9001"]), &root, "t").code, 1);
    std::fs::remove_file(d.join("plan-done.md")).unwrap();
    // a folder that takes no new file
    let mode = |m: u32| {
        let to = std::os::unix::fs::PermissionsExt::from_mode(m);
        std::fs::set_permissions(d.join("tasks"), to).unwrap();
    };
    mode(0o555);
    let blocked = cli(&words(&["9001"]), &root, "t");
    mode(0o755);
    assert_eq!(blocked.code, 1, "{}", blocked.stderr);
    std::fs::write(d.join("tasks.md"), [0xff]).unwrap();
    assert_eq!(cli(&words(&["9001"]), &root, "t").code, 1);
    assert_eq!(crate::task_add::cli(&words(&[]), &root, "").code, 2);
}

// Files past a megabyte. At `fancy_regex`'s default limit a word-boundary pattern's search errs past a million steps, about one a
// character: a scan for the id that skipped the error without advancing would spin. The id is read to the end, bounded here so that the test cannot spin.
#[test]
fn the_next_id_is_read_past_a_megabyte() {
    let (dir, d) = crate::held::inited("task-add-past-limit");
    task_files(&d, "- [ ] T01 a\n");
    let filler = "plain words of a finished section\n".repeat(40_000);
    std::fs::write(
        d.join("plan-done.md"),
        format!("{filler}## T41 the last archived\n"),
    )
    .unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    let repository = dir.sharing();
    let _scan = std::thread::spawn(move || {
        repository();
        tx.send(next_id(&d))
    });
    let id = rx
        .recv_timeout(std::time::Duration::from_secs(20))
        .expect("the id's scan spun past its bound");
    assert_eq!(id.unwrap(), "T42");
}

// A task filed with `PERF=1` and one with a `[perf]` title are read as performance work by the one reader the set-down guard and `make
// task-start` share, by their line alone; a plain task is not. `PERF=1` gets the Speed-up list too, once, and is refused
// where its page cannot be read.
#[test]
fn perf_1_and_a_perf_title_each_file_a_task_the_reader_calls_performance_work() {
    use karo_queue::builder_queue::perf::performance;
    let (_dir, root) = quick_repo("task-add-perf");
    task_files(&root.join("specs/open/features/9001-x"), "- [x] T01 done\n");
    put(&root, "specs/open/features/9001-x/plan.md", "");
    std::fs::write(root.join("docs/process/question-lists/aim.md"), [0xff]).unwrap();
    landed(&root);
    let gate = "[benefit: 1 min/day, GUESS] a faster gate";
    let unread = cli(&words(&["9001", "--performance"]), &root, gate);
    assert_eq!(unread.code, 2, "{}", unread.stderr);
    let page = "docs/process/question-lists/aim.md: ";
    assert!(unread.stderr.contains(page), "{}", unread.stderr);
    own_file::put_lists(&root);
    landed(&root);
    let title_of = |id: &str| {
        let tasks = listed(&root);
        let line = tasks
            .lines()
            .find(|l| l.starts_with(&format!("- [ ] {id} ")))
            .unwrap()
            .to_owned();
        line[format!("- [ ] {id} ").len()..].to_owned()
    };
    assert_eq!(
        cli(
            &words(&["9001", "--performance"]),
            &root,
            "[benefit: 1 min/day, GUESS] a faster gate"
        )
        .code,
        0
    );
    assert_eq!(
        cli(
            &words(&["9001"]),
            &root,
            "[perf] [benefit: 1 min/day, GUESS] a faster loop"
        )
        .code,
        0
    );
    assert_eq!(cli(&words(&["9001"]), &root, "a plain task").code, 0);
    let plan = sections(&root);
    assert_eq!(
        title_of("T03"),
        "[perf] [benefit: 1 min/day, GUESS] [rule: unsettled] a faster loop"
    );
    assert_eq!(
        plan.matches("### T02 Questions: Speed-up, other work (")
            .count(),
        1
    );
    // the aim is asked of it first, once, and the other two are asked their own type's list alone
    assert_eq!(
        plan.matches("### T02 Questions: Aim, any work (").count(),
        1
    );
    assert_eq!(plan.matches("Questions: Speed-up").count(), 1);
    assert!(performance("T02", &title_of("T02"), ""));
    assert!(performance("T03", &title_of("T03"), ""));
    assert!(!performance("T04", &title_of("T04"), &plan));
    // a SECTION= file that carries the list gets no second
    put(
        &root,
        "had.md",
        "### {T} (why)\n\n### {T} Questions: Speed-up, other work (x)\n\nmine\n",
    );
    let had = words(&["9001", "--performance", "--section", "had.md"]);
    assert_eq!(cli(&had, &root, gate).code, 0);
    let plan = sections(&root);
    assert_eq!(plan.matches("Questions: Speed-up").count(), 2);
}

// BUGFIX= tags the box `[bugfix]`, which the scheduling policy's one reader calls a process bugfix; a title that carries the tag
// already is not tagged twice, and a plain filing is no bugfix.
#[test]
fn bugfix_1_tags_the_box_the_policy_reads_as_a_process_bugfix() {
    use karo_queue::builder_queue::policy::bugfix;
    let (_dir, root) = quick_repo("task-add-bugfix");
    task_files(&root.join("specs/open/features/9001-x"), "- [x] T01 done\n");
    landed(&root);
    let fix = |title: &str| cli(&words(&["9001", "--bugfix"]), &root, title).code;
    assert_eq!(fix("the lane drops a superseded change"), 0);
    assert_eq!(fix("[bugfix] tagged by its author"), 0);
    assert_eq!(cli(&words(&["9001"]), &root, "a plain task").code, 0);
    let tasks = listed(&root);
    // each box's title after its id, in filing order (the ids are the fixture's next free ones)
    let titles: Vec<&str> = tasks
        .lines()
        .filter_map(|l| l.strip_prefix("- [ ] "))
        .filter_map(|l| l.split_once(' ').map(|(_, t)| t))
        .collect();
    assert_eq!(
        titles,
        vec![
            "[bugfix] [rule: unsettled] the lane drops a superseded change",
            "[bugfix] [rule: unsettled] tagged by its author",
            "[rule: unsettled] a plain task"
        ]
    );
    assert!(bugfix(titles[0]) && bugfix(titles[1]) && !bugfix(titles[2]));
    // the usage names it
    let usage = cli(&words(&["9001", "--bugfix"]), &root, "").stderr;
    assert!(usage.contains("[BUGFIX=\"<severity>"));
}

// BLOCKING=1 tags the box `[blocking]`, the class the scheduling policy ranks above every other but `[detection]`. Beside BUGFIX=
// both tags are written, blocking first; a title that carries the tag already is not tagged twice.
#[test]
fn blocking_1_tags_the_box_the_policy_ranks_above_every_class() {
    use karo_queue::builder_queue::policy::{blocking, bugfix};
    let (_dir, root) = quick_repo("task-add-blocking");
    task_files(&root.join("specs/open/features/9001-x"), "- [x] T01 done\n");
    landed(&root);
    let file = |flags: &[&str], title: &str| {
        let mut w = vec!["9001"];
        w.extend_from_slice(flags);
        cli(&words(&w), &root, title).code
    };
    assert_eq!(file(&["--blocking"], "the runner stops the wrong lane"), 0);
    assert_eq!(file(&["--blocking", "--bugfix"], "both classes"), 0);
    assert_eq!(file(&["--blocking"], "[blocking] tagged by its author"), 0);
    let tasks = listed(&root);
    let titles: Vec<&str> = tasks
        .lines()
        .filter_map(|l| l.strip_prefix("- [ ] "))
        .filter_map(|l| l.split_once(' ').map(|(_, t)| t))
        .collect();
    assert_eq!(
        titles,
        vec![
            "[blocking] [rule: unsettled] the runner stops the wrong lane",
            "[blocking] [bugfix] [rule: unsettled] both classes",
            "[blocking] [rule: unsettled] tagged by its author"
        ]
    );
    assert!(titles.iter().all(|t| blocking(t)));
    assert!(!bugfix(titles[0]) && bugfix(titles[1]));
    let usage = cli(&words(&["9001", "--blocking"]), &root, "").stderr;
    assert!(usage.contains("[BLOCKING=1]"));
}

// A repository in the develop branch layout ([`layout_world`]: the coordinator's tree `<checkout>/.worktrees/coordinator`, named in
// the registry) and its quick, held in memory (`held.rs`). It answers the coordinator's tree, where a filing is made; a pool tree is
// `.worktrees/<role>` beside it ([`tree`]).
pub(super) fn quick_repo(tag: &str) -> (Told, std::path::PathBuf) {
    let (dir, root) = layout_world(tag);
    own_file::put_lists(&root);
    crate::git(&root, &["add", "-A"]);
    crate::git(&root, &["commit", "-qm", "the question lists"]);
    described();
    (dir, root)
}

// A tree `<checkout>/.worktrees/<role>` beside [`quick_repo`]'s coordinator `root`, detached at its HEAD.
pub(super) fn tree(root: &std::path::Path, role: &str) -> std::path::PathBuf {
    let at = common_of(root).with_file_name(".worktrees").join(role);
    let (code, _) = crate::git(
        root,
        &["worktree", "add", "-q", "--detach", &at.to_string_lossy()],
    );
    assert_eq!(code, Some(0));
    at
}

// Feature 9001's tasks.md, where it has one, its plan.md, and its tasks' own files by their names and texts.
type Held = (Option<Vec<u8>>, Option<Vec<u8>>, Vec<(String, String)>);

fn bytes(root: &std::path::Path) -> Held {
    let d = root.join("specs/open/features/9001-x");
    let own = karo_records::features::task_view::of_dir(&d);
    let text = |f| {
        let at = karo_records::features::task_view::on_disk(&d, f);
        std::fs::read_to_string(at).unwrap()
    };
    (
        std::fs::read(d.join("tasks.md")).ok(),
        std::fs::read(d.join("plan.md")).ok(),
        own.iter().map(|f| (f.id().to_owned(), text(f))).collect(),
    )
}

// [`bytes`] once the fixture's finished plan section, T09's, is archived, so that a test compares files holding no
// finished task.
fn archived_first(root: &std::path::Path) -> Held {
    let d = root.join("specs/open/features/9001-x");
    assert_eq!(karo_gate_plan::plan::archive_finished(&d), ["T09"]);
    bytes(root)
}

// A sequential `make quick` stops at its first red, so a check already red EARLIER (the fixture's `early.sh`) would hide the line's
// own failure in a later one: each check runs to its own end, and the refusal names the line's failure alone.
#[test]
fn an_earlier_red_check_does_not_hide_the_line_s_own() {
    let (_dir, root) = quick_repo("task-add-quick-early");
    put(&root, "early-red", "");
    let before = archived_first(&root);
    let refused = cli(&words(&["9001"]), &root, "cite FR-404 bare");
    assert_eq!(refused.code, 2, "{}", refused.stderr);
    assert!(refused.stderr.contains("cites FR-404"));
    assert!(!refused.stderr.contains("F401"), "{}", refused.stderr);
    assert_eq!(bytes(&root), before);
}

// A red that was there before the line is not its fault: the finding is in another
// task's line, and the same finding with the filing and without it - the task is kept and the red reported as already there.
#[test]
fn a_red_already_there_keeps_the_line() {
    let (_dir, root) = quick_repo("task-add-quick-already");
    task_files(
        &root.join("specs/open/features/9001-x"),
        &format!("{}- [ ] GM review (FR-401)\n", crate::tests::TASKS),
    );
    let kept = cli(&words(&["9001"]), &root, "a clean line");
    assert_eq!(kept.code, 0, "{}", kept.stderr);
    assert!(kept.stderr.contains("already red"), "{}", kept.stderr);
    assert!(kept.stderr.contains("cites FR-401"));
    let tasks = listed(&root);
    assert!(tasks.contains("- [ ] T10 [rule: unsettled] a clean line\n"));
}

// A tree whose `make quick` cannot be listed files nothing.
#[test]
fn a_quick_that_cannot_be_listed_files_nothing() {
    let (_dir, root) = layout_world("task-add-quick-none");
    let before = bytes(&root);
    let refused = cli(&words(&["9001"]), &root, "a line");
    assert_eq!(refused.code, 2, "{}", refused.stderr);
    assert!(
        refused.stderr.contains("make -n quick"),
        "{}",
        refused.stderr
    );
    assert_eq!(bytes(&root), before);
}

// The production entry, which reads the process's environment: a call with no feature is refused before anything is written.
#[test]
fn the_entry_refuses_a_call_with_no_feature() {
    let d = std::env::temp_dir();
    assert_ne!(super::cli(&[], &d, "").code, 0);
    assert_eq!(super::process_env("KARO_NO_SUCH_VARIABLE_T444"), None);
}

mod asks;
mod benefit;
mod cap;
mod change;
mod checklist;
// CLOSE_OUT=: a close-out's fix round, held from the run list
mod close_out;
mod close_out_filings;
mod closed;
mod compiler;
mod concurrent;
// DETECTION=1: held by no filing hold
mod detection;
// the filings kept on real programs
mod e2e;
mod figure;
mod follow;
mod in_flight;
mod kind;
mod look;
mod md_size;
mod one_writer;
mod own_file;
mod priority;
mod procedure;
mod programs;
mod questions;
mod rank;
mod regresses;
mod released;
mod research;
mod rule;
mod severity;
mod speed_up;
mod waits;
mod wrote;

// A task filed while the pool is paused (`make pool-pause`) is held as it is filed, and its reply says so; without a pause none is.
// A hold that cannot be written is said, the filing kept.
#[test]
fn a_filing_under_the_pools_pause_is_held_as_it_is_filed() {
    use karo_lane::pool_hold;
    let (_dir, root) = quick_repo("task-add-paused");
    task_files(&root.join("specs/open/features/9001-x"), "- [x] T01 done\n");
    landed(&root);
    let common = common_of(&root);
    let plain = cli(&words(&["9001"]), &root, "a plain task");
    assert!(
        plain.code == 0 && !plain.stdout.contains("held as it is filed"),
        "{}",
        plain.stdout
    );
    assert!(pool_hold::read(&common).is_empty());
    pool_hold::pause(&common, "the GM stopped the run", "t").unwrap();
    let held = cli(&words(&["9001"]), &root, "a task filed under the pause");
    assert_eq!(held.code, 0, "{}", held.stderr);
    assert!(
        held.stdout
            .contains(" held as it is filed - the pool is paused"),
        "{}",
        held.stdout
    );
    let h = pool_hold::read(&common);
    assert_eq!(h.len(), 1);
    assert!(h[0].reason.starts_with(pool_hold::FILED), "{}", h[0].reason);
    // the scratch file the hold's write goes through blocked: the filing kept, the hold's failure said with the command that holds it
    let scratch = common.join(format!("{}.{}.tmp", pool_hold::FILE, std::process::id()));
    std::fs::create_dir_all(scratch.join("x")).unwrap();
    let unheld = cli(
        &words(&["9001"]),
        &root,
        "another task filed under the pause",
    );
    std::fs::remove_dir_all(&scratch).unwrap();
    assert_eq!(unheld.code, 0, "{}", unheld.stderr);
    assert!(
        unheld.stderr.contains("not held as it is filed"),
        "{}",
        unheld.stderr
    );
}

// A task filed while `make pool-hold FILINGS=on` stands, the pool NOT paused, is held as it is filed too.
#[test]
fn a_filing_under_the_hold_on_filing_is_held_as_it_is_filed() {
    use karo_lane::pool_hold;
    let (_dir, root) = quick_repo("task-add-on-file");
    task_files(&root.join("specs/open/features/9001-x"), "- [x] T01 done\n");
    landed(&root);
    let common = common_of(&root);
    pool_hold::filings_on(&common, "the GM decides each filing", "t").unwrap();
    let held = cli(&words(&["9001"]), &root, "a task filed mid-run");
    assert_eq!(held.code, 0, "{}", held.stderr);
    assert!(
        held.stdout
            .contains(" held as it is filed - make pool-hold FILINGS=on stands"),
        "{}",
        held.stdout
    );
    assert_eq!(pool_hold::paused(&common), None);
    let h = pool_hold::read(&common);
    assert_eq!(h.len(), 1);
    let why = &h[0].reason;
    assert!(why.starts_with(pool_hold::FILED_ON), "{why}");
}
