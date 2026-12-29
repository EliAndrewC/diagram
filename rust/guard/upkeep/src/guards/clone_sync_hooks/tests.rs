// The decider on the shapes of `tests/hooks/test-clone-sync-hooks.sh`, which drives the hook itself. Each world is the develop branch
// layout: a checkout `karo` with one commit, its coordinator's tree `.worktrees/coordinator` (its `.git` a file naming
// `karo/.git`) and the pool's registry naming it, the repository held in memory; the sync script and the gate launcher are stood in
// for (`karo_os::testkit`), steered by marker files, so no process is started for them. The rules only a session clone reaches have
// their cases in `clones.rs` and `parked.rs`, on the same checkout with no registry.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::claims::{forbidden, forked_from, parked_by, sid_is_live, Sessions, LISTINGS};
use super::{decide, judge, Ctx};
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;
use karo_os::testkit::{self, says};
use karo_os::tool::{ask, Said};
use karo_text::builder_pool::{self, Tree, COORDINATOR};

fn git(dir: &Path, args: &[&str]) -> Said {
    let d = dir.to_string_lossy();
    let all: Vec<&str> = [
        "-C",
        d.as_ref(),
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "-c",
        "commit.gpgsign=false",
    ]
    .into_iter()
    .chain(args.iter().copied())
    .collect();
    ask(Path::new("/"), "git", &all, "")
}

// A script of the tree's that this thread stands in for: an empty file, since the guard asks whether it is there.
fn stands(p: &Path) {
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, "").unwrap();
}

const SYNC: &str = "scripts/sync-with-main.sh";
const GATE: &str = "scripts/gates/karo-gate.sh";

// The tree's sync: its arguments kept in `sync-args` in the tree's own git directory, a fast-forward to its base - `develop`, a session
// clone's `origin/main` - where `sync-ff` is there, and its exit from `sync-rc`.
fn synced(tree: &Path, words: &[&str]) -> Said {
    let own = PathBuf::from(git(tree, &["rev-parse", "--absolute-git-dir"]).out);
    std::fs::write(own.join("sync-args"), format!("{}\n", words.join(" "))).unwrap();
    if own.join("sync-ff").is_file() {
        let develop = "refs/heads/develop";
        let made = git(tree, &["rev-parse", "--verify", "-q", develop]).ok();
        let base = if made {
            develop
        } else {
            "refs/remotes/origin/main"
        };
        git(tree, &["merge", "-q", "--ff-only", base]);
    }
    let rc = std::fs::read_to_string(own.join("sync-rc")).unwrap_or_default();
    says(rc.parse().unwrap_or(0), "")
}

// The sync is `git merge -q <words>` from here on.
fn sync_merges(words: &'static [&'static str]) {
    testkit::program(SYNC, move |tree, _| {
        git(tree, &[&["merge", "-q"], words].concat())
    });
}

// The launcher of `tree` answers each question with the exit `1` from here on, its first word kept in `asked`.
fn gate_noted(tree: &Path, asked: &Path) {
    let (script, asked) = (tree.join(GATE), asked.to_path_buf());
    stands(&script);
    testkit::launcher(&script, move |words| {
        let kept = std::fs::read_to_string(&asked).unwrap_or_default();
        std::fs::write(&asked, format!("{kept}{}\n", words[0])).unwrap();
        says(1, "")
    });
}

// What git ignores in each tree: `.claude` for its `settings.local.json`, which the real repository ignores and the hook writes at a
// session's start.
const EXCLUDE: &str = "scripts/\n.making\n.claude\n";

// A world of its own.
struct World {
    main: PathBuf,
    // The session's tree: the coordinator's (`World::new`), or the session clone (`World::clones`).
    clone: PathBuf,
    // The session tree's own git directory, where its sync fake and gate lock fake read their markers.
    gitdir: PathBuf,
    // The git common directory: the lane, the said-once records and the usage log.
    common: PathBuf,
    tree: PathBuf,
    sessions: PathBuf,
    // The session clone's shape: `advance` fetches, as a clone's own objects need.
    old: bool,
    _root: karo_os::tempdir::TempDir,
}

impl World {
    // The develop branch layout: the registry names `.worktrees/coordinator`, the session's tree.
    fn new(tag: &str) -> Self {
        let w = Self::made(tag);
        let coordinator = w.main.join(".worktrees").join(COORDINATOR);
        let entry = Tree {
            tree: coordinator.clone(),
            feature: String::new(),
            tasks: vec![COORDINATOR.to_owned()],
            since: String::new(),
        };
        builder_pool::write(&w.common, &[entry]).unwrap();
        let gitdir = w.common.join("worktrees").join(COORDINATOR);
        Self {
            clone: coordinator,
            gitdir,
            ..w
        }
    }

    // The session clone's shape (no registry; the session's tree `.clones/mine`), for `clones.rs` and `parked.rs`.
    fn clones(tag: &str) -> Self {
        let w = Self::made(tag);
        let clone = w.main.join(".clones/mine");
        testkit::held_clone(&w.main, &clone);
        std::fs::create_dir_all(clone.join(".git/info")).unwrap();
        std::fs::write(clone.join(".git/info/exclude"), EXCLUDE).unwrap();
        stands(&clone.join(SYNC));
        w.making(&clone);
        let gitdir = clone.join(".git");
        Self {
            clone,
            common: gitdir.clone(),
            gitdir,
            old: true,
            ..w
        }
    }

    // The checkout, with one commit and `origin/main` at it, and its coordinator's tree; no registry.
    fn made(tag: &str) -> Self {
        karo_os::log::quiet();
        let root = karo_os::tempdir::TempDir::new(&format!("guard-cs-{tag}"));
        let main = root.join("karo");
        let sessions = root.join("sessions");
        std::fs::create_dir_all(&main).unwrap();
        std::fs::create_dir_all(&sessions).unwrap();
        testkit::git::run(&main.to_string_lossy(), &["init", "-q", "-b", "main"]);
        std::fs::write(main.join(".gitignore"), ".clones/\n.worktrees/\n").unwrap();
        git(&main, &["add", ".gitignore"]);
        git(&main, &["commit", "-q", "-m", "one"]);
        git(&main, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
        let common = main.join(".git");
        std::fs::create_dir_all(common.join("info")).unwrap();
        std::fs::write(common.join("info/exclude"), EXCLUDE).unwrap();
        let (tree, gd) = (
            main.join(".worktrees").join(COORDINATOR),
            common.join("worktrees").join(COORDINATOR),
        );
        let t = tree.to_string_lossy();
        assert!(git(&main, &["worktree", "add", "-q", "--detach", &t]).ok());
        stands(&tree.join(SYNC));
        testkit::program(SYNC, synced);
        Self {
            clone: tree,
            gitdir: gd,
            common,
            tree: root.join("tree"),
            main,
            sessions,
            old: false,
            _root: root,
        }
        .at_rest()
    }

    // The hook's own launcher stood in for, asked of the session's tree.
    fn at_rest(self) -> Self {
        self.making(&self.clone);
        self
    }

    // The hook's tree's launcher answers `own-make`: a make runs in `clone` while `.making` stands there.
    fn making(&self, clone: &Path) {
        let (script, mark) = (self.tree.join(GATE), clone.join(".making"));
        stands(&script);
        testkit::launcher(&script, move |_| says(i32::from(!mark.is_file()), ""));
    }

    // Main moves on a commit the tree does not have; `origin` follows, and in the layout `develop`, unless the commit is a stray.
    fn advance(&self, file: &str, stray: bool) {
        std::fs::create_dir_all(self.main.join(file).parent().unwrap()).unwrap();
        std::fs::write(self.main.join(file), "x").unwrap();
        git(&self.main, &["add", file]);
        git(&self.main, &["commit", "-q", "-m", "two"]);
        if !stray {
            git(
                &self.main,
                &["update-ref", "refs/remotes/origin/main", "HEAD"],
            );
            self.develops();
        }
        self.fetch();
    }

    // `develop` at main's tip, in the layout: the base the coordinator's tree is judged by.
    fn develops(&self) {
        if !self.old {
            git(&self.main, &["update-ref", "refs/heads/develop", "HEAD"]);
        }
    }

    // The session clone fetches main's objects; a worktree shares them.
    fn fetch(&self) {
        if self.old {
            git(&self.clone, &["fetch", "-q", "origin"]);
        }
    }

    // Main moves on one commit per file, `origin` following, with one fetch at the end: a fetch a commit would make the test slow.
    fn advance_all(&self, files: &[&str]) {
        for file in files {
            std::fs::create_dir_all(self.main.join(file).parent().unwrap()).unwrap();
            std::fs::write(self.main.join(file), "x").unwrap();
            git(&self.main, &["add", file]);
            git(&self.main, &["commit", "-q", "-m", file]);
        }
        git(
            &self.main,
            &["update-ref", "refs/remotes/origin/main", "HEAD"],
        );
        self.fetch();
    }

    // Session `sid`'s claim of `clone` in the claim map, which the live-claim backstop reads.
    fn claim(&self, sid: &str, clone: &Path) {
        let map = self.main.join(".tooling/session-claims");
        std::fs::create_dir_all(&map).unwrap();
        std::fs::write(map.join(sid), clone.to_string_lossy().as_bytes()).unwrap();
    }

    // A transcript whose last `/rename` names the session `title`.
    fn titled(&self, title: &str) -> String {
        let t = self.sessions.join(format!("{title}.jsonl"));
        std::fs::write(
            &t,
            json!({"type": "custom-title", "customTitle": title}).to_string(),
        )
        .unwrap();
        t.to_string_lossy().into_owned()
    }

    fn session(&self, input: &Value) -> Session {
        let (m, s) = (
            self.main.to_string_lossy().into_owned(),
            self.sessions.to_string_lossy().into_owned(),
        );
        Session::with_env(input, |k| match k {
            "CLONE_MAIN" => Some(m.clone()),
            "CLONE_SESSIONS_DIR" => Some(s.clone()),
            _ => None,
        })
    }

    // A session stands in the world's own tree unless its input names another `cwd`: the layout's coordinator's session is the one
    // standing in the coordinator's tree.
    fn run(&self, name: &str, mut input: Value) -> Vec<Answer> {
        if let Some(fields) = input.as_object_mut() {
            fields
                .entry("cwd")
                .or_insert_with(|| json!(self.clone.to_string_lossy()));
        }
        let session = self.session(&input);
        let event = Event {
            name: name.to_owned(),
            input,
        };
        judge(&Ctx {
            event: &event,
            session: &session,
            main: self.main.clone(),
            tree: self.tree.clone(),
        })
    }

    fn edit(&self, sid: &str, transcript: &str, path: &Path) -> Vec<Answer> {
        self.run(
            "PreToolUse",
            json!({"session_id": sid, "transcript_path": transcript, "tool_name": "Write", "tool_input": {"file_path": path.to_string_lossy()}}),
        )
    }

    fn prompt(&self, sid: &str, transcript: &str) -> String {
        let got = self.run(
            "UserPromptSubmit",
            json!({"session_id": sid, "transcript_path": transcript}),
        );
        if let [Answer::Print(s)] = &got[..] {
            s.clone()
        } else {
            assert!(got.is_empty());
            String::new()
        }
    }
}

fn refused(got: &[Answer], words: &str) -> bool {
    matches!(got, [Answer::Refuse(w)] if w.contains(words))
}

fn told(got: &[Answer], words: &str) -> bool {
    matches!(got, [Answer::Notice(w)] if w.contains(words))
}

// The world is the develop branch layout: the registry's word makes the coordinator's tree the session's.
#[test]
fn the_world_is_the_develop_branch_layout() {
    let w = World::new("shape");
    let l = karo_text::layout::Layout::of(&w.clone).unwrap();
    assert_eq!(l.shape(), karo_text::layout::Shape::Layout);
    assert_eq!(l.coordinator(), w.clone);
    assert_eq!(
        git(&w.clone, &["rev-parse", "--absolute-git-dir"]).out,
        w.gitdir.to_string_lossy()
    );
}

// Asserts SYNC_IN_LOCK_BOUNDED.stale_base_synced_first.
#[test]
fn an_edit_outside_the_tree_or_into_a_dirty_one_is_let_through() {
    let w = World::new("through");
    let me = w.titled("mine");
    assert!(w.edit("s", &me, &w.main.join("a.txt")).is_empty());
    assert!(w.edit("s", &me, &w.clone.join("")).is_empty());
    assert!(w
        .edit("s", &me, &w.main.join(".worktrees/b1/a.txt"))
        .is_empty());
    std::fs::write(w.clone.join("wip.txt"), "x").unwrap();
    assert!(w.edit("s", &me, &w.clone.join("a.txt")).is_empty());
    let claimed = std::fs::read_to_string(w.main.join(".tooling/session-claims/s")).unwrap();
    assert_eq!(claimed, w.clone.to_string_lossy());
}

#[test]
fn a_tree_another_live_session_claims_is_refused() {
    let w = World::new("live");
    let mut other = fake(&["claude"]);
    std::fs::write(
        w.sessions.join(format!("{}.json", other.id())),
        json!({"sessionId": "them"}).to_string(),
    )
    .unwrap();
    std::fs::write(
        w.sessions.join("x.json"),
        json!({"sessionId": "nopid"}).to_string(),
    )
    .unwrap();
    std::fs::write(w.sessions.join("bad.json"), "{").unwrap();
    w.claim("them", &w.clone);
    w.claim(".hidden", &w.clone);
    let got = w.edit("s", "", &w.clone.join("a.txt"));
    let _ = other.kill();
    let _ = other.wait();
    assert!(refused(
        &got,
        "already occupied by another live session (them)"
    ));
    let section = "(CLAUDE.md 'Worktrees' - claim backstop)";
    assert!(refused(&got, section), "{got:?}");
    let (here, nowhere) = (
        Sessions::read(&w.sessions),
        Sessions::read(Path::new("/nowhere")),
    );
    assert!(!sid_is_live("nopid", &here) && !sid_is_live("them", &nowhere));
    assert!(w.edit("", "", &w.clone.join("a.txt")).is_empty());
    assert!(forbidden(&w.main, &w.main) && !forbidden(&w.clone, &w.main));
}

// A stand-in session: a process running `sh -c 'read _' <args...>`, returned once its own command line shows (a spawned child
// carries its parent's until it execs: on a loaded host the guard would read "not claude").
//
// It waits on a pipe this test holds, in the shell itself, and so ends at the test's `kill`, or with the pipe when a test panics
// before it. Do not make it wait in a `sleep`: that is the shell's child, which a `kill` of the shell leaves behind with the test
// binary's stdout and stderr, holding the gate's read of the run open until the sleep is up.
fn fake(args: &[&str]) -> std::process::Child {
    let child = std::process::Command::new("sh")
        .args(["-c", "read _"])
        .args(args)
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let cmdline = format!("/proc/{}/cmdline", child.id());
    let _ = (0..1000).find(|_| {
        std::thread::sleep(std::time::Duration::from_millis(2));
        std::fs::read_to_string(&cmdline).is_ok_and(|c| c.contains("claude"))
    });
    child
}

// A stand-in session starts no process of its own: one would outlive the kill and hold the test run's output open ([`fake`]).
#[test]
fn a_stand_in_session_starts_no_process_of_its_own() {
    let mut session = fake(&["claude"]);
    let pid = session.id();
    let children = std::fs::read_to_string(format!("/proc/{pid}/task/{pid}/children"));
    let _ = session.kill();
    let _ = session.wait();
    assert_eq!(children.unwrap(), "");
}

#[test]
fn a_forked_background_session_shares_its_launchers_tree() {
    // a background job runs as `--fork-session --resume <parent>`; the parent claims the tree and is live
    let w = World::new("forked");
    let mut parent = fake(&["claude"]);
    let mut child = fake(&["claude", "--fork-session", "--resume", "/p/them.jsonl"]);
    let mut stranger = fake(&["claude", "--resume", "/p/them.jsonl"]);
    for (pid, sid) in [
        (parent.id(), "them"),
        (child.id(), "s"),
        (stranger.id(), "t"),
    ] {
        std::fs::write(
            w.sessions.join(format!("{pid}.json")),
            json!({"sessionId": sid}).to_string(),
        )
        .unwrap();
    }
    w.claim("them", &w.clone);
    // the stranger first: the forked session's own edit claims the tree for it too
    let not_forked = w.edit("t", "", &w.clone.join("a.txt"));
    let forked = w.edit("s", "", &w.clone.join("a.txt"));
    assert_eq!(forked_from("s", &Sessions::read(&w.sessions)), "them");
    assert_eq!(forked_from("t", &Sessions::read(&w.sessions)), "");
    assert_eq!(forked_from("nobody", &Sessions::read(&w.sessions)), "");
    for p in [&mut parent, &mut child, &mut stranger] {
        let _ = p.kill();
        let _ = p.wait();
    }
    assert!(!refused(&forked, "already occupied"), "{forked:?}");
    assert!(refused(
        &not_forked,
        "already occupied by another live session (them)"
    ));
}

#[test]
fn a_parked_background_job_shares_its_parkers_tree() {
    // a job Claude Code runs in the background is `claude bg-spare`, whose command line names no parent; its record is `kind: bg`
    // with a `jobId`, and the live session it was parked from names that job as its own record's `parkedJobId`
    let w = World::new("parked");
    let spare = ["claude", "bg-spare", "--bg-spare", "/tmp/x.claim.sock"];
    let mut procs = Vec::new();
    for (args, rec) in [
        // the claimant, which parked job j1; `u` parked j2 and claims nothing; `v`'s job j3 was parked by no one
        (
            &["claude"][..],
            json!({"sessionId": "them", "kind": "interactive", "parkedJobId": "j1"}),
        ),
        (
            &spare[..],
            json!({"sessionId": "s", "kind": "bg", "jobId": "j1"}),
        ),
        (
            &["claude"][..],
            json!({"sessionId": "u", "kind": "interactive", "parkedJobId": "j2"}),
        ),
        (
            &spare[..],
            json!({"sessionId": "t", "kind": "bg", "jobId": "j2"}),
        ),
        (
            &spare[..],
            json!({"sessionId": "v", "kind": "bg", "jobId": "j3"}),
        ),
    ] {
        let p = fake(args);
        std::fs::write(w.sessions.join(format!("{}.json", p.id())), rec.to_string()).unwrap();
        procs.push(p);
    }
    w.claim("them", &w.clone);
    // the refused first: an edit let through claims the tree for its session too
    let parked_elsewhere = w.edit("t", "", &w.clone.join("a.txt"));
    let parked_by_none = w.edit("v", "", &w.clone.join("a.txt"));
    let parked = w.edit("s", "", &w.clone.join("a.txt"));
    assert_eq!(parked_by("s", &Sessions::read(&w.sessions)), "them");
    assert_eq!(parked_by("t", &Sessions::read(&w.sessions)), "u");
    // no one parked j3; `them` has no job, and an empty job must not match the records that parked nothing
    for sid in ["v", "them", "nobody", ""] {
        assert_eq!(parked_by(sid, &Sessions::read(&w.sessions)), "", "{sid}");
    }
    assert_eq!(parked_by("s", &Sessions::read(Path::new("/nowhere"))), "");
    for p in &mut procs {
        let _ = p.kill();
        let _ = p.wait();
    }
    assert!(!refused(&parked, "already occupied"), "{parked:?}");
    // one line each: a message argument on a line of its own is a line only a failure reaches
    let occupied = "already occupied by another live session (them)";
    for got in [&parked_elsewhere, &parked_by_none] {
        assert!(refused(got, occupied), "{got:?}");
    }
}

// The listings of the sessions directory one Edit of `a.txt` by `s` in the clean tree makes, and its answers.
fn edit_listings(w: &World, transcript: &str) -> (u32, Vec<Answer>) {
    LISTINGS.with(|n| n.set(0));
    let got = w.edit("s", transcript, &w.clone.join("a.txt"));
    (LISTINGS.with(std::cell::Cell::get), got)
}

// A clean tree's Edit lists the sessions directory once, however many dead sessions claim the tree: each listing opens every record.
// A live session claiming the tree is still refused.
#[test]
fn a_clean_trees_edit_lists_the_sessions_directory_once() {
    let w = World::new("listings");
    let me = w.titled("mine");
    for dead in ["d1", "d2", "d3"] {
        w.claim(dead, &w.clone);
        std::fs::write(
            w.sessions.join(format!("{dead}.json")),
            json!({"sessionId": dead}).to_string(),
        )
        .unwrap();
    }
    w.claim("elsewhere", &w.main.join(".worktrees/b1"));
    let map = w.main.join(".tooling/session-claims");
    std::fs::write(map.join("e1"), "").unwrap();
    std::fs::write(map.join("e2"), "").unwrap();
    let (listed, got) = edit_listings(&w, &me);
    assert!(got.is_empty(), "{got:?}");
    assert_eq!(listed, 1);
    let mut other = fake(&["claude"]);
    std::fs::write(
        w.sessions.join(format!("{}.json", other.id())),
        json!({"sessionId": "them"}).to_string(),
    )
    .unwrap();
    w.claim("them", &w.clone);
    let (listed, got) = edit_listings(&w, &me);
    let _ = other.kill();
    let _ = other.wait();
    let occupied = "already occupied by another live session (them)";
    assert!(refused(&got, occupied), "{got:?}");
    assert_eq!(listed, 1);
}

#[test]
fn a_clean_tree_on_main_is_claimed_and_one_behind_a_stray_is_refused() {
    let w = World::clones("stray");
    assert!(w.edit("s", "", &w.clone.join("a.txt")).is_empty());
    w.advance("b.txt", true);
    let got = w.edit("s", "", &w.clone.join("a.txt"));
    assert!(refused(
        &got,
        "is carrying a commit GitHub main does not have"
    ));
    let section = "(docs/process/worktrees.md, 'Name the tree in the command')";
    assert!(refused(&got, section), "{got:?}");
}

// Asserts SYNC_IN_LOCK_BOUNDED.stale_base_synced_first.
#[test]
fn a_tree_behind_under_a_make_or_a_gate_lock_waits() {
    let w = World::new("running");
    w.advance("b.txt", false);
    std::fs::write(w.clone.join(".making"), "").unwrap();
    assert!(told(
        &w.edit("s", "", &w.clone.join("a.txt")),
        "but a make runs in it"
    ));
    std::fs::remove_file(w.clone.join(".making")).unwrap();
    let gate = w.clone.join(GATE);
    stands(&gate);
    testkit::launcher(&gate, |words| {
        says(i32::from(!Path::new(words[2]).join("held").is_file()), "")
    });
    std::fs::write(w.gitdir.join("held"), "").unwrap();
    assert!(told(
        &w.edit("s", "", &w.clone.join("a.txt")),
        "but a make runs in it"
    ));
    // Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
    // Catches a gate that runs in a project with no launcher of its own, its tree moved under it.
    let kept = w.main.join(".git/kept");
    testkit::tools_elsewhere(&w.clone, &kept);
    testkit::launcher(&kept.join(GATE), |words| {
        says(i32::from(!Path::new(words[2]).join("held").is_file()), "")
    });
    assert!(super::locked(&w.clone));
}

// Asserts SYNC_IN_LOCK_BOUNDED.stale_base_synced_first.
#[test]
fn a_tree_behind_that_cannot_fast_forward_is_refused() {
    let w = World::new("ff");
    w.advance("b.txt", false);
    std::fs::write(w.gitdir.join("sync-rc"), "1").unwrap();
    assert!(refused(
        &w.edit("s", "", &w.clone.join("a.txt")),
        "is clean (a new work unit) but behind develop"
    ));
}

// Asserts SYNC_IN_LOCK_BOUNDED.hook_fetch_bounded.
// Asserts SYNC_IN_LOCK_BOUNDED.stale_base_synced_first.
#[test]
fn a_tree_behind_is_fast_forwarded() {
    let w = World::new("ff-ok");
    w.advance("b.txt", false);
    std::fs::write(w.gitdir.join("sync-ff"), "").unwrap();
    assert!(told(
        &w.edit("s", "", &w.clone.join("a.txt")),
        "so develop was merged in"
    ));
    // `--hook`: a hook's run, so its steps are logged as the hook's and its gate queries build nothing
    let args = std::fs::read_to_string(w.gitdir.join("sync-args")).unwrap();
    assert_eq!(args, "sync-in --hook\n");
}

// The script's two waits under `--hook`, GitHub's and the lock's, and 10 s for its other steps end inside the time the hook gives the
// whole sync, so a busy lock or a silent GitHub skips its step and never ends the sync. The 10 s is a GUESS: 25 of the 1,118 hook runs
// of 2026-12-08 to 12-22 ran past it.
// Asserts SYNC_IN_LOCK_BOUNDED.lock_wait_bounded.
#[test]
fn the_sync_s_own_waits_end_inside_the_hook_s_bound() {
    let script = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../scripts/sync-with-main.sh"
    );
    let script = std::fs::read_to_string(script).unwrap();
    let wait = |name: &str| -> u64 {
        let set = format!("{name}=${{{name}:-");
        let value = script.lines().find_map(|l| l.strip_prefix(&set)).unwrap();
        value.trim_end_matches('}').parse().unwrap()
    };
    let waits = wait("SYNC_FETCH_SECS") + wait("SYNC_HOOK_LOCK_WAIT");
    assert!(waits + 10 <= super::SYNC_BOUND_S, "{waits}");
}

#[test]
fn a_mirror_with_no_head_judges_nothing() {
    let bare = World::new("bare");
    // the checkout's HEAD on a branch with no commit: `git rev-parse HEAD` there answers nothing, the tree's own HEAD untouched
    git(&bare.main, &["symbolic-ref", "HEAD", "refs/heads/unborn"]);
    assert!(bare.edit("s", "", &bare.clone.join("a.txt")).is_empty());
}

#[test]
fn a_dirty_trees_test_run_behind_main_is_told_why() {
    let w = World::new("behind");
    let make = |sid: &str, cmd: &str, tool: &str| {
        w.run(
            "PreToolUse",
            json!({"session_id": sid, "tool_name": tool, "tool_input": {"command": cmd}}),
        )
    };
    // a session with no id has no tree; the clean coordinator's tree is told nothing
    assert!(make("", "make quick", "Bash").is_empty());
    assert!(make("s", "make quick", "Bash").is_empty());
    std::fs::write(w.clone.join("wip.txt"), "x").unwrap();
    assert!(make("s", "make quick", "Bash").is_empty());
    assert!(make("s", "make lines", "Bash").is_empty());
    assert!(make("s", "make quick", "Read").is_empty());
}

// A dirty session clone, main moved on by `files`: the coordinator's tree is told nothing of main (`layout.rs`).
fn dirty_behind(tag: &str, files: &[&str]) -> World {
    let w = World::clones(tag);
    w.claim("s", &w.clone);
    std::fs::write(w.clone.join("wip.txt"), "x").unwrap();
    w.advance_all(files);
    w
}

fn make_in(w: &World, cmd: &str) -> Vec<Answer> {
    w.run(
        "PreToolUse",
        json!({"session_id": "s", "tool_name": "Bash", "tool_input": {"command": cmd}}),
    )
}

// The tree dirty and main one engine commit on, the run is told its paths are engine paths. Apart from
// `a_dirty_trees_test_run_behind_main_is_told_why`, and from the case of two commits, so that each stays fast.
#[test]
fn a_dirty_trees_test_run_behind_main_is_told_its_engine_paths() {
    let w = dirty_behind("behind-engine", &["map-data/x.py"]);
    assert!(told(&make_in(&w, "make quick"), "are ENGINE paths"));
}

// Main two commits on, one of them engine: `make done` is told both counts.
#[test]
fn a_dirty_trees_done_two_commits_behind_is_told_how_many_are_engine() {
    let w = dirty_behind("behind-two", &["map-data/x.py", "docs/y.md"]);
    let got = make_in(&w, "make done");
    assert!(told(&got, "main has 2 commit(s)") && told(&got, "1 changed file(s) are ENGINE"));
}

#[test]
fn a_dirty_trees_run_behind_on_docs_alone_is_told_it_is_cheap() {
    // a frozen map is no engine path, where it moves to either
    let w = dirty_behind("behind-docs", &["docs/y.md", "pool/legacy/h/h.json"]);
    assert!(told(
        &make_in(&w, "make quick"),
        "no changed file is an engine path"
    ));
    git(&w.main, &["update-ref", "-d", "refs/remotes/origin/main"]);
    assert!(make_in(&w, "make quick").is_empty());
}

// The active-feature pointer tracked again is said once a session, in a tree mid-task or not.
#[test]
fn a_tracked_pointer_is_named_once_a_session() {
    let w = World::new("pointer");
    let track = |dir: &str| {
        let file = format!("{dir}/feature.json");
        std::fs::create_dir_all(w.clone.join(dir)).unwrap();
        std::fs::write(w.clone.join(&file), "{}").unwrap();
        assert!(git(&w.clone, &["add", "-f", &file]).ok());
        file
    };
    let pointer = track(".tooling");
    let said = w.prompt("s", "");
    let opens = format!(
        "clone-sync: {pointer} is TRACKED again in {}",
        w.clone.display()
    );
    assert!(said.starts_with(&opens), "{said}");
    let fix = "git commit -m 'chore: untrack the active-feature pointer'";
    assert!(said.ends_with(fix), "{said}");
    assert!(w.prompt("s", "").is_empty());
    git(&w.clone, &["rm", "-q", "--cached", &pointer]);
    assert!(w.prompt("t", "").is_empty());
    // a `feature.json` at another path is no pointer
    track(".specify");
    assert!(w.prompt("u", "").is_empty());
}

#[test]
fn the_entry_passes_a_command_it_has_no_word_on() {
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Bash", "tool_input": {"command": "ls"}}),
    };
    assert!(decide(&e, &Session::from_input(&e.input)).is_empty());
}

// The list is a cache of the Makefile's test targets, not a roster to trust: a name no target bears would notice nothing.
#[test]
fn every_test_target_named_is_a_target_of_the_makefile() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../..");
    let makefile = karo_text::makefile::text(std::path::Path::new(root)).unwrap();
    let missing: Vec<&&str> = super::BEHIND_TEST_TARGETS
        .iter()
        .filter(|t| !makefile.lines().any(|l| l.starts_with(&format!("{t}:"))))
        .collect();
    let elsewhere = karo_project::testkit::elsewhere("targets");
    let its = |t: &&&&str| elsewhere.iter().any(|e| e == **t);
    assert!(missing.iter().all(|t| its(&t)), "{missing:?}");
}

// `own-make` is asked of the launcher by `bash`, not through its `#!/usr/bin/env bash` line, which costs time at every call: so a
// launcher with no shebang and no exec bit still answers an edit behind main - asked once.
#[test]
fn own_make_is_asked_by_bash_and_once_an_edit() {
    let w = World::new("own-make-bash");
    let asked = w.gitdir.join("own-make-asked");
    testkit::unlaunched(&w.tree.join(GATE));
    std::fs::write(
        w.tree.join(GATE),
        format!("echo x >> {}\n[ -f .making ]\n", asked.display()),
    )
    .unwrap();
    w.advance("b.txt", false);
    std::fs::write(w.clone.join(".making"), "").unwrap();
    let got = w.edit("s", "", &w.clone.join("a.txt"));
    assert!(told(&got, "but a make runs in it"), "{got:?}");
    assert_eq!(std::fs::read_to_string(&asked).unwrap(), "x\n");
}

// The stale-base check's two gate queries - `own-make` of the hook's tree's launcher, `lock held` of the clone's - run the binary there
// is and build none (`KARO_GATE_STALE_OK`, `KARO_GATE_NO_BUILD`): a stale gate rebuilt behind a held build slot would run the hook past
// its timeout.
// Asserts SYNC_IN_LOCK_BOUNDED.hook_builds_no_gate.
#[test]
fn an_edits_gate_queries_build_no_gate() {
    let w = World::new("gate-no-build");
    let asked = w.gitdir.join("gate-asked");
    let stub = format!(
        "echo \"$1 ${{KARO_GATE_STALE_OK:-}}${{KARO_GATE_NO_BUILD:-}}\" >> {}\nexit 1\n",
        asked.display()
    );
    for tree in [&w.tree, &w.clone] {
        stands(&tree.join(GATE));
        std::fs::write(tree.join(GATE), &stub).unwrap();
        testkit::unlaunched(&tree.join(GATE));
    }
    w.advance("b.txt", false);
    let _ = w.edit("s", "", &w.clone.join("a.txt"));
    assert_eq!(
        std::fs::read_to_string(&asked).unwrap(),
        "own-make 11\nlock 11\n"
    );
}

// The prompt prints each line the lane owes the coordinator past the read mark, once, and moves the mark, so a `make lane-wait` killed
// early loses nothing and a re-armed one does not print it again; a repository with no lane prints nothing and is left with no
// `karo-lane/`.
#[test]
fn an_unread_lane_line_is_printed_once_and_marked() {
    let w = World::new("lane-line");
    let lane = w.common.join("karo-lane");
    assert!(w.prompt("s", "").is_empty());
    assert!(!lane.exists());
    std::fs::create_dir_all(&lane).unwrap();
    std::fs::write(
        lane.join("lane.jsonl"),
        "{\"event\": \"batch\", \"batch\": \"461-1\"}\n{\"event\": \"owed\", \"batch\": \"461-1\", \"line\": \"lane: batch 461-1 landed\"}\n",
    )
    .unwrap();
    assert_eq!(w.prompt("s", ""), "lane: batch 461-1 landed");
    assert!(w.prompt("s", "").is_empty());
    assert!(lane.join("read-mark").is_file());
}

mod clones;
mod costs;
mod layout;

mod hold;
mod parked;
mod prompt;
mod unwind;

// A session the lane's runner started (its environment marker set) is no session of the tree: its prompt takes none of the lane's
// unread lines, which are the coordinator's to read.
#[test]
fn a_session_the_lane_s_runner_started_takes_no_lane_line_at_its_prompt() {
    let w = World::new("runner-agent");
    let lane = w.common.join("karo-lane");
    std::fs::create_dir_all(&lane).unwrap();
    let owed = json!({"utc": "2026-12-02T03:00:00Z", "event": "owed", "batch": "468-1", "line": "lane: for the coordinator"});
    std::fs::write(lane.join("lane.jsonl"), format!("{owed}\n")).unwrap();
    karo_text::env::set(karo_lane_facts::agent::ENV, "468-1");
    let said = w.prompt("s", "");
    karo_text::env::unset(karo_lane_facts::agent::ENV);
    assert!(said.is_empty(), "{said}");
    // nor does a child session (`claude -p --agent builder`), which carries no runner's marker
    let builder = karo_lane_facts::agent::testkit::hook(true);
    let child = w.prompt("s", "");
    drop(builder);
    assert!(child.is_empty(), "{child}");
    // 502 T36: the main session, whose hooks carry the same variable, is judged as ever
    let _main = karo_lane_facts::agent::testkit::hook(false);
    assert!(w.prompt("s", "").contains("lane: for the coordinator"));
}
