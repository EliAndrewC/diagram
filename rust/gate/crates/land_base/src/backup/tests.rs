// The backup push (461 T145), on a scratch repository with a bare origin: no push under the bound, one past it, none again until
// another bound's worth, a failing origin holding nothing, the entry cleared once main holds the branch.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use l7r_base::tempdir::TempDir;
use l7r_gate_core::ci::fixtures::{git, put};

use super::super::branches::{advance, Swap, STAGING};
use super::{
    after_swap, after_swap_with, cli, common, due, lasting, push, start_from, Pushed, LOCK,
    STAGE_BACKUP_COMMITS, STAGE_BACKUP_S, STATE,
};
use crate::testkit::repo;
use l7r_base::names::LANE_DIR;

// A clone with a bare `origin` holding its `main`, `origin/main` fetched, and `staging` at it.
fn with_origin(tag: &str) -> (TempDir, PathBuf, PathBuf) {
    let (dir, root) = repo(tag);
    let origin = dir.join("origin.git");
    git(
        &root,
        &["clone", "-q", "--bare", ".", &origin.to_string_lossy()],
    );
    git(
        &root,
        &["remote", "add", "origin", &origin.to_string_lossy()],
    );
    git(&root, &["fetch", "-q", "origin"]);
    let main = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", STAGING, &main]);
    // the develop branch layout (476 T82): the clone is the coordinator's tree the registry names
    crate::testkit::coordinator(&root);
    (dir, root, origin)
}

// `n` commits on the clone's `main`, `staging` moved to the last by the swap: its tip.
fn ahead(root: &Path, n: usize) -> String {
    let old = git(root, &["rev-parse", STAGING]);
    for i in 0..n {
        put(root, "rust/lib.rs", &format!("// {old} {i}\nfn a() {{}}\n"));
        git(root, &["commit", "-qam", &format!("c{i}")]);
    }
    let new = git(root, &["rev-parse", "HEAD"]);
    assert_eq!(advance(root, STAGING, &new, &old), Ok(Swap::Moved));
    new
}

// A tried push's commit and whether origin took it; anything else as its debug text.
fn tried(got: Result<Pushed, String>) -> (String, bool) {
    match got {
        Ok(Pushed::Tried {
            commit,
            ok,
            seconds,
        }) if seconds >= 0.0 => (commit, ok),
        other => (format!("{other:?}"), false),
    }
}

#[test]
fn a_run_that_tried_no_push_is_told_apart() {
    assert_eq!(tried(Ok(Pushed::Busy)), ("Ok(Busy)".to_owned(), false));
}

fn now_s() -> u64 {
    super::unix_now()
}

fn origin_has(origin: &Path) -> Option<String> {
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(origin)
        .args(["rev-parse", "-q", "--verify", "refs/heads/staging"])
        .output()
        .unwrap();
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

fn log_lines(root: &Path) -> Vec<serde_json::Value> {
    let c = common(root).unwrap();
    l7r_lane::lane_log::lines_of(&l7r_lane::lane_log::write::path(&c))
        .into_iter()
        .filter(|l| l["event"] == "backup-push")
        .collect()
}

#[test]
fn no_push_under_the_bound_one_past_it_and_none_again_until_another_bound_s_worth() {
    let (_dir, root, origin) = with_origin("backup-time");
    let t = now_s();
    // main holds staging: nothing to back up
    assert_eq!(due(&root, "staging", t + 10 * STAGE_BACKUP_S), Ok(None));
    let tip = ahead(&root, 1);
    assert_eq!(due(&root, STAGING, t + 10), Ok(None), "under the bound");
    assert_eq!(push(&root, "staging", t + 10, "u0"), Ok(Pushed::NotDue));
    assert_eq!(origin_has(&origin), None);
    let late = t + STAGE_BACKUP_S + 10;
    assert_eq!(due(&root, "staging", late), Ok(Some(tip.clone())));
    assert_eq!(
        tried(push(&root, "staging", late, "u1")),
        (tip.clone(), true)
    );
    assert_eq!(origin_has(&origin), Some(tip.clone()));
    let lines = log_lines(&root);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert_eq!(lines[0]["ok"], true);
    assert_eq!(lines[0]["branch"], "staging");
    assert!(lines[0]["seconds"].is_number());
    // pushed: none again while the bound since the push has not passed, a commit added or not
    let two = ahead(&root, 1);
    assert_eq!(due(&root, "staging", late + 60), Ok(None));
    assert_eq!(push(&root, "staging", late + 60, "u2"), Ok(Pushed::NotDue));
    let again = late + STAGE_BACKUP_S;
    assert_eq!(due(&root, "staging", again), Ok(Some(two.clone())));
    assert!(matches!(
        push(&root, "staging", again, "u3"),
        Ok(Pushed::Tried { ok: true, .. })
    ));
    // fast-forward: origin's copy moved on, never forced
    assert_eq!(origin_has(&origin), Some(two));
    assert_eq!(log_lines(&root).len(), 2);
}

#[test]
fn the_count_bound_fires_first_in_a_burst_and_counts_from_the_kept_push() {
    let (_dir, root, _origin) = with_origin("backup-count");
    let t = now_s();
    ahead(&root, STAGE_BACKUP_COMMITS);
    // exactly the bound is under it
    assert_eq!(due(&root, "staging", t), Ok(None));
    let tip = ahead(&root, 1);
    assert_eq!(due(&root, "staging", t), Ok(Some(tip)));
    assert!(matches!(
        push(&root, "staging", t, "u"),
        Ok(Pushed::Tried { ok: true, .. })
    ));
    ahead(&root, STAGE_BACKUP_COMMITS);
    assert_eq!(due(&root, "staging", t + 1), Ok(None));
    let more = ahead(&root, 1);
    assert_eq!(due(&root, "staging", t + 1), Ok(Some(more)));
    // a kept commit git does not know counts the whole range
    let c = common(&root).unwrap();
    let file = c.join(LANE_DIR).join(STATE);
    std::fs::write(
        &file,
        format!(
            "{{\"staging\":{{\"at\":{t},\"commit\":\"{}\"}}}}",
            "f".repeat(40)
        ),
    )
    .unwrap();
    assert!(due(&root, "staging", t + 1).unwrap().is_some());
}

#[test]
fn a_failing_origin_writes_one_line_holds_nothing_and_is_that_bound_s_push() {
    let (_dir, root, origin) = with_origin("backup-fail");
    let hook = origin.join("hooks/pre-receive");
    l7r_gate_core::write_executable(
        &hook,
        "#!/bin/sh\necho 'backups refused here' >&2\nexit 1\n",
    );
    let t = now_s();
    let tip = ahead(&root, 1);
    let late = t + STAGE_BACKUP_S + 5;
    assert_eq!(
        tried(push(&root, "staging", late, "u")),
        (tip.clone(), false)
    );
    assert_eq!(origin_has(&origin), None);
    let lines = log_lines(&root);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0]["ok"], false);
    let last = lines[0]["last"].as_str().unwrap_or_default().to_owned();
    // the line that names the cause, not git's last "failed to push" (497 T27)
    assert!(last.starts_with("! [remote rejected]"), "{last}");
    assert!(last.contains("pre-receive hook declined"), "{last}");
    // that bound's push: no retry until another bound's worth
    assert_eq!(push(&root, "staging", late + 60, "u"), Ok(Pushed::NotDue));
    assert_eq!(log_lines(&root).len(), 1);
    // and it holds no swap: staging still moves
    let next = ahead(&root, 1);
    assert_ne!(next, tip);
}

#[test]
fn the_entry_is_cleared_once_main_holds_the_branch() {
    let (_dir, root, _origin) = with_origin("backup-clear");
    let t = now_s() + STAGE_BACKUP_S + 5;
    ahead(&root, 1);
    assert!(matches!(
        push(&root, "staging", t, "u"),
        Ok(Pushed::Tried { ok: true, .. })
    ));
    let file = common(&root).unwrap().join(LANE_DIR).join(STATE);
    assert!(std::fs::read_to_string(&file).unwrap().contains("staging"));
    git(&root, &["push", "-q", "origin", "main"]);
    git(&root, &["fetch", "-q", "origin"]);
    assert_eq!(due(&root, "staging", t), Ok(None));
    assert!(!std::fs::read_to_string(&file).unwrap().contains("staging"));
    // under a held lock the entry stays for a later swap to clear
    ahead(&root, 1);
    assert!(matches!(
        push(&root, "staging", t + 2 * STAGE_BACKUP_S, "u"),
        Ok(Pushed::Tried { .. })
    ));
    git(&root, &["push", "-q", "origin", "main"]);
    git(&root, &["fetch", "-q", "origin"]);
    let held = held_lock(&root);
    assert_eq!(due(&root, "staging", t), Ok(None));
    assert!(std::fs::read_to_string(&file).unwrap().contains("staging"));
    drop(held);
}

// The lock of `root`'s clone, taken without waiting.
fn held_lock(root: &Path) -> std::fs::File {
    l7r_base::tool::flock_within(&common(root).unwrap().join(LANE_DIR).join(LOCK), 0.0)
        .unwrap()
        .unwrap()
}

// A clone whose staging was pushed, then main pushed and fetched, so main holds it: the push's time and the state file.
fn pushed_then_held_by_main(tag: &str) -> (TempDir, PathBuf, u64, PathBuf) {
    let (dir, root, _origin) = with_origin(tag);
    let t = now_s() + STAGE_BACKUP_S + 5;
    ahead(&root, 1);
    assert!(matches!(
        push(&root, "staging", t, "u"),
        Ok(Pushed::Tried { ok: true, .. })
    ));
    git(&root, &["push", "-q", "origin", "main"]);
    git(&root, &["fetch", "-q", "origin"]);
    let file = common(&root).unwrap().join(LANE_DIR).join(STATE);
    assert!(std::fs::read_to_string(&file).unwrap().contains("staging"));
    (dir, root, t, file)
}

// 477 T403: the flake of the test above (1 of 703 under load, 2026-12-12) - the cleanup took the lock with no wait, and a copy of
// the push's freed lock that a fork from another test thread holds until its exec read as held, so the entry stayed. A lock free a
// moment after the call is waited for, as the push's own is (464 T22).
#[test]
fn a_cleanup_lock_held_a_moment_past_the_call_is_waited_for_and_the_entry_cleared() {
    let (_dir, root, t, file) = pushed_then_held_by_main("backup-clear-moment");
    let held = held_lock(&root);
    // the lock's open file in a child a moment, as a forked child holds it until its exec
    let mut child = std::process::Command::new("sleep")
        .arg("0.3")
        .stdin(held.try_clone().unwrap())
        .spawn()
        .unwrap();
    drop(held);
    assert_eq!(due(&root, "staging", t), Ok(None));
    assert!(!std::fs::read_to_string(&file).unwrap().contains("staging"));
    child.wait().unwrap();
}

// 477 T403: the child asks [`due`] holding the lock, so a cleanup that took it again read the child's own hold as another's and
// never cleared: under its own lock the entry is cleared.
#[test]
fn the_child_clears_the_entry_under_its_own_lock() {
    let (_dir, root, t, file) = pushed_then_held_by_main("backup-clear-own");
    // a child that waited on its own hold would time out and leave the entry: no timing asked, which load would make a flake
    assert_eq!(
        push(&root, "staging", t + 2 * STAGE_BACKUP_S, "u"),
        Ok(Pushed::NotDue)
    );
    assert!(!std::fs::read_to_string(&file).unwrap().contains("staging"));
}

#[test]
fn a_second_child_that_finds_the_lock_held_exits() {
    let (_dir, root, _origin) = with_origin("backup-busy");
    ahead(&root, 1);
    let c = common(&root).unwrap();
    let held = l7r_base::tool::flock_within(&c.join(LANE_DIR).join(LOCK), 0.0)
        .unwrap()
        .unwrap();
    assert_eq!(
        push(&root, "staging", now_s() + 2 * STAGE_BACKUP_S, "u"),
        Ok(Pushed::Busy)
    );
    let r = cli(&["staging".to_owned()], &root);
    assert!(r.stdout.contains("holds the lock"), "{}", r.stdout);
    drop(held);
}

// 464 T22: the correctness tier's check-40 (2026-11-29, load average 50 on 22 cores) read `Busy` on this scratch repository's own
// lock, which nothing else names: a process forked by another test thread holds a copy of the lock's file until its exec, and a
// `flock` child that could not be started reads as held. A lock free a moment after the call is waited for, never read as busy.
#[test]
fn a_lock_held_a_moment_past_the_call_is_waited_for_not_read_as_busy() {
    let (_dir, root, _origin) = with_origin("backup-moment");
    let tip = ahead(&root, 1);
    let c = common(&root).unwrap();
    let held = l7r_base::tool::flock_within(&c.join(LANE_DIR).join(LOCK), 0.0)
        .unwrap()
        .unwrap();
    // the lock's open file in a child a moment, as a forked child holds it until its exec
    let mut child = std::process::Command::new("sleep")
        .arg("0.3")
        .stdin(held.try_clone().unwrap())
        .spawn()
        .unwrap();
    drop(held);
    assert_eq!(
        tried(push(&root, "staging", now_s() + 2 * STAGE_BACKUP_S, "u")),
        (tip, true)
    );
    child.wait().unwrap();
}

#[test]
fn a_lock_file_that_cannot_be_opened_is_an_error_not_busy() {
    let (_dir, root, _origin) = with_origin("backup-nolock");
    ahead(&root, 1);
    let c = common(&root).unwrap();
    std::fs::write(
        c.join(LANE_DIR),
        "a file where the lane's directory stands\n",
    )
    .unwrap();
    let got = push(&root, "staging", now_s() + 2 * STAGE_BACKUP_S, "u");
    assert!(got.as_ref().is_err_and(|e| e.contains(LOCK)), "{got:?}");
}

// 464 T30: the cleanup's lock folded a lock that could not be taken (its file unopenable, its `flock` child never started) into
// "another holds it", so the entry stayed with nothing said; it is the error, the entry left for a later swap.
#[test]
fn a_cleanup_lock_that_cannot_be_taken_is_an_error_not_held() {
    let (_dir, root, _origin) = with_origin("backup-cleanup-nolock");
    let t = now_s() + STAGE_BACKUP_S + 5;
    ahead(&root, 1);
    assert!(matches!(
        push(&root, "staging", t, "u"),
        Ok(Pushed::Tried { ok: true, .. })
    ));
    git(&root, &["push", "-q", "origin", "main"]);
    git(&root, &["fetch", "-q", "origin"]);
    let c = common(&root).unwrap();
    // a directory where the lock's file stands: the file cannot be opened
    std::fs::remove_file(c.join(LANE_DIR).join(LOCK)).unwrap();
    std::fs::create_dir(c.join(LANE_DIR).join(LOCK)).unwrap();
    let got = due(&root, "staging", t);
    assert!(got.as_ref().is_err_and(|e| e.contains(LOCK)), "{got:?}");
    let state = std::fs::read_to_string(c.join(LANE_DIR).join(STATE)).unwrap();
    assert!(state.contains("staging"), "{state}");
}

#[test]
fn the_swap_starts_the_child_only_past_the_bound_and_only_as_l7r_gate() {
    let (dir, root, _origin) = with_origin("backup-swap");
    let started = RefCell::new(Vec::new());
    let start = |_: &Path, b: &str| started.borrow_mut().push(b.to_owned());
    ahead(&root, 1);
    let t = now_s();
    assert_eq!(after_swap_with(&root, STAGING, t, &start), None);
    assert!(started.borrow().is_empty());
    assert!(after_swap_with(&root, STAGING, t + STAGE_BACKUP_S, &start).is_some());
    assert_eq!(*started.borrow(), ["staging"]);
    // the live form from a test binary starts nothing
    after_swap(&root, STAGING);
    // a stand-in l7r-gate is started detached with the branch
    let bin = dir.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let mark = dir.join("started");
    let exe = bin.join("l7r-gate");
    l7r_gate_core::write_executable(
        &exe,
        &format!("#!/bin/sh\necho \"$@ $(pwd -P)\" > {}\n", mark.display()),
    );
    assert!(!start_from(&bin.join("other"), &exe, &root, "staging"));
    // started from a scratch tree a filing removes at its end (499 T60): the child runs in the clone's main tree
    let scratch = dir.join("scratch");
    git(
        &root,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &scratch.to_string_lossy(),
        ],
    );
    // the lane program's swap starts it too, by the program that answers the verb (502 T64)
    assert!(start_from(
        &bin.join("l7r-gate-lane"),
        &exe,
        &scratch,
        "develop"
    ));
    // slept first, so each line of the wait runs however soon the detached start writes its mark
    let _ = (0..250).any(|_| {
        std::thread::sleep(std::time::Duration::from_millis(20));
        std::fs::read_to_string(&mark).is_ok_and(|t| t.contains("develop"))
    });
    let main = std::fs::canonicalize(&root).unwrap();
    assert_eq!(
        std::fs::read_to_string(&mark).unwrap().trim(),
        format!("backup-push develop {}", main.display())
    );
}

#[test]
fn a_tree_git_cannot_list_runs_the_child_in_itself() {
    let dir = TempDir::new("backup-lasting");
    assert_eq!(lasting(dir.path()), dir.path());
}

#[test]
fn the_command_line_takes_one_branch_of_the_two() {
    let (dir, root, _origin) = with_origin("backup-cli");
    assert_eq!(cli(&[], &root).code, 2);
    assert_eq!(cli(&["main".to_owned()], &root).code, 2);
    let r = cli(&["develop".to_owned()], &root);
    assert_eq!(r.code, 0);
    assert!(r.stdout.contains("under the bound"), "{}", r.stdout);
    // the live clock: a branch 21 commits ahead is pushed at once
    ahead(&root, STAGE_BACKUP_COMMITS + 1);
    let r = cli(&["staging".to_owned()], &root);
    assert!(r.stdout.contains(" pushed in "), "{}", r.stdout);
    let gone = dir.join("nowhere");
    std::fs::create_dir_all(&gone).unwrap();
    assert_eq!(cli(&["staging".to_owned()], &gone).code, 2);
}

#[test]
fn a_state_file_that_cannot_be_written_is_an_error() {
    let (_dir, root, _origin) = with_origin("backup-nostate");
    ahead(&root, 1);
    let c = common(&root).unwrap();
    std::fs::create_dir_all(c.join(LANE_DIR).join(STATE)).unwrap();
    let got = push(&root, "staging", now_s() + 2 * STAGE_BACKUP_S, "u");
    let named = got
        .as_ref()
        .is_err_and(|e| e.starts_with("backup-push: ") && e.contains(STATE));
    assert!(named, "{got:?}");
}

#[test]
fn a_branch_whose_history_git_cannot_read_is_never_due() {
    // staging names a commit whose parent no object holds: the log of what main lacks fails, and no push is due
    let (_dir, root, _origin) = with_origin("backup-unreadable");
    let tree = git(&root, &["rev-parse", "HEAD^{tree}"]);
    let body = format!(
        "tree {tree}\nparent {}\nauthor A <a@b> 0 +0000\ncommitter A <a@b> 0 +0000\n\nno parent\n",
        "1".repeat(40)
    );
    let mut child = std::process::Command::new("git")
        .arg("-C")
        .arg(&root)
        .args([
            "hash-object",
            "-t",
            "commit",
            "-w",
            "--literally",
            "--stdin",
        ])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    std::io::Write::write_all(&mut child.stdin.take().unwrap(), body.as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    let odd = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    git(&root, &["update-ref", STAGING, &odd]);
    assert_eq!(
        due(&root, "staging", now_s() + 2 * STAGE_BACKUP_S),
        Ok(None)
    );
}

// An https `origin` nothing listens on (port 9, discard: refused at once, no DNS, no network).
fn https_origin(root: &Path) {
    git(
        root,
        &[
            "remote",
            "set-url",
            "origin",
            "https://127.0.0.1:9/fixture/backup.git",
        ],
    );
}

fn no_token(_: &Path) -> String {
    String::new()
}

#[test]
fn an_https_origin_with_no_credential_is_not_pushed_and_the_line_says_so() {
    let (_dir, root, _origin) = with_origin("backup-nocred");
    https_origin(&root);
    let t = now_s();
    let tip = ahead(&root, 1);
    let late = t + STAGE_BACKUP_S + 5;
    let got = super::push_with(&root, "staging", late, "u", &no_token);
    assert_eq!(got, Ok(Pushed::NoCredential { commit: tip }));
    let lines = log_lines(&root);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0]["ok"], false);
    let last = lines[0]["last"].as_str().unwrap_or_default().to_owned();
    assert!(last.contains("no GitHub credential"), "{last}");
    assert!(last.contains("codebuild_pat"), "{last}");
    // that bound's push, as a failed one: none again until another bound's worth
    assert_eq!(
        super::push_with(&root, "staging", late + 60, "u", &no_token),
        Ok(Pushed::NotDue)
    );
}

#[test]
fn an_https_origin_with_the_token_or_a_credential_file_is_pushed() {
    for (tag, token, file) in [
        ("backup-token", "dummy-token", false),
        ("backup-credfile", "", true),
    ] {
        let (_dir, root, _origin) = with_origin(tag);
        https_origin(&root);
        if file {
            put(
                &common(&root).unwrap(),
                "github-credentials",
                "https://x-access-token:dummy@github.com\n",
            );
        }
        let t = now_s();
        let tip = ahead(&root, 1);
        let late = t + STAGE_BACKUP_S + 5;
        let got = super::push_with(&root, "staging", late, "u", &|_: &Path| token.to_owned());
        // tried (nothing listens there): never the missing credential, never the terminal's username prompt
        assert_eq!(tried(got), (tip, false), "{tag}");
        let last = log_lines(&root)[0]["last"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        assert!(!last.contains("credential") && !last.contains("Username"));
    }
}

#[test]
fn the_push_s_environment_hands_the_token_to_git_askpass_never_a_prompt() {
    let root = Path::new("/t");
    let env = super::push_env(root, "dummy-token");
    let get = |k: &str| env.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone());
    assert_eq!(get("GITHUB_TOKEN").as_deref(), Some("dummy-token"));
    assert_eq!(
        get("GIT_ASKPASS").as_deref(),
        Some("/t/scripts/git-askpass-token.sh")
    );
    assert_eq!(get("GIT_TERMINAL_PROMPT").as_deref(), Some("0"));
    // no token: no askpass, still no prompt
    let none = super::push_env(root, "");
    assert!(none
        .iter()
        .all(|(k, _)| k != "GIT_ASKPASS" && k != "GITHUB_TOKEN"));
    assert!(none
        .iter()
        .any(|(k, v)| k == "GIT_TERMINAL_PROMPT" && v == "0"));
}

#[test]
fn the_command_line_says_a_push_not_tried_for_want_of_a_credential() {
    let r = super::said(
        "staging",
        Ok(Pushed::NoCredential {
            commit: "0123456789abcdef".to_owned(),
        }),
    );
    assert_eq!(r.code, 0);
    assert!(
        r.stdout.contains("NOT pushed: no GitHub credential"),
        "{}",
        r.stdout
    );
    // the real reader runs on a tree with no secrets of its own; its answer (perhaps the host's) is never shown
    let (_dir, root, _origin) = with_origin("backup-token-read");
    let _ = super::github_token(&root).len();
}

#[test]
fn a_git_that_does_not_start_is_said() {
    assert_eq!(
        super::spawn_failed(std::io::Error::other("gone")),
        "git: gone"
    );
}

#[test]
fn an_origin_that_refuses_a_non_fast_forward_is_logged_with_the_rejected_line() {
    let (_dir, root, origin) = with_origin("backup-nonff");
    // origin's staging moved where the clone's never goes: a commit of a side branch
    git(&root, &["checkout", "-q", "-b", "side"]);
    put(&root, "side.txt", "side\n");
    git(&root, &["add", "side.txt"]);
    git(&root, &["commit", "-q", "-m", "side"]);
    git(&root, &["push", "-q", "origin", "side:refs/heads/staging"]);
    git(&root, &["checkout", "-q", "main"]);
    let t = now_s();
    let tip = ahead(&root, 1);
    let late = t + STAGE_BACKUP_S + 5;
    assert_eq!(tried(push(&root, "staging", late, "u")), (tip, false));
    assert_ne!(origin_has(&origin), None);
    let last = log_lines(&root)[0]["last"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    assert!(last.starts_with("! [rejected]"), "{last}");
    assert!(!last.contains("failed to push"), "{last}");
}

#[test]
fn the_cause_line_is_the_rejected_then_fatal_then_remote_then_the_last() {
    let failed = "error: failed to push some refs to 'https://github.com/o/r'";
    let rejected = format!(
        "To https://github.com/o/r\n ! [rejected]        a -> staging (fetch first)\n{failed}\nhint: Updates were rejected\n"
    );
    assert_eq!(
        super::cause_line(&rejected, ""),
        "! [rejected]        a -> staging (fetch first)"
    );
    let remote = format!(
        "remote:\nremote: error: GH006: Protected branch update failed\n ! [remote rejected] a -> staging (protected branch hook declined)\n{failed}"
    );
    assert_eq!(
        super::cause_line(&remote, ""),
        "! [remote rejected] a -> staging (protected branch hook declined)"
    );
    let fatal = format!("remote: busy\nfatal: unable to access 'https://github.com/o/r/': Could not resolve host\n{failed}");
    assert!(super::cause_line(&fatal, "").starts_with("fatal: unable to access"));
    // an empty `remote:` is passed over for one with words
    assert_eq!(
        super::cause_line(&format!("remote:   \nremote: try later\n{failed}"), ""),
        "remote: try later"
    );
    assert_eq!(super::cause_line(&format!("\n{failed}\n\n"), ""), failed);
    assert_eq!(super::cause_line("", ""), "");
}

#[test]
fn the_cause_line_carries_no_credential() {
    let out = "fatal: unable to access 'https://x-access-token:s3cret@github.com/o/r/': The requested URL returned error: 403";
    let line = super::cause_line(out, "");
    assert_eq!(
        line,
        "fatal: unable to access 'https://***@github.com/o/r/': The requested URL returned error: 403"
    );
    // the push's token masked wherever it stands; a URL with no user left as it is
    assert_eq!(
        super::cause_line(
            "remote: bad token tok123 for https://github.com/o/r",
            "tok123"
        ),
        "remote: bad token *** for https://github.com/o/r"
    );
    assert_eq!(
        super::cause_line("fatal: https://u:p@h:1/a https://v@w", ""),
        "fatal: https://***@h:1/a https://***@w"
    );
}
