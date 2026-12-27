// A feature with ticked tasks and no plan review: a push asks its review only where it ticks a task, changes a section of the plan or takes
// the record away; the hand-in is told of it.

use l7r_gate_core::ci::fixtures::{plan_files, relist, task_files, whole_plan};
use std::path::{Path, PathBuf};

use super::super::super::template::stubs;
use super::super::super::tests::{current, feature_at, git, repo, repo_at};
use super::super::{newly_held, push_owed, standalone_held, unreviewed};

const DONE: &str = "## T04 the drain\n\n- one drain a tub\n\n";

// Feature 476, its T04 ticked and its section still in plan.md, T05 open, no review of it, committed at review-tier `tier`.
fn world(root: l7r_os::tempdir::TempDir) -> (l7r_os::tempdir::TempDir, PathBuf) {
    let plan = format!("# plan\n\nThe yard.\n\n{DONE}## T05 the bath\n\n- by the kitchen\n");
    let dir = feature_at(&root, Some(&plan), None, "476-x");
    let tasks = "# Tasks\n\n- [x] T04 the drain\n- [ ] T05 once R0 lands: the bath\n";
    task_files(&dir, tasks);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    (root, dir)
}

// `file` of the feature with `from` made `to`.
fn edit(dir: &Path, file: &str, from: &str, to: &str) {
    if file == "plan.md" {
        let text = whole_plan(dir);
        assert!(text.contains(from), "{file}: {from}");
        plan_files(dir, text.replace(from, to));
        return;
    }
    let text = std::fs::read_to_string(dir.join(file)).unwrap();
    assert!(text.contains(from), "{file}: {from}");
    std::fs::write(dir.join(file), text.replace(from, to)).unwrap();
}

// `change` committed on a fresh world: the rules its push is held on, and what the hand-in is told of it.
fn pushed(change: impl Fn(&Path)) -> (Vec<&'static str>, Vec<(String, Option<String>)>) {
    let (root, dir) = world(repo());
    change(&dir);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "work"]);
    let owed = push_owed(&root, "HEAD^..HEAD", "HEAD");
    let told = unreviewed(&root, "HEAD^..HEAD", "HEAD");
    (owed.into_iter().map(|(_, rule, _)| rule).collect(), told)
}

const MISSING: [&str; 1] = ["plan-review-missing"];

// Asserts PLAN_REVIEWED_BEFORE_TICK.push_scope.
#[test]
fn an_open_task_s_line_reworded_or_text_moved_unchanged_asks_no_plan_review() {
    let quiet = (
        Vec::new(),
        vec![("specs/open/features/476-x".to_owned(), None)],
    );
    // one open task's line reworded
    let reworded = |d: &Path| {
        edit(
            d,
            "tasks/F476.T05.md",
            "once R0 lands:",
            "(waits: R0 lands)",
        )
    };
    assert_eq!(pushed(reworded), quiet);
    // a plan's roll-over: the finished section and its box to the archive, then both folded into parts
    let moved = |d: &Path| {
        edit(
            d,
            "plan.md",
            DONE,
            "<!-- plan-archive: T04 moved to plan-done.md, 2026-12-20 -->\n",
        );
        let head = "# 476-x - the plan's finished sections\n\n";
        std::fs::write(d.join("plan-done.md"), format!("{head}{DONE}")).unwrap();
        std::fs::remove_file(d.join("tasks/closed/F476.T04.md")).unwrap();
        std::fs::write(d.join("tasks-done.md"), "# done\n\n- [x] T04 the drain\n").unwrap();
    };
    assert_eq!(pushed(moved), quiet);
    let folded = |d: &Path| {
        moved(d);
        l7r_records::features::archive::fold(d, true).unwrap();
        assert!(!d.join("plan-done.md").exists());
    };
    assert_eq!(pushed(folded), quiet);
    // a task filed, its section the unfilled stub
    let filed = |d: &Path| {
        l7r_os::testkit::tasks::add(d, "- [ ] T06 the well\n");
        let plan = whole_plan(&d);
        plan_files(&d, format!("{plan}\n{}", stubs("T06")[0]));
    };
    assert_eq!(pushed(filed), quiet);
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.push_scope.
#[test]
fn a_tick_or_a_changed_section_of_an_unreviewed_feature_still_asks_its_review() {
    let asked = |change: &dyn Fn(&Path)| {
        let (owed, told) = pushed(change);
        assert_eq!(owed, MISSING);
        let why = told[0].1.clone().unwrap_or_default();
        assert!(
            told.len() == 1 && why.contains("no plan review recorded"),
            "{told:?}"
        );
    };
    asked(&|d| relist(d, "- [ ] T05", "- [x] T05"));
    asked(&|d| edit(d, "plan.md", "by the kitchen", "by the gate"));
    asked(&|d| edit(d, "plan.md", "The yard.", "Two yards."));
    // a section taken out and archived nowhere, and one changed as it moves
    asked(&|d| edit(d, "plan.md", DONE, ""));
    asked(&|d| {
        edit(d, "plan.md", DONE, "");
        let changed = DONE.replace("one drain", "two drains");
        std::fs::write(d.join("plan-done.md"), format!("# done\n\n{changed}")).unwrap();
    });
}

// Catches a checked-in `plan-review.json`, which a commit made before the records left git still carries, read as the feature's review.
// Asserts PLAN_REVIEWED_BEFORE_TICK.push_held.
// Asserts PLAN_REVIEWED_BEFORE_TICK.one_record_every_tree.
#[test]
fn a_checked_in_record_is_no_review_of_a_pushed_feature() {
    let ticked = |d: &Path| {
        let plan = whole_plan(&d);
        let review = current(&[], "CLEAR", &plan).to_string();
        std::fs::write(d.join("plan-review.json"), review).unwrap();
        relist(d, "- [ ] T05", "- [x] T05");
    };
    let (owed, told) = pushed(ticked);
    assert_eq!(owed, MISSING);
    assert_eq!(told.len(), 1);
    // the same words where the record stands are its review
    let (owed, told) = pushed(|d| {
        ticked(d);
        let text = std::fs::read_to_string(d.join("plan-review.json")).unwrap();
        l7r_records::features::testkit::review(d, text);
    });
    assert!(owed.is_empty() && told.is_empty(), "{owed:?} {told:?}");
}

// Catches a feature with no `tasks.md` pushed unasked, though it has a ticked task and no review: an open feature has no such list.
// Asserts PLAN_REVIEWED_BEFORE_TICK.push_held.
#[test]
fn a_feature_with_no_list_of_tasks_is_asked_its_review() {
    let (owed, told) = pushed(|d| {
        relist(d, "- [ ] T05", "- [x] T05");
        assert!(!d.join("tasks.md").exists());
    });
    assert_eq!(owed, MISSING);
    assert_eq!(told.len(), 1);
}

// Past review-tier `builder` the gate asks no builder's review, so the hand-in is told of none.
// Asserts PLAN_REVIEWED_BEFORE_TICK.builder_tier.
#[test]
fn past_the_builder_s_review_tier_no_feature_is_told_of() {
    let (root, dir) = world(repo_at("develop-to-main"));
    relist(&dir, "- [ ] T05", "- [x] T05");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "work"]);
    assert_eq!(unreviewed(&root, "HEAD^..HEAD", "HEAD"), []);
}

// A feature moved between the open and the closed ones, its text as it was, is asked nothing at the push and brings the filing no hold; a
// section changed as it moves still is and does.
// Asserts PLAN_REVIEWED_BEFORE_TICK.push_scope.
#[test]
fn a_feature_moved_to_another_folder_is_compared_with_itself() {
    let (root, dir) = world(repo());
    let to = |home: &str| {
        let home = root.join(home);
        std::fs::create_dir_all(home.parent().unwrap()).unwrap();
        home
    };
    let base = |subject: &str| {
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", subject]);
    };
    let (open, closed) = (dir, to("specs/closed/features/476-x"));
    std::fs::rename(&open, &closed).unwrap();
    base("closed");
    assert_eq!(push_owed(&root, "HEAD^..HEAD", "HEAD").len(), 0);
    assert_eq!(newly_held(&root, "HEAD^", "HEAD"), []);
    std::fs::rename(&closed, &open).unwrap();
    edit(&open, "plan.md", "by the kitchen", "by the gate");
    base("reopened, a section changed");
    assert_eq!(push_owed(&root, "HEAD^..HEAD", "HEAD").len(), 1);
    assert_eq!(newly_held(&root, "HEAD^", "HEAD").len(), 1);
}

const WITHDRAWN: &str = " Withdrawn 2026-12-21: measured elsewhere";

// A filed task withdrawn before its feature had a plan review, which held batch after batch. A withdrawal
// lands nothing, so it asks no review - of a feature new since the base, or of one whose other ticks landed before - while a section
// taken out beside it that somebody had written, or a built task's tick, still does.
// Asserts PLAN_REVIEWED_BEFORE_TICK.push_scope.
#[test]
fn a_task_withdrawn_from_an_unreviewed_feature_asks_no_plan_review() {
    let withdrawn = |d: &Path| {
        let line = "- [ ] T05 once R0 lands: the bath";
        let ticked = line.replace("[ ]", "[x]") + WITHDRAWN;
        relist(d, line, &ticked);
    };
    assert_eq!(
        pushed(withdrawn),
        (
            Vec::new(),
            vec![("specs/open/features/476-x".to_owned(), None)]
        )
    );
    let (owed, _) = pushed(|d| {
        withdrawn(d);
        edit(d, "plan.md", "## T05 the bath\n\n- by the kitchen\n", "");
    });
    assert_eq!(owed, MISSING);
    // the whole feature in the push: its one tick a withdrawal, then a built task's too
    let root = repo();
    git(&root, &["commit", "-q", "--allow-empty", "-m", "base"]);
    let dir = feature_at(&root, Some("# plan\n\nThe yard.\n"), None, "501-x");
    let tasks = format!("# Tasks\n\n- [x] T10 the sampler{WITHDRAWN}\n- [ ] T11 the well\n");
    task_files(&dir, tasks);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "501 filed"]);
    assert_eq!(push_owed(&root, "HEAD^..HEAD", "HEAD"), []);
    assert_eq!(unreviewed(&root, "HEAD^..HEAD", "HEAD"), []);
    relist(&dir, "- [ ] T11", "- [x] T11");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "T11 ticked"]);
    let owed = push_owed(&root, "HEAD^^..HEAD", "HEAD");
    let rules: Vec<&str> = owed.into_iter().map(|(_, rule, _)| rule).collect();
    assert_eq!(rules, MISSING);
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.push_held.
#[test]
fn a_move_is_held_for_what_it_brings_the_gate_to_refuse_and_not_for_what_stood() {
    let (root, dir) = world(repo());
    // with no main known, and with one: the tick of a feature with no review
    let ticks = |root: &Path| newly_held(root, "HEAD^", "HEAD");
    relist(&dir, "- [ ] T05", "- [x] T05");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "T05 ticked"]);
    let bare = ticks(&root);
    assert!(
        bare.len() == 1
            && bare[0].0 == "specs/open/features/476-x"
            && bare[0].1.contains("no plan review recorded"),
        "{bare:?}"
    );
    git(&root, &["update-ref", "refs/remotes/origin/main", "HEAD^"]);
    assert_eq!(ticks(&root), bare);
    // refused already where the move starts: the move brings nothing
    edit(&dir, "plan.md", "by the kitchen", "by the gate");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "a section changed"]);
    assert_eq!(ticks(&root), []);
    // past the builder's tier the gate asks no builder's review
    let record = serde_json::json!({"review-tier": {"state": "develop-to-main"}});
    std::fs::write(
        root.join(l7r_lane_facts::switches::FILE),
        record.to_string(),
    )
    .unwrap();
    assert_eq!(newly_held(&root, "HEAD~2", "HEAD~1"), []);
}

// A feature refused already where the move starts holds the move for a block of its own, or for another rule.
// Asserts PLAN_REVIEWED_BEFORE_TICK.push_held.
#[test]
fn a_new_finding_on_a_feature_refused_already_holds_the_move() {
    let (root, dir) = world(repo());
    let plan = whole_plan(&dir);
    let review = current(&[], "CLEAR", &plan).to_string();
    l7r_records::features::testkit::review(&dir, review);
    git(&root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let step = |why: &str| {
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", why]);
        newly_held(&root, "HEAD^", "HEAD")
    };
    edit(&dir, "plan.md", "one drain a tub", "two drains a tub");
    assert_eq!(step("T04's section changed").len(), 1);
    std::fs::write(dir.join("note.md"), "a note\n").unwrap();
    assert_eq!(step("a note"), []);
    // the same block, archived with its task
    let section = DONE.replace("one drain", "two drains");
    edit(&dir, "plan.md", &section, "");
    std::fs::remove_file(dir.join("tasks/closed/F476.T04.md")).unwrap();
    std::fs::write(dir.join("plan-done.md"), format!("# done\n\n{section}")).unwrap();
    std::fs::write(dir.join("tasks-done.md"), "# done\n\n- [x] T04 the drain\n").unwrap();
    assert_eq!(step("T04 archived"), []);
    edit(&dir, "plan.md", "by the kitchen", "by the gate");
    relist(&dir, "- [ ] T05", "- [x] T05");
    assert_eq!(step("T05's too").len(), 1);
    std::fs::remove_file(dir.join("plan.md")).unwrap();
    std::fs::remove_file(dir.join("plan-done.md")).unwrap();
    let gone = step("the plan taken away");
    assert!(
        gone.len() == 1 && gone[0].1.contains("no plan.md"),
        "{gone:?}"
    );
}

// Each standalone task a push ticks is held until its section is CLEAR, an open one never, and none past review-tier `builder`.
// Asserts PLAN_REVIEWED_BEFORE_TICK.push_held.
#[test]
fn the_standalone_tasks_a_push_ticks_are_held_on_their_sections_reviews() {
    let home = "specs/open/standalone-tasks";
    let file = |id: &str| {
        format!(
            "---\nid: {id}\ntitle: the {id} tub\ntype: Lane\n---\n\n## {id} the tub\n\n- by the door of {id}\n"
        )
    };
    let world = |tier: &str| {
        let root = repo_at(tier);
        std::fs::create_dir_all(root.join(home)).unwrap();
        for id in ["S1", "S2"] {
            std::fs::write(root.join(home).join(format!("{id}.md")), file(id)).unwrap();
        }
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", "filed"]);
        root
    };
    let tick = |root: &Path, id: &str, review: Option<serde_json::Value>| {
        let closed = root.join("specs/closed/standalone-tasks");
        std::fs::create_dir_all(&closed).unwrap();
        let name = format!("{id}.md");
        std::fs::rename(root.join(home).join(&name), closed.join(&name)).unwrap();
        if let Some(review) = review {
            l7r_records::features::testkit::review(&root.join(home), review.to_string());
        }
        git(root, &["add", "-A"]);
        git(root, &["commit", "-qm", id]);
        standalone_held(root, "HEAD^..HEAD", "HEAD")
    };
    let root = world("builder");
    assert_eq!(standalone_held(&root, "HEAD..HEAD", "HEAD"), None);
    let missing = tick(&root, "S1", None).unwrap();
    assert!(missing.contains("no plan review recorded"), "{missing}");
    let clear = |id: &str| {
        let body = format!("## {id} the tub\n\n- by the door of {id}\n");
        let sha = super::super::super::sections::block_digest(&body);
        serde_json::json!({"blocks": {format!("## {id} the tub"): {"sha256": sha, "verdict": "CLEAR"}}})
    };
    // reviewed, but for another task
    let root = world("builder");
    let stale = tick(&root, "S1", Some(clear("S2"))).unwrap();
    assert!(stale.contains("S1 the tub"), "{stale}");
    let root = world("builder");
    assert_eq!(tick(&root, "S1", Some(clear("S1"))), None);
    let root = world("develop-to-main");
    assert_eq!(tick(&root, "S1", None), None);
}

// Catches the record a feature's first filing opens read as a review: a tick is held as with no record, and the hand-in is told of it.
// Asserts PLAN_REVIEWED_BEFORE_TICK.push_held.
#[test]
fn a_record_only_opened_is_no_review() {
    let (owed, told) = pushed(|d| {
        relist(d, "- [ ] T05", "- [x] T05");
        l7r_records::features::testkit::review(d, "{\"feature\": \"476-x\"}\n");
    });
    assert_eq!(owed, MISSING);
    let why = told[0].1.clone().unwrap_or_default();
    assert!(
        why.contains("the plan review's record holds no review yet"),
        "{told:?}"
    );
}

// Catches the plan's history sought for a feature that only moved to the closed ones, in which there is nothing for the gate to refuse
// anew: that reading was most of what the plan gate cost a filing.
// Asserts PLAN_REVIEWED_BEFORE_TICK.push_held.
#[test]
fn a_feature_that_only_moved_is_not_judged() {
    let (root, dir) = world(repo());
    l7r_records::features::testkit::review(&dir, "{}");
    std::fs::create_dir_all(root.join("specs/closed/features")).unwrap();
    git(
        &root,
        &[
            "mv",
            "specs/open/features/476-x",
            "specs/closed/features/476-x",
        ],
    );
    git(&root, &["commit", "-qm", "closed"]);
    let walked = std::rc::Rc::new(std::cell::Cell::new(0));
    let seen = std::rc::Rc::clone(&walked);
    let count = move |cmd: &std::process::Command, _: &str| {
        let walks = cmd.get_args().any(|a| a == "log" || a == "merge-base");
        seen.set(seen.get() + usize::from(walks));
        None
    };
    let before = l7r_os::spawn::answering(Some(std::rc::Rc::new(count)));
    let held = newly_held(&root, "HEAD^", "HEAD");
    l7r_os::spawn::answering(before);
    assert_eq!((held, walked.get()), (Vec::new(), 0));
}
