// The conditional waiter's conditions: each form parsed and read against a repository built here, its common directory the `.git`
// of a fresh `git init`, its `develop` and `origin/main` refs set by hand, the pool's and lane's logs written.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::json;

use super::{holds, knobs, parse, row_holds, run, wait, Cond, Ended, MAIN};
use karo_os::tempdir::TempDir;

// `git -C <repo> <args>`'s trimmed stdout, the repository held in memory (`testkit::git`).
fn git(repo: &Path, args: &[&str]) -> String {
    if args.first() == Some(&"init") {
        assert!(karo_os::testkit::git::run(&repo.to_string_lossy(), args).ok());
        return String::new();
    }
    let out = karo_os::spawn::output(Command::new("git").arg("-C").arg(repo).args(args)).unwrap();
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

// A commit on HEAD that writes `files` (path, text), its sha.
fn commit(repo: &Path, files: &[(&str, &str)], subject: &str) -> String {
    for (path, text) in files {
        let at = repo.join(path);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
        git(repo, &["add", path]);
    }
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    git(
        repo,
        &[
            &who[..],
            &["commit", "-q", "--allow-empty", "-m", subject][..],
        ]
        .concat(),
    );
    git(repo, &["rev-parse", "HEAD"])
}

// A fresh repository: its tree and its common directory.
fn repo(t: &TempDir) -> (PathBuf, PathBuf) {
    git(t.path(), &["init", "-q"]);
    (t.path().to_path_buf(), t.path().join(".git"))
}

fn set(repo: &Path, name: &str, sha: &str) {
    git(repo, &["update-ref", name, sha]);
}

fn tasks(feature: &str, ids: &[&str]) -> Vec<String> {
    let _ = feature;
    ids.iter().map(|s| (*s).to_owned()).collect()
}

fn done_line(commit: &str, detail: &str) -> String {
    json!({"event": "done", "handed_in": true, "detail": detail, "commit": commit, "utc": "2026-12-12T01:00:00Z"}).to_string() + "\n"
}

fn lane(common: &Path, lines: &[serde_json::Value]) {
    let dir = karo_text::names::lane_dir(common);
    std::fs::create_dir_all(&dir).unwrap();
    let text: String = lines.iter().map(|l| l.to_string() + "\n").collect();
    std::fs::write(dir.join(karo_text::names::LANE_LOG), text).unwrap();
}

// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn a_hand_in_lands_by_main_holding_it_or_a_landed_line_listing_it() {
    let t = TempDir::new("wait-for-landed");
    let (tree, common) = repo(&t);
    let base = commit(&tree, &[], "base");
    let a = commit(&tree, &[], "477 T397: a");
    let b = commit(&tree, &[], "477 T398: b");
    set(&tree, "refs/remotes/origin/main", &base);
    let pool = done_line(&a, "477 T397") + &done_line(&b, "477 T398");
    std::fs::write(common.join(karo_text::names::POOL_LOG), pool).unwrap();
    let both = parse("landed:477 T397 T398").unwrap().unwrap();
    let one = parse("landed:477 T397").unwrap().unwrap();
    let none = parse("landed:477 T1").unwrap().unwrap();
    assert_eq!(holds(&common, &one).unwrap(), None);
    // main holds a, not b
    set(&tree, "refs/remotes/origin/main", &a);
    let said = holds(&common, &one).unwrap().unwrap();
    assert_eq!(said, format!("landed on {MAIN}: 477 T397 ({})", &a[..10]));
    assert_eq!(holds(&common, &both).unwrap(), None);
    assert_eq!(holds(&common, &none).unwrap(), None);
    // b listed by a landed line (a cherry-pick main holds under another sha)
    lane(
        &common,
        &[json!({"event": "landed", "batch": "lane-9", "landed": [b.clone()], "ejected": []})],
    );
    assert!(holds(&common, &both).unwrap().is_some());
    // a hand-in naming a commit git does not know cannot be read
    let ghost = "0123456789abcdef0123456789abcdef01234567";
    std::fs::write(
        common.join(karo_text::names::POOL_LOG),
        done_line(ghost, "477 T5"),
    )
    .unwrap();
    assert!(holds(&common, &parse("landed:477 T5").unwrap().unwrap()).is_err());
}

// An ejected hand-in stays in main's ancestry beside its revert, so by ancestry alone a task ejected and not yet repaired would
// read as landed; its repair's hand-in landing answers it.
// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn an_ejected_hand_in_main_holds_has_not_landed_until_its_repair_does() {
    let t = TempDir::new("wait-for-ejected");
    let (tree, common) = repo(&t);
    let a = commit(&tree, &[], "490 T51: a");
    let b = commit(&tree, &[], "490 T51: its repair");
    set(&tree, "refs/remotes/origin/main", &a);
    let pool = done_line(&a, "490 T51") + &done_line(&b, "490 T51");
    std::fs::write(common.join(karo_text::names::POOL_LOG), pool).unwrap();
    lane(&common, &[json!({"event": "eject", "change": a.clone()})]);
    let cond = parse("landed:490 T51").unwrap().unwrap();
    assert_eq!(holds(&common, &cond).unwrap(), None);
    set(&tree, "refs/remotes/origin/main", &b);
    let said = holds(&common, &cond).unwrap().unwrap();
    assert!(said.contains(&b[..10]), "{said}");
}

// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn a_ref_holds_at_or_past_its_commit_and_a_batch_by_its_landed_line() {
    let t = TempDir::new("wait-for-ref");
    let (tree, common) = repo(&t);
    let a = commit(&tree, &[], "a");
    let b = commit(&tree, &[], "b");
    set(&tree, "refs/heads/develop", &a);
    let cond = Cond::Ref {
        name: "develop".into(),
        commit: b[..10].to_owned(),
    };
    assert_eq!(holds(&common, &cond).unwrap(), None);
    set(&tree, "refs/heads/develop", &b);
    assert_eq!(
        holds(&common, &cond).unwrap().unwrap(),
        format!("develop is at {}, at or past {}", &b[..10], &b[..10])
    );
    let unknown = Cond::Ref {
        name: "nowhere".into(),
        commit: b.clone(),
    };
    assert!(holds(&common, &unknown)
        .unwrap_err()
        .contains("git cannot say whether nowhere holds"));
    let batch = parse("batch:lane-7").unwrap().unwrap();
    assert_eq!(holds(&common, &batch).unwrap(), None);
    lane(
        &common,
        &[
            json!({"event": "owed", "batch": "lane-7", "line": "landed"}),
            json!({"event": "landed", "batch": "lane-7", "utc": "2026-12-12T14:04:46Z", "landed": ["x", "y"], "ejected": ["z"]}),
        ],
    );
    assert_eq!(
        holds(&common, &batch).unwrap().unwrap(),
        "batch lane-7 landed at 2026-12-12T14:04:46Z (2 landed, 1 ejected)"
    );
}

// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn an_owed_row_holds_only_by_a_condition_that_holds() {
    let t = TempDir::new("wait-for-row");
    let (tree, common) = repo(&t);
    let a = commit(&tree, &[], "a");
    set(&tree, "refs/heads/develop", &a);
    let row = |when: &str| json!({"when": when, "state": "open"});
    assert!(row_holds(&common, &row(&format!("ref:develop {a}"))).is_some());
    for nothing in [
        "2026-12-01",
        "when it lands",
        "ref:develop",
        "ref:nowhere 1234567",
    ] {
        assert_eq!(row_holds(&common, &row(nothing)), None, "{nothing}");
    }
}

// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn the_wait_ends_at_once_on_a_holding_condition_at_its_event_or_at_its_ceiling() {
    let t = TempDir::new("wait-for-wait");
    let (tree, common) = repo(&t);
    let a = commit(&tree, &[], "a");
    let b = commit(&tree, &[], "b");
    set(&tree, "refs/heads/develop", &b);
    let cond = Cond::Ref {
        name: "develop".into(),
        commit: b.clone(),
    };
    let clock = Cell::new(1000u64);
    let slept = Cell::new(0u32);
    let now = || clock.get();
    let tick = |s: u64| {
        clock.set(clock.get() + s);
        slept.set(slept.get() + 1);
        if slept.get() == 3 {
            set(&tree, "refs/heads/develop", &b);
        }
    };
    // already holding: at once, no sleep
    let ended = wait(&common, &cond, (15, 60), &now, &tick);
    let at_once = matches!(ended, Ended::Holds { at_once: true, .. });
    assert!(at_once, "{ended:?}");
    assert_eq!(slept.get(), 0);
    // not yet: it comes on the third reading after the start
    set(&tree, "refs/heads/develop", &a);
    let ended = wait(&common, &cond, (15, 0), &now, &tick);
    let later = matches!(ended, Ended::Holds { at_once: false, .. });
    assert!(later, "{ended:?}");
    assert_eq!(slept.get(), 3);
    // never: the ceiling ends it; a zero poll still sleeps a second
    set(&tree, "refs/heads/develop", &a);
    let start = clock.get();
    let ended = wait(&common, &cond, (0, 5), &now, &|s| {
        clock.set(clock.get() + s);
    });
    assert_eq!(ended, Ended::Ceiling(5));
    assert_eq!(clock.get() - start, 5);
    // unreadable at its start
    let unknown = Cond::Ref {
        name: "nowhere".into(),
        commit: b.clone(),
    };
    slept.set(0);
    assert!(matches!(
        wait(&common, &unknown, (1, 1), &now, &tick),
        Ended::Unreadable(_)
    ));
    assert_eq!(slept.get(), 0);
    // a git that cannot start reads as no exit code, its error said
    let (code, out, err) = run("/nonexistent/karo-git", &common, &["--version"]);
    assert_eq!((code, out.as_str()), (None, ""));
    assert!(!err.is_empty());
}

// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn the_knobs_default_and_are_overridden() {
    assert_eq!(knobs(), (super::POLL_S, super::CEILING_S));
    karo_text::env::set("KARO_WAIT_FOR_POLL_S", "2");
    karo_text::env::set("KARO_WAIT_FOR_CEILING_S", "0");
    assert_eq!(knobs(), (2, 0));
}

// Every form [`karo_lane_facts::wait_cond::FORMS`] names parses as it is printed, `ref:<ref> <commit>` with a ref that holds a slash
// (`refs/heads/develop`, `origin/main`) and a short or a full sha among them, and a slashed ref holds against its repository.
// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn every_form_the_refusal_names_parses_a_slashed_ref_and_a_short_or_full_sha_among_them() {
    let t = TempDir::new("wait-for-forms");
    let (tree, common) = repo(&t);
    let a = commit(&tree, &[], "a");
    set(&tree, "refs/heads/develop", &a);
    set(&tree, "refs/remotes/origin/main", &a);
    let short = &a[..10];
    let words: Vec<&str> = karo_lane_facts::wait_cond::FORMS
        .split(", ")
        .map(|form| form.split(':').next().unwrap())
        .collect();
    assert_eq!(words, ["on-develop", "landed", "ref", "batch"]);
    for word in words {
        let concrete = match word {
            "on-develop" | "landed" => vec![format!("{word}:483 T38,T39")],
            "ref" => vec![
                format!("ref:develop {short}"),
                format!("ref:refs/heads/develop {short}"),
                format!("ref:refs/heads/develop {a}"),
                format!("ref:{MAIN} {a}"),
            ],
            _ => vec!["batch:lane-423".to_owned()],
        };
        for text in concrete {
            let cond = parse(&text).unwrap().expect(&text);
            assert_eq!(cond.to_string(), text);
            if word == "ref" {
                assert!(holds(&common, &cond).unwrap().is_some(), "{text}");
            }
        }
    }
}

// The owed list's prompt asks each open item's condition in turn; its `landed:` items read the pool's and the lane's logs once
// between them while neither file moves, and again once one does.
// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn landed_conditions_read_each_log_once_while_it_stands() {
    let t = TempDir::new("wait-for-read-once");
    let (tree, common) = repo(&t);
    let a = commit(&tree, &[], "477 T397: a");
    let b = commit(&tree, &[], "477 T398: b");
    set(&tree, "refs/remotes/origin/main", &b);
    let pool_log = common.join(karo_text::names::POOL_LOG);
    std::fs::write(&pool_log, done_line(&a, "477 T397")).unwrap();
    lane(&common, &[json!({"event": "eject", "change": "0000"})]);
    let lane_log = karo_text::names::lane_dir(&common).join(karo_text::names::LANE_LOG);
    let parses =
        || crate::lane_log::PARSED.with_borrow(|p| p.iter().filter(|f| **f == lane_log).count());
    let hand_ins = || super::POOL.with_borrow(|held| std::rc::Rc::clone(&held[0].made));
    let one = parse("landed:477 T397").unwrap().unwrap();
    let other = parse("landed:477 T398").unwrap().unwrap();
    assert!(holds(&common, &one).unwrap().is_some());
    let first = hand_ins();
    assert_eq!(holds(&common, &other).unwrap(), None);
    assert!(holds(&common, &parse("batch:lane-1").unwrap().unwrap())
        .unwrap()
        .is_none());
    assert!(std::rc::Rc::ptr_eq(&first, &hand_ins()) && parses() == 1);
    // the pool's log grown: read again, the lane's kept
    let more = done_line(&a, "477 T397") + &done_line(&b, "477 T398");
    std::fs::write(&pool_log, more).unwrap();
    assert!(holds(&common, &other).unwrap().is_some());
    assert!(!std::rc::Rc::ptr_eq(&first, &hand_ins()) && parses() == 1);
}

// Each prompt and Stop starts a process that asks the `landed:` items: what an earlier one read of the two logs is not read again, only
// what they grew by. So the old lines are blanked where they stand, which a whole reading would miss, and a new thread stands for the
// next process.
// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn landed_conditions_read_only_what_each_log_grew_by() {
    use std::os::unix::fs::FileExt as _;
    let t = TempDir::new("wait-for-grown");
    let (tree, common) = repo(&t);
    let a = commit(&tree, &[], "477 T397: a");
    let b = commit(&tree, &[], "477 T398: b");
    let root = git(&tree, &["commit-tree", "-m", "main", "HEAD^{tree}"]);
    set(&tree, "refs/remotes/origin/main", &root);
    let pool = common.join(karo_text::names::POOL_LOG);
    let log = karo_text::names::lane_dir(&common).join(karo_text::names::LANE_LOG);
    let filler = json!({"event": "x", "pad": "-".repeat(80)});
    std::fs::write(&pool, format!("{}{filler}\n", done_line(&a, "477 T397"))).unwrap();
    lane(
        &common,
        &[json!({"event": "landed", "landed": [a]}), filler],
    );
    let held = |task: &str| {
        let (common, task) = (common.clone(), format!("landed:477 {task}"));
        let asked = move || holds(&common, &parse(&task).unwrap().unwrap()).unwrap();
        std::thread::spawn(asked).join().unwrap().is_some()
    };
    assert!(held("T397") && !held("T398"));
    let grow = |file: &Path, line: &str| {
        let mut text = std::fs::read_to_string(file).unwrap();
        let first = text.find('\n').unwrap();
        let f = std::fs::OpenOptions::new().write(true).open(file).unwrap();
        // the hand-in's line of the pool's log alone: the lane's kept lines are read where they stand
        if file == pool {
            f.write_all_at(&vec![b' '; first], 0).unwrap();
        }
        let end = text.len() as u64;
        text = format!("{line}\n");
        f.write_all_at(text.as_bytes(), end).unwrap();
    };
    grow(&pool, done_line(&b, "477 T398").trim_end());
    grow(&log, &json!({"event": "landed", "landed": [b]}).to_string());
    assert!(held("T397") && held("T398"));
    let kept = std::fs::read_dir(common.join(karo_base::kept_file::CACHE)).unwrap();
    assert_eq!(kept.count(), 2);
}

// The task lines `git grep -E` finds on `develop`, asked of the real git: which files its pathspecs take, whose `*` crosses a `/`, and which
// words its pattern matches are git's own answers.
mod e2e {
    use std::path::{Path, PathBuf};
    use std::process::Command;

    use super::{commit, set};
    use crate::wait_for::holds;
    use karo_lane_facts::wait_cond::parse;
    use karo_os::tempdir::TempDir;

    // A fresh repository on disk: its tree and its common directory.
    fn real(t: &TempDir) -> (PathBuf, PathBuf) {
        let at: &Path = t.path();
        let made = Command::new("git").args(["init", "-q"]).arg(at).output();
        assert!(made.unwrap().status.success());
        (at.to_path_buf(), at.join(".git"))
    }

    // Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
    #[test]
    fn a_task_line_holds_once_develop_has_every_one_open_or_finished() {
        let t = TempDir::new("wait-for-on-develop");
        let (tree, common) = real(&t);
        let first = commit(
            &tree,
            &[("specs/open/features/483-x/tasks/F483.T38.md", "one\n")],
            "one",
        );
        set(&tree, "refs/heads/develop", &first);
        let cond = parse("on-develop:483 T38 T39").unwrap().unwrap();
        assert_eq!(holds(&common, &cond).unwrap(), None);
        // T39 finished; an id that only begins with T3 is not it
        let second = commit(
            &tree,
            &[
                (
                    "specs/open/features/483-x/tasks/closed/F483.T39.md",
                    "two\n",
                ),
                ("specs/open/features/484-y/tasks/F484.T40.md", "x\n"),
            ],
            "two",
        );
        let other = parse("on-develop:483 T3").unwrap().unwrap();
        set(&tree, "refs/heads/develop", &second);
        let said = holds(&common, &cond).unwrap().unwrap();
        assert!(said.starts_with("483 T38, T39 on develop (at "), "{said}");
        assert_eq!(holds(&common, &other).unwrap(), None);
        // another feature's task is not this one's
        assert_eq!(
            holds(&common, &parse("on-develop:483 T40").unwrap().unwrap()).unwrap(),
            None
        );
    }

    // Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
    #[test]
    fn develop_missing_is_unreadable() {
        let t = TempDir::new("wait-for-no-develop");
        let (tree, common) = real(&t);
        commit(&tree, &[], "one");
        let e = holds(&common, &parse("on-develop:483 T38").unwrap().unwrap()).unwrap_err();
        assert!(e.contains("develop's task lines cannot be read"), "{e}");
    }

    // A task is found in an open feature and in a closed one.
    // Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
    #[test]
    fn a_task_is_found_on_develop_in_an_open_or_closed_feature() {
        let t = TempDir::new("wait-for-on-develop-moved");
        let (tree, common) = real(&t);
        let open = ("specs/open/features/483-x/tasks/F483.T38.md", "one\n");
        let closed = (
            "specs/closed/features/484-y/tasks/closed/F484.T40.md",
            "x\n",
        );
        let sha = commit(&tree, &[open, closed], "moved");
        set(&tree, "refs/heads/develop", &sha);
        let held = |cond: &str| holds(&common, &parse(cond).unwrap().unwrap()).unwrap();
        assert!(held("on-develop:483 T38").is_some());
        assert!(held("on-develop:484 T40").is_some());
        assert_eq!(held("on-develop:483 T40"), None);
    }

    // Catches a wait on a task that is a file of its own running to its ceiling though develop holds the file (S1817).
    // Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
    #[test]
    fn a_task_with_a_file_of_its_own_is_found_on_develop() {
        let t = TempDir::new("wait-for-on-develop-file");
        let (tree, common) = real(&t);
        let files = [
            ("specs/open/features/483-x/tasks/F483.T38.md", "x\n"),
            ("specs/open/standalone-tasks/S7.md", "x\n"),
            ("specs/closed/standalone-tasks/S8.md", "x\n"),
        ];
        let sha = commit(&tree, &files, "files");
        set(&tree, "refs/heads/develop", &sha);
        let held = |cond: &str| holds(&common, &parse(cond).unwrap().unwrap()).unwrap();
        assert!(held("on-develop:483 T38").is_some());
        assert!(held("on-develop:standalone S7 S8").is_some());
        assert_eq!(held("on-develop:standalone S7 S9"), None);
        assert_eq!(held("on-develop:483 T39"), None);
    }
}
