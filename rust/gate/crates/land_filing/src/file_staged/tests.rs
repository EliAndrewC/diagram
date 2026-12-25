// The coordinator's filing onto `staging` on a scratch clone: refused where `hand-in-base` is not `staged` and on each other ground, a
// fast-forward, a replay onto a tip a hand-in moved, a conflict the carry's rules resolve and one they cannot, a lost swap done again and
// one lost past the bound.

use std::cell::Cell;
use std::path::{Path, PathBuf};

use l7r_base::tempdir::TempDir;
use l7r_gate_core::ci::fixtures::{git, put};

use super::super::branches::STAGING;
use super::super::take_main::TAKE_TRIES;
use super::{cli, file, file_from};
use crate::held::repo;
use l7r_gate_land_base::testkit::TASKS;
use l7r_gate_task_base::testkit::quiet_census;

pub(super) const TASKS_MD: &str = "specs/451-x/tasks.md";
// A spec the review gate passes: its Review history records FAITHFUL.
const FAITHFUL_SPEC: &str =
    "# Feature\n\n**Status**: Draft\n**Approved**: the GM, 2026-12-01, \"please build this one\"\n**Affects**: tooling\n\n## Review history\n\n- Round 1: spec-fidelity FAITHFUL.\n";
pub(super) const STAGED: &str = "{\"hand-in-base\": {\"state\": \"staged\"}}\n";

// A clone at `hand-in-base` `staged` (or `knob`), `staging` at its HEAD, a tool tree detached beside it for a hand-in's stand-in.
pub(super) struct World {
    dir: TempDir,
    pub(super) root: PathBuf,
    tool: PathBuf,
}

impl World {
    pub(super) fn new(tag: &str, knob: &str) -> Self {
        Self::of(repo(tag), knob)
    }

    // The same on the real git, for a test whose clone runs a hook.
    fn on_git(tag: &str, knob: &str) -> Self {
        Self::of(l7r_gate_land_base::testkit::repo(tag), knob)
    }

    // The clone in the repository `made`.
    fn of((dir, root): (TempDir, PathBuf), knob: &str) -> Self {
        // a filing runs the audit register's check in this process: its refusals of a fixture stay out of the live guard log
        quiet_census();
        put(&root, "docs/settings/switches.json", knob);
        // the fixture's feature reviewed, so a filing of its tasks.md is held back by nothing
        put(&root, "specs/451-x/spec.md", FAITHFUL_SPEC);
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", "the switch"]);
        git(&root, &["checkout", "-q", "--detach"]);
        git(&root, &["update-ref", STAGING, "HEAD"]);
        let tool = dir.join("tool");
        git(
            &root,
            &["worktree", "add", "-q", "--detach", &tool.to_string_lossy()],
        );
        // the develop branch layout: the clone is the coordinator's tree the registry names
        super::super::tests::layout::coordinator(&root);
        Self { dir, root, tool }
    }

    // A hand-in's stand-in: `files` committed on `staging`'s tip in the tool's tree, `staging` moved to it.
    fn hand_in(&self, files: &[(&str, &str)]) -> String {
        hand_in_at(&self.tool, files)
    }

    pub(super) fn rev(&self, name: &str) -> String {
        git(&self.root, &["rev-parse", name])
    }
}

fn hand_in_at(tool: &Path, files: &[(&str, &str)]) -> String {
    git(tool, &["checkout", "-q", "--detach", STAGING]);
    for (rel, text) in files {
        put(tool, rel, text);
    }
    git(tool, &["add", "-A"]);
    git(tool, &["commit", "-qm", "a hand-in"]);
    git(tool, &["update-ref", STAGING, "HEAD"]);
    git(tool, &["rev-parse", "HEAD"])
}

fn with_task(id: &str) -> String {
    TASKS.replace(
        "- [ ] T9 nine\n",
        &format!("- [ ] T9 nine\n- [ ] {id} filed\n"),
    )
}

#[test]
fn off_staged_on_each_ground_nothing_is_done() {
    let w = World::new(
        "file-staged-origin",
        "{\"hand-in-base\": {\"state\": \"origin\"}}\n",
    );
    put(&w.root, TASKS_MD, &with_task("T10"));
    let said = file(&w.root, "file it", &[], None);
    assert_eq!(said.code, 2, "{}", said.stderr);
    assert!(said.stderr.contains("hand-in-base is not staged, so a filing goes to main as before: scripts/sync-with-main.sh done"), "{}", said.stderr);
    // the command form reads MSG and FILES from the environment: the same refusal
    assert_eq!(cli("--file-staged", &w.root).code, 2);
    // a record that does not parse
    put(&w.root, "docs/settings/switches.json", "not json");
    let said = file(&w.root, "file it", &[], None);
    assert!(
        said.stderr.contains("the knob hand-in-base cannot be read"),
        "{}",
        said.stderr
    );
    // a linked tree, not the clone
    let w = World::new("file-staged-linked", STAGED);
    let said = file(&w.tool, "file it", &[], None);
    assert!(
        said.stderr.contains(
            "is a linked tree, not the clone - a builder's tree hands in by make builder-done"
        ),
        "{}",
        said.stderr
    );
    // a registry naming no coordinator (the clone's shape): no linked tree is the coordinator's, still refused
    l7r_base::builder_pool::write(&w.root.join(".git"), &[]).unwrap();
    let said = file(&w.tool, "file it", &[], None);
    assert!(
        said.stderr.contains(
            "is a linked tree, not the clone - a builder's tree hands in by make builder-done"
        ),
        "{}",
        said.stderr
    );
    // the registry's coordinator tree is a linked tree that files; every other linked tree is still refused
    let other = w.dir.join("other");
    git(
        &w.root,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &other.to_string_lossy(),
        ],
    );
    let coordinator = l7r_base::builder_pool::Tree {
        tree: w.tool.clone(),
        feature: String::new(),
        tasks: vec![l7r_base::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    l7r_base::builder_pool::write(&w.root.join(".git"), &[coordinator]).unwrap();
    let said = file(&w.tool, "file it", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let said = file(&other, "file it", &[], None);
    assert!(
        said.stderr.contains(
            "is a linked tree, not the clone - a builder's tree hands in by make builder-done"
        ),
        "{}",
        said.stderr
    );
    let w = World::new("file-staged-linked-unfinished", STAGED);
    // unfinished work: a staged change
    put(&w.root, TASKS_MD, &with_task("T10"));
    git(&w.root, &["add", TASKS_MD]);
    let said = file(&w.root, "file it", &[], None);
    assert!(
        said.stderr.contains("unfinished work in the clone"),
        "{}",
        said.stderr
    );
    git(&w.root, &["reset", "-q"]);
    // no MSG for the changes
    let said = file(&w.root, " ", &[], None);
    assert!(
        said.stderr.contains("no MSG= names the commit"),
        "{}",
        said.stderr
    );
    // no staging
    git(&w.root, &["update-ref", "-d", STAGING]);
    let said = file(&w.root, "file it", &[], None);
    assert!(
        said.stderr
            .contains("refs/heads/staging does not exist - make tiers-init makes it"),
        "{}",
        said.stderr
    );
    // outside a repository
    let said = file(&w.root.join("nowhere"), "file it", &[], None);
    assert_eq!(said.code, 1, "{}", said.stderr);
}

// Asserts FILING_REPLAYED_NEVER_MERGED.own_commits_replayed.
#[test]
fn a_filing_on_staging_s_own_tip_is_a_fast_forward_and_nothing_left_is_nothing_to_file() {
    let w = World::new("file-staged-ff", STAGED);
    let said = file(&w.root, "", &[], None);
    assert_eq!(said.code, 0);
    assert!(said.stdout.contains("nothing to file"), "{}", said.stdout);
    put(&w.root, TASKS_MD, &with_task("T10"));
    put(&w.root, "specs/451-x/new.md", "new\n");
    let said = file(
        &w.root,
        "451: T10 filed",
        &["specs/451-x/new.md".to_owned()],
        None,
    );
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains(
            "1 commit(s) of the clone, one just committed, filed onto refs/heads/staging"
        ),
        "{}",
        said.stdout
    );
    assert!(said.stdout.contains("(a fast-forward)"), "{}", said.stdout);
    assert_eq!(w.rev(STAGING), w.rev("HEAD"));
    assert_eq!(
        git(&w.root, &["log", "-1", "--format=%s"]),
        "451: T10 filed"
    );
    assert_eq!(
        git(&w.root, &["show", "--format=", "--name-only", "HEAD"]),
        "specs/451-x/new.md\nspecs/451-x/tasks.md"
    );
    // a commit already made in the clone files the same way
    put(&w.root, "rust/other.rs", "fn o() {}\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "made by hand"]);
    let said = file(&w.root, "", &[], None);
    assert!(
        said.stdout.contains("1 commit(s) of the clone filed onto"),
        "{}",
        said.stdout
    );
    assert_eq!(w.rev(STAGING), w.rev("HEAD"));
}

// A file's text at `staging`'s tip, trimmed: what a filing put there, whatever the clone's own checkout holds.
fn at_tip(w: &World, rel: &str) -> String {
    git(&w.root, &["show", &format!("{STAGING}:{rel}")])
}

// Whether the clone's HEAD is under `staging`'s tip: filed, the clone moved onto it.
fn filed_under(w: &World) -> bool {
    let asked = crate::held::asked(&w.root, &["merge-base", "--is-ancestor", "HEAD", STAGING]);
    asked.status.success()
}

// Asserts FILING_REPLAYED_NEVER_MERGED.own_commits_replayed.
#[test]
fn a_conflict_the_carry_s_rules_resolve_is_resolved_and_one_they_cannot_stops_with_staging_unmoved()
{
    let w = World::new("file-staged-rules", STAGED);
    w.hand_in(&[(TASKS_MD, &with_task("T11"))]);
    put(&w.root, TASKS_MD, &with_task("T10"));
    let said = file(&w.root, "451: T10 filed", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout
            .contains("replayed, 1 commit(s), resolved: specs/451-x/tasks.md"),
        "{}",
        said.stdout
    );
    let both = at_tip(&w, TASKS_MD);
    assert!(both.contains("T10 filed") && both.contains("T11 filed"));
    // code both sides changed: no rule resolves it
    let held = w.hand_in(&[("rust/lib.rs", "fn b() {}\n")]);
    put(&w.root, "rust/lib.rs", "fn c() {}\n");
    // not the coordinator's file, so named
    let said = file(
        &w.root,
        "the clone's code",
        &["rust/lib.rs".to_owned()],
        None,
    );
    assert_eq!(said.code, 1, "{}", said.stdout);
    assert!(
        said.stderr.contains(
            "file-staged: STOPPED - refs/heads/staging unmoved, the clone untouched at its commit"
        ),
        "{}",
        said.stderr
    );
    assert!(said.stderr.contains("rust/lib.rs"), "{}", said.stderr);
    assert!(
        said.stderr.contains("merge --no-edit refs/heads/staging"),
        "{}",
        said.stderr
    );
    assert_eq!(w.rev(STAGING), held);
    assert_eq!(
        git(&w.root, &["log", "-1", "--format=%s"]),
        "the clone's code"
    );
    assert!(git(&w.root, &["status", "--porcelain", "--untracked-files=no"]).is_empty());
}

// The clone's tick removed an open task's line where a hand-in on `staging` had edited it: the tick's side is taken. What still stops is in
// `rust/gate/crates/land_carry/src/carry/settled/tests.rs`.
#[test]
fn a_tick_meeting_an_edit_of_its_open_line_is_settled_by_the_tick_s_rule() {
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
    let w = World::new("file-staged-tick", STAGED);
    w.hand_in(&[(TASKS_MD, &TASKS.replace("T9 nine", "T9 [blocking] nine"))]);
    put(&w.root, TASKS_MD, &TASKS.replace("- [ ] T9 nine\n", ""));
    let said = file(&w.root, "451: T9 ticked", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout
            .contains("replayed, 1 commit(s), resolved: specs/451-x/tasks.md"),
        "{}",
        said.stdout
    );
    let text = at_tip(&w, TASKS_MD);
    assert!(!text.contains("T9"), "{text}");
    assert!(filed_under(&w));
}

#[test]
fn a_lost_swap_is_done_again_on_the_tip_that_stands_and_one_lost_past_the_bound_stops() {
    let w = World::new("file-staged-lost", STAGED);
    put(&w.root, TASKS_MD, &with_task("T10"));
    let n = Cell::new(0);
    let tool = w.tool.clone();
    let once = || {
        if n.get() == 0 {
            hand_in_at(&tool, &[("rust/first.rs", "fn f() {}\n")]);
        }
        n.set(n.get() + 1);
    };
    let said = file(&w.root, "451: T10 filed", &[], Some(&once));
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(n.get(), 2);
    assert!(filed_under(&w));
    assert_eq!(at_tip(&w, "rust/first.rs"), "fn f() {}");
    // every swap lost: the clone's commit left at its HEAD, unfiled
    put(&w.root, TASKS_MD, &with_task("T12"));
    let k = Cell::new(0);
    let always = || {
        k.set(k.get() + 1);
        hand_in_at(&tool, &[(&format!("rust/n{}.rs", k.get()), "fn n() {}\n")]);
    };
    let said = file(&w.root, "451: T12 filed", &[], Some(&always));
    assert_eq!(said.code, 1, "{}", said.stdout);
    assert!(
        said.stderr.contains(&format!(
            "the swap of refs/heads/staging was lost {} times running",
            TAKE_TRIES + 1
        )),
        "{}",
        said.stderr
    );
    assert_eq!(
        git(&w.root, &["log", "-1", "--format=%s"]),
        "451: T12 filed"
    );
}

#[test]
fn the_land_command_line_files_and_a_git_step_that_fails_is_said() {
    let w = World::new("file-staged-cli", STAGED);
    // the binary's arm: MSG unset in a test's environment, so nothing to commit, and nothing to file
    let said = super::cli("--file-staged", &w.root);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stdout.contains("nothing to file"));
    // a commit git refuses (another git holds HEAD's lock): said with git's words, nothing filed
    put(&w.root, ".git/HEAD.lock", "");
    put(&w.root, TASKS_MD, &with_task("T10"));
    let said = file(&w.root, "451: T10 filed", &[], None);
    assert_eq!(said.code, 1);
    assert!(
        said.stderr
            .starts_with("file-staged: git commit -q -m 451: T10 filed failed"),
        "{}",
        said.stderr
    );
}

// Asserts COORDINATOR_ONLY_ORCHESTRATES.filings_own_files.
#[test]
fn the_tick_s_staged_archive_writes_are_committed_with_msg_and_any_other_staged_path_still_refuses()
{
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.filing_spares_tick.
    // a tick stages its archive writes; a filing takes them as it takes tracked changes
    let w = World::new("file-staged-tick", STAGED);
    put(&w.root, TASKS_MD, &with_task("T10"));
    put(&w.root, "specs/451-x/tasks-done.md", "- [x] T1 one\n");
    put(&w.root, "specs/451-x/plan-done.md", "## T1\n");
    put(&w.root, "specs/451-x/archive/index.json", "{}\n");
    put(&w.root, "specs/451-x/archive/plan-done-001.md", "## T0\n");
    git(
        &w.root,
        &[
            "add",
            "--",
            "specs/451-x/tasks-done.md",
            "specs/451-x/plan-done.md",
            "specs/451-x/archive",
        ],
    );
    let said = file(&w.root, "451: T1 ticked", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains("one just committed"),
        "{}",
        said.stdout
    );
    // the archive's fold of the flat records into the split archive is the one writer's, on the commit staging takes; the clone moved onto
    // staging's tip, its tick commit below it
    assert_eq!(w.rev(STAGING), w.rev("HEAD"), "{}", said.stdout);
    assert!(
        said.stdout
            .contains("after its merge (477 T588): folded the archive"),
        "{}",
        said.stdout
    );
    assert_eq!(
        git(&w.root, &["log", "-1", "--format=%s", "HEAD^"]),
        "451: T1 ticked"
    );
    assert_eq!(
        git(&w.root, &["show", "--format=", "--name-only", "HEAD^"]),
        "specs/451-x/archive/index.json\nspecs/451-x/archive/plan-done-001.md\nspecs/451-x/plan-done.md\nspecs/451-x/tasks-done.md\nspecs/451-x/tasks.md"
    );
    // a staged path that is not the tick's - beside one that is - refuses, naming it alone
    put(&w.root, "specs/451-x/archive/index.json", "{\"a\": 1}\n");
    put(&w.root, "rust/lib.rs", "fn s() {}\n");
    put(&w.root, "specs/451-x/archive-notes.md", "not the archive\n");
    git(
        &w.root,
        &[
            "add",
            "--",
            "specs/451-x/archive/index.json",
            "rust/lib.rs",
            "specs/451-x/archive-notes.md",
        ],
    );
    let before = w.rev(STAGING);
    let said = file(&w.root, "file it", &[], None);
    assert_eq!(said.code, 2, "{}", said.stdout);
    assert!(
        said.stderr
            .contains("unfinished work in the clone: 2 staged path(s) stand uncommitted"),
        "{}",
        said.stderr
    );
    assert!(
        said.stderr.contains("rust/lib.rs") && said.stderr.contains("archive-notes.md"),
        "{}",
        said.stderr
    );
    assert!(!said.stderr.contains("index.json"), "{}", said.stderr);
    assert_eq!(w.rev(STAGING), before);
    // a tick-shaped path outside a feature directory is not the tick's
    git(&w.root, &["reset", "-q"]);
    put(&w.root, "plan-done.md", "x\n");
    git(&w.root, &["add", "--", "plan-done.md"]);
    let said = file(&w.root, "file it", &[], None);
    assert!(
        said.stderr.contains("1 staged path(s) stand uncommitted"),
        "{}",
        said.stderr
    );
}

// Asserts COORDINATOR_ONLY_ORCHESTRATES.filings_own_files.
#[test]
fn the_tick_s_own_paths_are_a_feature_directory_s_archive_and_done_records_alone() {
    use super::the_tick_s;
    for yes in [
        "specs/464-x/plan-done.md",
        "specs/464-x/tasks-done.md",
        "specs/464-x/archive/index.json",
        "specs/464-x/archive/plan-review/T1.json",
    ] {
        assert!(the_tick_s(yes), "{yes}");
    }
    for no in [
        "specs/464-x/tasks.md",
        "specs/464-x/archive",
        "specs/464-x/archived/a.md",
        "specs//plan-done.md",
        "specs/plan-done.md",
        "plan-done.md",
        "docs/464-x/plan-done.md",
        "specs/464-x/sub/plan-done.md",
    ] {
        assert!(!the_tick_s(no), "{no}");
    }
}

// The session's own commit, made on the sync's merge of `origin/main`, filed onto `staging` from a held tool tree, the clone's HEAD and its
// uncommitted work untouched; the merge and main's commits are left to the taking of main. Refused in a tree not clean, on a sha naming
// nothing and where `hand-in-base` is not `staged`; once filed, nothing to file.
// Asserts FILING_REPLAYED_NEVER_MERGED.own_commits_replayed.
// Asserts FILING_REPLAYED_NEVER_MERGED.moved_by_one_checkout.
#[test]
fn the_sync_s_merge_is_filed_from_a_held_tree_and_the_clone_is_untouched() {
    let w = World::new("file-staged-from", STAGED);
    // main gains a commit staging lacks (the lane's tick), then a hand-in moves staging, then the sync merges main into the clone
    let ticked = hand_in_at(&w.tool, &[("rust/ticked.rs", "fn t() {}\n")]);
    git(
        &w.tool,
        &["update-ref", "refs/remotes/origin/main", &ticked],
    );
    git(&w.tool, &["update-ref", STAGING, "HEAD~1"]);
    let handed = w.hand_in(&[("rust/handed.rs", "fn h() {}\n")]);
    git(
        &w.root,
        &["merge", "-q", "--no-edit", "refs/remotes/origin/main"],
    );
    // and the session's own commit on the sync's merge (the merge's main commits are left to the taking of main)
    put(&w.root, "docs/own.md", "own\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the session's own"]);
    let synced = w.rev("HEAD");
    put(&w.root, TASKS_MD, &with_task("T10"));
    // a held tree not clean, and a sha naming nothing: refused, nothing done
    put(&w.tool, "rust/lib.rs", "fn dirty() {}\n");
    let said = file_from(&w.tool, &synced);
    assert_eq!(said.code, 2, "{}", said.stderr);
    assert!(said.stderr.contains("is not clean"), "{}", said.stderr);
    git(&w.tool, &["checkout", "-q", "--", "rust/lib.rs"]);
    let said = file_from(&w.tool, "no-such-commit");
    assert!(said.stderr.contains("names no commit"), "{}", said.stderr);
    assert_eq!(w.rev(STAGING), handed);
    // filed: the session's own commit replayed onto the tip the hand-in moved, from the held tree; main's commit is not the clone's
    let said = file_from(&w.tool, &synced);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains("(replayed, 1 commit(s))"),
        "{}",
        said.stdout
    );
    assert_eq!(w.rev(&format!("{STAGING}^")), handed);
    assert_eq!(at_tip(&w, "docs/own.md"), "own");
    let files = git(&w.root, &["ls-tree", "-r", "--name-only", STAGING]);
    assert!(!files.contains("rust/ticked.rs"), "{files}");
    // the clone untouched: its HEAD, and its uncommitted filing
    assert_eq!(w.rev("HEAD"), synced);
    assert!(std::fs::read_to_string(w.root.join(TASKS_MD))
        .unwrap()
        .contains("T10 filed"));
    // once filed, nothing to file
    let said = file_from(&w.tool, &synced);
    assert!(said.stdout.contains("nothing to file"), "{}", said.stdout);
    // off staged
    put(
        &w.root,
        "docs/settings/switches.json",
        "{\"hand-in-base\": {\"state\": \"origin\"}}\n",
    );
    let said = file_from(&w.tool, &synced);
    assert_eq!(said.code, 2, "{}", said.stderr);
    assert!(
        said.stderr.contains("hand-in-base is not staged"),
        "{}",
        said.stderr
    );
}

// A filing that puts a task id on a second task line - here beside a hand-in that filed another task under the same id - stops with
// `staging` unmoved, naming the id; a fix filed after it files. The hand-in's box has other words, since one the tip holds with the same
// words is that filing again, and is skipped.
// Asserts FILING_REPLAYED_NEVER_MERGED.held_commit_skipped.
#[test]
fn a_filing_that_puts_a_task_id_on_a_second_line_stops_with_staging_unmoved() {
    let w = World::new("file-staged-taken", STAGED);
    let early = TASKS.replace("# Tasks\n\n", "# Tasks\n\n- [ ] T10 another task\n\n");
    let held = w.hand_in(&[(TASKS_MD, &early)]);
    put(&w.root, TASKS_MD, &with_task("T10"));
    let said = file(&w.root, "451: T10 filed", &[], None);
    assert_eq!(said.code, 1, "{}", said.stdout);
    let err = said.stderr;
    let stopped = err.contains("file-staged: STOPPED - refs/heads/staging unmoved");
    let named = err.contains("feature 451: task id T10 is on two task lines");
    assert!(stopped && named, "{err}");
    assert_eq!(w.rev(STAGING), held);
    // the clone's own commit made it alone (a fast-forward): stopped the same way
    let w = World::new("file-staged-taken-ff", STAGED);
    put(&w.root, TASKS_MD, &format!("{TASKS}- [ ] T9 again\n"));
    let tip = w.rev(STAGING);
    let said = file(&w.root, "451: T9 again", &[], None);
    assert_eq!(said.code, 1, "{}", said.stdout);
    let err = said.stderr;
    assert!(err.contains("task id T9 is on two task lines"), "{err}");
    assert_eq!(w.rev(STAGING), tip);
    // the duplicate removed and filed: a fast-forward
    put(&w.root, TASKS_MD, TASKS);
    let said = file(&w.root, "451: T9's second line removed", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(w.rev(STAGING), w.rev("HEAD"));
}

// The filing from a held tree where the clone's commit and a hand-in both changed one code file: stopped, `staging` unmoved, the file
// named; a staged change in the held tree refused; with no `staging`, refused; outside a repository, not filed.
// Asserts FILING_REPLAYED_NEVER_MERGED.own_commits_replayed.
#[test]
fn a_filing_from_a_held_tree_that_no_rule_finishes_stops_with_staging_unmoved() {
    let w = World::new("file-staged-from-stop", STAGED);
    let handed = w.hand_in(&[("rust/lib.rs", "fn b() {}\n")]);
    put(&w.root, "rust/lib.rs", "fn c() {}\n");
    git(&w.root, &["commit", "-qam", "the clone's code"]);
    let head = w.rev("HEAD");
    let said = super::file_from(&w.tool, &head);
    assert_eq!(said.code, 1);
    let err = said.stderr;
    assert!(
        err.contains("file-staged: STOPPED - refs/heads/staging unmoved: the clone's")
            && err.contains("rust/lib.rs")
    );
    assert_eq!(w.rev(STAGING), handed);
    // a staged change in the held tree: not clean
    put(&w.tool, "rust/staged.rs", "fn s() {}\n");
    git(&w.tool, &["add", "rust/staged.rs"]);
    let said = file_from(&w.tool, &head);
    assert_eq!(said.code, 2);
    assert!(said.stderr.contains("is not clean"));
    git(&w.tool, &["rm", "-qf", "--cached", "rust/staged.rs"]);
    git(&w.root, &["update-ref", "-d", STAGING]);
    let said = file_from(&w.tool, &head);
    assert!(said
        .stderr
        .contains("refs/heads/staging does not exist - make tiers-init makes it"));
    let said = file_from(&w.root.join("nowhere"), &head);
    assert_eq!(said.code, 1);
}

pub(super) const SPEC_MD: &str = "specs/451-x/spec.md";
const DRAFT: &str = "# a spec-amend's half-written draft\n";

// A clone whose `staging` and HEAD hold a feature's spec.md, which a dispatched agent has begun to rewrite in the clone.
fn with_a_foreign_draft(tag: &str) -> World {
    let w = World::new(tag, STAGED);
    put(&w.root, SPEC_MD, &format!("{FAITHFUL_SPEC}- the spec\n"));
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the spec"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    put(&w.root, SPEC_MD, DRAFT);
    w
}

fn the_draft_stands(w: &World) {
    assert_eq!(
        std::fs::read_to_string(w.root.join(SPEC_MD)).unwrap(),
        DRAFT
    );
    assert_eq!(
        git(&w.root, &["status", "--porcelain", "--untracked-files=no"]),
        format!("M {SPEC_MD}")
    );
}

// A filing commits only the coordinator's own paths (a feature's tasks.md and request.md, the reviewer notes, the review ledger) and those
// FILES names; any other uncommitted path is left as it stands, named in one notice - through a fast-forward, a replay and a replay that
// stops. A filing that took every tracked change would sweep up a half-written file of another agent at work in the same clone.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.filings_own_files.
#[test]
fn a_filing_commits_the_coordinator_s_own_paths_and_leaves_another_agent_s_draft_alone() {
    let w = with_a_foreign_draft("file-staged-foreign");
    put(&w.root, TASKS_MD, &with_task("T10"));
    let said = file(&w.root, "451: T10 filed", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(
        git(&w.root, &["show", "--format=", "--name-only", "HEAD"]),
        TASKS_MD
    );
    assert!(
        said.stdout.contains(&format!(
            "file-staged: left uncommitted, not the coordinator's (name it in FILES= to file it): {SPEC_MD}"
        )),
        "{}",
        said.stdout
    );
    assert_eq!(w.rev(STAGING), w.rev("HEAD"));
    the_draft_stands(&w);
    // the draft alone: no MSG owed, nothing to file, the notice still said
    let said = file(&w.root, "", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stdout.contains("nothing to file"), "{}", said.stdout);
    assert!(said.stdout.contains(SPEC_MD), "{}", said.stdout);
    the_draft_stands(&w);
    // a tip a hand-in moved: replayed, the clone moved onto it by a checkout that carries the draft untouched
    let handed = w.hand_in(&[("rust/handed.rs", "fn h() {}\n")]);
    put(&w.root, TASKS_MD, &with_task("T11"));
    let said = file(&w.root, "451: T11 filed", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains("(replayed, 1 commit(s))"),
        "{}",
        said.stdout
    );
    assert_eq!(w.rev(STAGING), w.rev("HEAD"));
    assert_eq!(w.rev("staging^"), handed);
    assert!(w.root.join("rust/handed.rs").exists());
    the_draft_stands(&w);
    // a replay no rule finishes stops: staging unmoved, the draft untouched (the replay's reset is the scratch tree's)
    let held = w.hand_in(&[("rust/lib.rs", "fn b() {}\n")]);
    put(&w.root, "rust/lib.rs", "fn c() {}\n");
    let said = file(
        &w.root,
        "the clone's code",
        &["rust/lib.rs".to_owned()],
        None,
    );
    assert_eq!(said.code, 1, "{}", said.stdout);
    assert!(said.stderr.contains("rust/lib.rs"), "{}", said.stderr);
    assert_eq!(w.rev(STAGING), held);
    assert_eq!(
        git(&w.root, &["log", "-1", "--format=%s"]),
        "the clone's code"
    );
    the_draft_stands(&w);
    // named in FILES, the draft is filed
    git(
        &w.root,
        &["merge", "-q", "--no-edit", "-X", "theirs", STAGING],
    );
    let said = file(&w.root, "346: the spec", &[SPEC_MD.to_owned()], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!said.stdout.contains("left uncommitted"), "{}", said.stdout);
    assert_eq!(
        git(&w.root, &["show", "--format=", "--name-only", "HEAD"]),
        SPEC_MD
    );
    assert!(git(&w.root, &["status", "--porcelain", "--untracked-files=no"]).is_empty());
}

// A hand-in on `staging` changed the very file an agent is drafting in the clone: the filing is replayed aside and `staging` moved, but the
// clone's checkout of the tip would overwrite the draft. So the clone stays at its commit (whose replay `staging` holds), the draft
// untouched, and the reply says how to move it once the draft is committed.
// Asserts FILING_REPLAYED_NEVER_MERGED.moved_by_one_checkout.
#[test]
fn a_tip_that_changed_the_drafted_file_leaves_the_clone_at_its_commit_and_the_draft_alone() {
    let w = with_a_foreign_draft("file-staged-foreign-tip");
    let as_left = format!("{FAITHFUL_SPEC}- as a hand-in left it\n");
    w.hand_in(&[(SPEC_MD, &as_left)]);
    put(&w.root, TASKS_MD, &with_task("T10"));
    let said = file(&w.root, "451: T10 filed", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains("(replayed, 1 commit(s))"),
        "{}",
        said.stdout
    );
    // the clone's checkout of the tip would overwrite the draft: left at its own commit, the checkout to run named
    assert!(
        said.stdout
            .contains("the clone not moved onto it, said below")
            && said
                .stdout
                .contains("file-staged: the clone left at its commit")
            && said.stdout.contains("checkout --detach refs/heads/staging"),
        "{}",
        said.stdout
    );
    // the file that holds it named, with the filing that takes it
    let filing = format!("the files that hold it: {SPEC_MD}; the session's own records, file them now, which moves it: make file-staged MSG=\"<subject>\" FILES=\"{SPEC_MD}\";");
    assert!(said.stdout.contains(&filing), "{}", said.stdout);
    assert_eq!(
        git(&w.root, &["log", "-1", "--format=%s"]),
        "451: T10 filed"
    );
    assert_eq!(
        git(&w.root, &["log", "-1", "--format=%s", STAGING]),
        "451: T10 filed"
    );
    assert_ne!(w.rev(STAGING), w.rev("HEAD"));
    the_draft_stands(&w);
    // the filing leaves its standing scratch tree alone beside the world's own two
    let trees = git(&w.root, &["worktree", "list"]);
    let (standing, own): (Vec<_>, Vec<_>) = trees.lines().partition(|l| l.contains("l7r-filing-"));
    assert_eq!((standing.len(), own.len()), (1, 2), "{trees}");
}

// A path FILES names is named itself or by a directory above it, written with `./` or a trailing `/`; a sibling is not.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.filings_own_files.
#[test]
fn a_named_path_is_the_path_or_under_a_named_directory() {
    let files = ["./specs/451-x/".to_owned(), "rust/lib.rs".to_owned()];
    assert!(super::named("specs/451-x/spec.md", &files));
    assert!(super::named("rust/lib.rs", &files));
    assert!(!super::named("specs/451-xy/spec.md", &files));
    assert!(!super::named("rust/lib.rs.bak", &files));
}

const PLAN_MD: &str = "specs/451-x/plan.md";
const PLAN: &str = "# Plan\n\n### T9 (nine)\n\nthe nine\n\n## T20 - the close\n\nclosing\n";

// `PLAN` with `section` put where `make task-add` puts it: before the feature's close heading.
fn with_section(plan: &str, section: &str) -> String {
    plan.replacen(
        "## T20 - the close",
        &format!("{}\n\n## T20 - the close", section.trim_end_matches('\n')),
        1,
    )
}

// A plan.md whose only change is the sections headed by the ids the clone's tasks.md adds - the template's or a `SECTION=` file's, with its
// subheadings - is filed with them, so that a filing of a task needs no second one for the section `make task-add` wrote; a plan.md with
// any other change is left, named.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.filings_own_files.
#[test]
fn a_filing_takes_the_plan_sections_task_add_wrote_and_leaves_any_other_plan_change() {
    let w = with_a_foreign_draft("file-staged-task-add-section");
    put(&w.root, PLAN_MD, PLAN);
    git(&w.root, &["add", PLAN_MD]);
    git(&w.root, &["commit", "-qm", "the plan"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    let both = format!("{PLAN_MD}\n{TASKS_MD}");
    // the template's section, as task-add writes it: filed with the box
    let stub = l7r_gate_plan::plan::template::stubs("T10")[1].clone();
    put(&w.root, TASKS_MD, &with_task("T10"));
    put(&w.root, PLAN_MD, &with_section(PLAN, &stub));
    let said = file(&w.root, "451: T10 filed", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(
        git(&w.root, &["show", "--format=", "--name-only", "HEAD"]),
        both
    );
    assert!(!said.stdout.contains(PLAN_MD), "{}", said.stdout);
    the_draft_stands(&w);
    // a SECTION= file's own form, a subheading in it, filed too
    let tasks = std::fs::read_to_string(w.root.join(TASKS_MD)).unwrap();
    let plan = std::fs::read_to_string(w.root.join(PLAN_MD)).unwrap();
    put(
        &w.root,
        TASKS_MD,
        &tasks.replace("- [ ] T10 filed\n", "- [ ] T10 filed\n- [ ] T11 filed\n"),
    );
    put(
        &w.root,
        PLAN_MD,
        &with_section(
            &plan,
            "### T11 (a section file)\n\nbody\n\n#### its table\n\nrows\n",
        ),
    );
    let said = file(&w.root, "451: T11 filed", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(
        git(&w.root, &["show", "--format=", "--name-only", "HEAD"]),
        both
    );
    the_draft_stands(&w);
    // a section and another change of plan.md: the box filed, the plan left and named
    let tasks = std::fs::read_to_string(w.root.join(TASKS_MD)).unwrap();
    let plan = std::fs::read_to_string(w.root.join(PLAN_MD)).unwrap();
    put(
        &w.root,
        TASKS_MD,
        &tasks.replace("- [ ] T11 filed\n", "- [ ] T11 filed\n- [ ] T12 filed\n"),
    );
    let edited = with_section(&plan, "### T12 (x)\n\ny\n").replace("the nine", "the nine, edited");
    put(&w.root, PLAN_MD, &edited);
    let said = file(&w.root, "451: T12 filed", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(
        git(&w.root, &["show", "--format=", "--name-only", "HEAD"]),
        TASKS_MD
    );
    let left = said
        .stdout
        .lines()
        .find(|l| l.starts_with("file-staged: left uncommitted"))
        .unwrap_or_default();
    assert!(
        left.contains(PLAN_MD) && left.contains(SPEC_MD),
        "{}",
        said.stdout
    );
    // a section under an id the clone's tasks.md does not add (T9's, already filed) is no task-add's: left, named
    put(
        &w.root,
        PLAN_MD,
        &with_section(&plan, "### T9 Approach (more)\n\nz\n"),
    );
    let said = file(&w.root, "", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stdout.contains(PLAN_MD), "{}", said.stdout);
    assert_eq!(
        git(&w.root, &["status", "--porcelain", "--untracked-files=no"]),
        format!("M {PLAN_MD}\n M {SPEC_MD}")
    );
}

const REPORT_MD: &str = "specs/451-x/report.md";

// A feature's report.md and every file under its report/ - new, changed or removed - are the session's own; a sibling (`report.md.bak`,
// `reports/`) and another agent's draft are not. `make feature-report F= WRITE=1` writes the parts as new files, which a list of tracked
// changes never names, so a filing without them would leave report.md's links broken.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.filings_own_files.
#[test]
fn a_filing_takes_a_feature_s_report_and_its_parts_new_changed_or_removed() {
    let w = with_a_foreign_draft("file-staged-report-parts");
    put(&w.root, TASKS_MD, &with_task("T10"));
    put(&w.root, REPORT_MD, "# report\n[a](report/a-1.md)\n");
    put(&w.root, "specs/451-x/report/a-1.md", "# a, part 1\n");
    put(&w.root, "specs/451-x/report/a-2.md", "# a, part 2\n");
    put(&w.root, "specs/451-x/reports/stray.md", "a stray\n");
    put(&w.root, "specs/451-x/report.md.bak", "a stray\n");
    let said = file(&w.root, "451: T10 filed, its report", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(
        git(&w.root, &["show", "--format=", "--name-only", "HEAD"]),
        format!("{REPORT_MD}\nspecs/451-x/report/a-1.md\nspecs/451-x/report/a-2.md\n{TASKS_MD}")
    );
    assert_eq!(w.rev(STAGING), w.rev("HEAD"));
    the_draft_stands(&w);
    assert!(w.root.join("specs/451-x/reports/stray.md").is_file());
    // a rewrite: report.md changed, a part changed, one removed - all filed, nothing else owed a MSG
    put(&w.root, REPORT_MD, "# report, again\n");
    put(&w.root, "specs/451-x/report/a-1.md", "# a, part 1 again\n");
    std::fs::remove_file(w.root.join("specs/451-x/report/a-2.md")).unwrap();
    let said = file(&w.root, "451: the report again", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(
        git(&w.root, &["show", "--format=", "--name-only", "HEAD"]),
        format!("{REPORT_MD}\nspecs/451-x/report/a-1.md\nspecs/451-x/report/a-2.md")
    );
    the_draft_stands(&w);
}

// A report path is a feature's report.md or a file under its report/; nothing beside them.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.filings_own_files.
#[test]
fn a_report_path_is_a_feature_s_report_or_under_its_report_directory() {
    for rel in ["specs/451-x/report.md", "specs/451-x/report/a-1.md"] {
        assert!(super::report_path(rel), "{rel}");
    }
    for rel in [
        "specs/451-x/report.md.bak",
        "specs/451-x/reports/a.md",
        "specs/451-x/report",
        "report.md",
        "dev/451-x/report.md",
        "specs/451-x/archive/report.md",
    ] {
        assert!(!super::report_path(rel), "{rel}");
    }
}

mod archive_stop;
mod by_ref;
mod committed;
mod coverage;
mod develop;
mod guides;
mod held;
mod kept_commits;
mod ledger;
mod locked;
mod new_kept;
mod one_writer;
mod own_merge;
mod pages;
mod paperwork;
mod plan;
mod refs;
mod register;
mod replay;
mod request;
mod settled_alone;
mod shelf;
mod tick;
mod uncommitted;
mod verified;

// The commits an agent made alone on the clone's HEAD, as the tier-cycle's carried task lines and its ledger row are, filed by
// `COMMITTED=1` with nothing committed: the session's own uncommitted tasks.md edit stays in the tree, named; refused beside a MSG or
// FILES; nothing new is nothing to file.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.filings_own_files.
#[test]
fn committed_files_the_clone_s_head_alone_and_leaves_every_uncommitted_edit() {
    let w = World::new("file-staged-committed", STAGED);
    let tool_s =
        "the tier review of lane-125: the fix-up's carried findings filed as 451 T10 (468 T117)";
    put(&w.root, TASKS_MD, &with_task("T10"));
    git(&w.root, &["commit", "-qam", tool_s]);
    let made = w.rev("HEAD");
    put(
        &w.root,
        TASKS_MD,
        &with_task("T10").replace("T1 ", "T1 edited "),
    );
    let said = super::chosen(&w.root, "", "", &[], "1");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(w.rev(STAGING), made);
    assert_eq!(git(&w.root, &["log", "-1", "--format=%s"]), tool_s);
    let left = format!(
        "file-staged: COMMITTED=1 committed nothing - left uncommitted as it stands: {TASKS_MD}"
    );
    assert!(said.stdout.contains(&left), "{}", said.stdout);
    assert_eq!(
        git(&w.root, &["status", "--porcelain", "--untracked-files=no"]),
        format!("M {TASKS_MD}")
    );
    let again = super::chosen(&w.root, "", "", &[], "1");
    assert!(again.stdout.contains("nothing to file"), "{}", again.stdout);
    let both = super::chosen(&w.root, "", "451: x", &[], "1");
    assert_eq!(both.code, 2);
    assert!(
        both.stderr
            .contains("COMMITTED=1 files the clone's HEAD and commits nothing"),
        "{}",
        both.stderr
    );
    let off = World::new("file-staged-committed-off", "{}\n");
    assert_eq!(super::file_committed(&off.root, None).code, 2);
    let nowhere = off.dir.join("nowhere");
    assert_eq!(super::file_committed(&nowhere, None).code, 1);
}
