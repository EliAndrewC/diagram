// The coordinator's filing onto `staging` on a scratch clone: refused where `hand-in-base` is not `staged` and on each other ground, a
// fast-forward, a replay onto a tip a hand-in moved, a conflict the carry's rules resolve and one they cannot, a lost swap done again and
// one lost past the bound.

use std::cell::Cell;
use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{git, put, task_file, task_text, tasks, tick};
use l7r_os::tempdir::TempDir;

use super::super::branches::STAGING;
use super::super::take_main::TAKE_TRIES;
use super::{cli, file, file_from};
use crate::held::repo;
use l7r_gate_land_base::testkit::TASKS;
use l7r_gate_task_base::testkit::quiet_census;

mod own_paths;
pub(super) use own_paths::SPEC_MD;
use own_paths::{the_draft_stands, with_a_foreign_draft, DRAFT, PLAN_MD};

pub(super) const TASKS_MD: &str = "specs/open/features/451-x/tasks.md";
// The directory of the feature these worlds file on.
pub(super) const HOME: &str = "specs/open/features/451-x";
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
        put(&root, "specs/open/features/451-x/spec.md", FAITHFUL_SPEC);
        // its open task a file of its own
        put(&root, TASKS_MD, &list(""));
        with_task(&root, "T9");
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

    // `file` of a fix made by hand: stopped, answered, and its commit filed.
    fn filed_answered(&self, msg: &str, files: &[&str]) -> l7r_gate_core::Reply {
        let files: Vec<String> = files.iter().map(|f| (*f).to_owned()).collect();
        let said = file(&self.root, msg, &files, None);
        assert!(said.stderr.contains("make hand-fix"), "{}", said.stderr);
        self.answered();
        super::file_committed(&self.root, None)
    }

    // The clone's HEAD, a fix made by hand, given its answers as `make hand-fix` keeps them.
    fn answered(&self) {
        let of = |form: &str| git(&self.root, &["log", "-1", form]);
        let (id, authored, subject) = (of("--format=%H"), of("--format=%at"), of("--format=%s"));
        let row = serde_json::json!({"commit": id, "authored": authored, "subject": subject});
        let at = format!(".git/l7r-hand-fixes/{id}.json");
        put(&self.root, &at, &row.to_string());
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

// The feature's `tasks.md` with the lines `more` at its end: no open task's, each of which is a file.
fn list(more: &str) -> String {
    TASKS.replace("- [ ] T9 nine\n", more)
}

// The same with a finished task `id` added as a line, for a test of the merge of one list's lines.
fn with_line(id: &str) -> String {
    list(&format!("- [x] {id} filed\n"))
}

// Whether the revision `rev` holds the open task `id` as a file of its own.
fn holds_task(root: &Path, rev: &str, id: &str) -> bool {
    let path = task_file(HOME, id);
    git(root, &["ls-tree", "--name-only", rev, "--", &path]) == path
}

// The `FILES=` that names the file of the task `id`, which a filing takes no new file under `specs/` without.
fn own(id: &str) -> [String; 1] {
    [task_file(HOME, id)]
}

// The task `id` filed in the tree `root`, a file of its own.
fn with_task(root: &Path, id: &str) {
    tasks(root, HOME, &[&format!("{id} filed")]);
}

#[test]
fn off_staged_on_each_ground_nothing_is_done() {
    let w = World::new(
        "file-staged-origin",
        "{\"hand-in-base\": {\"state\": \"origin\"}}\n",
    );
    with_task(&w.root, "T10");
    let said = file(&w.root, "file it", &own("T10"), None);
    assert_eq!(said.code, 2, "{}", said.stderr);
    assert!(said.stderr.contains("hand-in-base is not staged, so a filing goes to main as before: scripts/sync-with-main.sh done"), "{}", said.stderr);
    // the command form reads MSG and FILES from the environment: the same refusal
    assert_eq!(cli("--file-staged", &w.root).code, 2);
    // a record that does not parse
    put(&w.root, "docs/settings/switches.json", "not json");
    let said = file(&w.root, "file it", &own("T10"), None);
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
    l7r_text::builder_pool::write(&w.root.join(".git"), &[]).unwrap();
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
    let coordinator = l7r_text::builder_pool::Tree {
        tree: w.tool.clone(),
        feature: String::new(),
        tasks: vec![l7r_text::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    l7r_text::builder_pool::write(&w.root.join(".git"), &[coordinator]).unwrap();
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
    with_task(&w.root, "T10");
    git(&w.root, &["add", "-A"]);
    let said = file(&w.root, "file it", &[], None);
    assert!(
        said.stderr.contains("unfinished work in the clone"),
        "{}",
        said.stderr
    );
    git(&w.root, &["reset", "-q"]);
    // no MSG for the changes
    let said = file(&w.root, " ", &own("T10"), None);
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
    with_task(&w.root, "T10");
    put(&w.root, "specs/open/features/451-x/new.md", "new\n");
    let said = file(
        &w.root,
        "451: T10 filed",
        &[
            "specs/open/features/451-x/new.md".to_owned(),
            task_file(HOME, "T10"),
        ],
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
        format!(
            "specs/open/features/451-x/new.md\n{}",
            task_file(HOME, "T10")
        )
    );
    // a commit already made in the clone files the same way
    put(&w.root, "rust/other.rs", "fn o() {}\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "made by hand"]);
    w.answered();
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
    w.hand_in(&[(TASKS_MD, &with_line("T11"))]);
    put(&w.root, TASKS_MD, &with_line("T10"));
    let said = file(&w.root, "451: T10 filed", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout
            .contains("replayed, 1 commit(s), resolved: specs/open/features/451-x/tasks.md"),
        "{}",
        said.stdout
    );
    let both = at_tip(&w, TASKS_MD);
    assert!(both.contains("T10 filed") && both.contains("T11 filed"));
    // code both sides changed: no rule resolves it
    let held = w.hand_in(&[("rust/lib.rs", "fn b() {}\n")]);
    put(&w.root, "rust/lib.rs", "fn c() {}\n");
    // not the coordinator's file, so named
    let said = w.filed_answered("the clone's code", &["rust/lib.rs"]);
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

// The clone's tick moved an open task's file where a hand-in on `staging` had edited it: the task is finished, once. What still stops is in
// `rust/gate/crates/land_carry/src/carry/settled/tests.rs`.
#[test]
fn a_tick_meeting_an_edit_of_its_open_task_leaves_it_finished_once() {
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
    let w = World::new("file-staged-tick", STAGED);
    with_task(&w.root, "T10");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "T10 filed"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    let nine = task_file(HOME, "T9");
    let text = std::fs::read_to_string(w.root.join(&nine)).unwrap();
    w.hand_in(&[(&nine, &text.replace("title: filed", "title: filed, edited"))]);
    tick(&w.root, HOME, &["T9"]);
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "451: T9 ticked"]);
    let said = file(&w.root, "", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!holds_task(&w.root, STAGING, "T9"), "{}", said.stdout);
    let finished = at_tip(&w, &format!("{HOME}/tasks/closed/F451.T9.md"));
    assert!(finished.contains("title: filed, edited"), "{finished}");
    assert!(filed_under(&w));
}

#[test]
fn a_lost_swap_is_done_again_on_the_tip_that_stands_and_one_lost_past_the_bound_stops() {
    let w = World::new("file-staged-lost", STAGED);
    with_task(&w.root, "T10");
    let n = Cell::new(0);
    let tool = w.tool.clone();
    let once = || {
        if n.get() == 0 {
            hand_in_at(&tool, &[("rust/first.rs", "fn f() {}\n")]);
        }
        n.set(n.get() + 1);
    };
    let said = file(&w.root, "451: T10 filed", &own("T10"), Some(&once));
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(n.get(), 2);
    assert!(filed_under(&w));
    assert_eq!(at_tip(&w, "rust/first.rs"), "fn f() {}");
    // every swap lost: the clone's commit left at its HEAD, unfiled
    with_task(&w.root, "T12");
    let k = Cell::new(0);
    let always = || {
        k.set(k.get() + 1);
        hand_in_at(&tool, &[(&format!("rust/n{}.rs", k.get()), "fn n() {}\n")]);
    };
    let said = file(&w.root, "451: T12 filed", &own("T12"), Some(&always));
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
    with_task(&w.root, "T10");
    let said = file(&w.root, "451: T10 filed", &own("T10"), None);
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
    put(&w.root, TASKS_MD, &with_line("T10"));
    put(
        &w.root,
        "specs/open/features/451-x/tasks-done.md",
        "- [x] T1 one\n",
    );
    put(&w.root, "specs/open/features/451-x/plan-done.md", "## T1\n");
    put(
        &w.root,
        "specs/open/features/451-x/archive/index.json",
        "{}\n",
    );
    put(
        &w.root,
        "specs/open/features/451-x/archive/plan-done-001.md",
        "## T0\n",
    );
    git(
        &w.root,
        &[
            "add",
            "--",
            "specs/open/features/451-x/tasks-done.md",
            "specs/open/features/451-x/plan-done.md",
            "specs/open/features/451-x/archive",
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
        "specs/open/features/451-x/archive/index.json\nspecs/open/features/451-x/archive/plan-done-001.md\nspecs/open/features/451-x/plan-done.md\nspecs/open/features/451-x/tasks-done.md\nspecs/open/features/451-x/tasks.md"
    );
    // a staged path that is not the tick's - beside one that is - refuses, naming it alone
    put(
        &w.root,
        "specs/open/features/451-x/archive/index.json",
        "{\"a\": 1}\n",
    );
    put(&w.root, "rust/lib.rs", "fn s() {}\n");
    put(
        &w.root,
        "specs/open/features/451-x/archive-notes.md",
        "not the archive\n",
    );
    git(
        &w.root,
        &[
            "add",
            "--",
            "specs/open/features/451-x/archive/index.json",
            "rust/lib.rs",
            "specs/open/features/451-x/archive-notes.md",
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
        "specs/open/features/464-x/plan-done.md",
        "specs/open/features/464-x/tasks-done.md",
        "specs/open/features/464-x/archive/index.json",
        "specs/open/features/464-x/archive/plan-review/T1.json",
    ] {
        assert!(the_tick_s(yes), "{yes}");
    }
    for no in [
        "specs/open/features/464-x/tasks.md",
        "specs/open/features/464-x/archive",
        "specs/open/features/464-x/archived/a.md",
        "specs//plan-done.md",
        "specs/plan-done.md",
        "plan-done.md",
        "docs/464-x/plan-done.md",
        "specs/open/features/464-x/sub/plan-done.md",
    ] {
        assert!(!the_tick_s(no), "{no}");
    }
}

// The filing a handout starts beside itself (`land --file-beside`): the clone's own commit on `staging`, the clone untouched, no tree of
// a builder's taken. Catches one that works in the clone, or that stands no scratch tree and says nothing.
#[test]
fn the_clone_s_head_is_filed_from_a_scratch_tree_beside() {
    let w = World::on_git("file-staged-beside", STAGED);
    w.hand_in(&[("rust/handed.rs", "fn h() {}\n")]);
    put(&w.root, "docs/own.md", "own\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the session's own"]);
    put(&w.root, "docs/own.md", "uncommitted\n");
    let head = w.rev("HEAD");
    let said = super::file_beside(&w.root, &head);
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert_eq!(at_tip(&w, "docs/own.md"), "own");
    assert_eq!(at_tip(&w, "rust/handed.rs"), "fn h() {}");
    let left = std::fs::read_to_string(w.root.join("docs/own.md")).unwrap();
    assert_eq!(
        (w.rev("HEAD"), left.as_str()),
        (head.clone(), "uncommitted\n")
    );
    git(&w.root, &["update-ref", "-d", STAGING]);
    let said = super::file_beside(&w.root, &head);
    assert_eq!(said.code, 1);
    assert!(said.stderr.starts_with("file-staged: "), "{}", said.stderr);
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
    with_task(&w.root, "T10");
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
    assert!(w.root.join(task_file(HOME, "T10")).is_file());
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
    let early = list("").replace("# Tasks\n\n", "# Tasks\n\n- [x] T10 another task\n\n");
    let held = w.hand_in(&[(TASKS_MD, &early)]);
    put(&w.root, TASKS_MD, &with_line("T10"));
    let said = file(&w.root, "451: T10 filed", &[], None);
    assert_eq!(said.code, 1, "{}", said.stdout);
    let err = said.stderr;
    let stopped = err.contains("file-staged: STOPPED - refs/heads/staging unmoved");
    let named = err.contains("feature 451: task id T10 is on two task lines");
    assert!(stopped && named, "{err}");
    assert_eq!(w.rev(STAGING), held);
    // the clone's own commit made it alone (a fast-forward): stopped the same way
    let w = World::new("file-staged-taken-ff", STAGED);
    put(&w.root, TASKS_MD, &list("- [x] T9 again\n"));
    let tip = w.rev(STAGING);
    let said = file(&w.root, "451: T9 again", &[], None);
    assert_eq!(said.code, 1, "{}", said.stdout);
    let err = said.stderr;
    assert!(err.contains("task id T9 is on two task lines"), "{err}");
    assert_eq!(w.rev(STAGING), tip);
    // the duplicate removed and filed: a fast-forward
    put(&w.root, TASKS_MD, &list(""));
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

mod archive_stop;
mod by_ref;
mod committed;
mod coverage;
mod develop;
mod guides;
mod hand_answers;
mod held;
mod held_again;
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
mod scale;
mod settled_alone;
mod shelf;
mod tick;
mod tick_lookups;
mod uncommitted;
mod verified;

// The commits an agent made alone on the clone's HEAD, as the tier-cycle's carried task lines and its ledger row are, filed by
// `COMMITTED=1` with nothing committed: the session's own uncommitted edit of a task stays in the tree, named; refused beside a MSG or
// FILES; nothing new is nothing to file.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.filings_own_files.
#[test]
fn committed_files_the_clone_s_head_alone_and_leaves_every_uncommitted_edit() {
    let w = World::new("file-staged-committed", STAGED);
    let tool_s =
        "the tier review of lane-125: the fix-up's carried findings filed as 451 T10 (468 T117)";
    with_task(&w.root, "T10");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", tool_s]);
    let made = w.rev("HEAD");
    task_text(&w.root, HOME, "T10", "edited\n");
    let edited = task_file(HOME, "T10");
    let said = super::chosen(&w.root, "", "", &[], "1");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(w.rev(STAGING), made);
    assert_eq!(git(&w.root, &["log", "-1", "--format=%s"]), tool_s);
    let left = format!(
        "file-staged: COMMITTED=1 committed nothing - left uncommitted as it stands: {edited}"
    );
    assert!(said.stdout.contains(&left), "{}", said.stdout);
    assert_eq!(
        git(&w.root, &["status", "--porcelain", "--untracked-files=no"]),
        format!("M {edited}")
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
