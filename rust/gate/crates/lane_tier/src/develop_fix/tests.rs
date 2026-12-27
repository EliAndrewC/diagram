// `make develop-fix` on a scratch repository: `staging` a change ahead of `develop`, then the fix of the fault that turned check-7 red.
// The fix alone reaches `develop`, its tests run first; each refusal moves nothing; and promotion's runner is started again whatever came
// of the move.

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::Reply;
use l7r_gate_land_base::branches::{DEVELOP, STAGING};
use serde_json::json;

use super::{develop_fix, Ask, Fix, EVENT, TRIES};
use crate::snapshot::skipped;
use crate::tier::{line, lines};

const CRATE: &str = "rust/gate/crates/core";

struct World {
    _dir: l7r_os::tempdir::TempDir,
    root: PathBuf,
    common: PathBuf,
    // The change that waits on `staging`, and the fix after it.
    waiting: String,
    fix: String,
    // The command's clock, before every commit unless a test moves it.
    now: Cell<f64>,
}

// `files` committed on `at`, whose tree the main one is left in: the commit.
fn on(root: &Path, at: &str, files: &[(&str, &str)], subject: &str) -> String {
    git(root, &["checkout", "-q", "--detach", at]);
    for (rel, text) in files {
        put(root, rel, text);
    }
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", subject]);
    git(root, &["rev-parse", "HEAD"])
}

impl World {
    fn new(tag: &str) -> Self {
        let dir = l7r_os::tempdir::TempDir::new(tag);
        let root = dir.join("clone");
        std::fs::create_dir_all(&root).unwrap();
        git(&root, &["init", "-q", "-b", "main"]);
        for (k, v) in [("user.email", "t@t"), ("user.name", "t")] {
            git(&root, &["config", k, v]);
        }
        git(&root, &["config", "maintenance.auto", "false"]);
        put(&root, "a.rs", "flaky\n");
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", "the start"]);
        let waiting = on(&root, "HEAD", &[("w.rs", "waits\n")], "a change that waits");
        let fix = on(&root, &waiting, &[("a.rs", "steady\n")], "the fix");
        git(&root, &["update-ref", DEVELOP, "main"]);
        git(&root, &["update-ref", STAGING, &fix]);
        let common = root.join(".git");
        for (id, code) in [("check-7", 2), ("check-8", 0)] {
            line(
                &common,
                "run",
                &json!({"id": id, "code": code, "red": ["builder-steps"]}),
            )
            .unwrap();
        }
        Self {
            _dir: dir,
            root,
            common,
            waiting,
            fix,
            now: Cell::new(100.0),
        }
    }

    fn tip(&self, r: &str) -> String {
        git(&self.root, &["rev-parse", r])
    }

    fn holds(&self, r: &str, file: &str) -> String {
        git(&self.root, &["show", &format!("{r}:{file}")])
    }

    // `develop` moved by a commit of `file` on its tip, taken by `staging` too: a promotion's or a filing's move meanwhile.
    fn develop_takes(&self, file: &str) -> String {
        let to = on(&self.root, DEVELOP, &[(file, "meanwhile\n")], file);
        git(&self.root, &["update-ref", DEVELOP, &to]);
        to
    }

    fn ask(&self) -> Ask {
        Ask {
            change: self.fix.clone(),
            batches: "check-7".to_owned(),
            crates: CRATE.to_owned(),
            suites: String::new(),
            reason: "a test that fails by chance".to_owned(),
            skip: String::new(),
        }
    }

    // The clock put `minutes` after the fix was committed.
    fn later(&self, minutes: f64) {
        let at = git(&self.root, &["log", "-1", "--format=%ct", &self.fix]);
        self.now.set(at.parse::<f64>().unwrap() + minutes * 60.0);
    }

    // The ask of a plain bug that turned check-7 red in `builder-steps`, that check left out.
    fn ask_without(&self, skip: &str) -> Ask {
        Ask {
            skip: skip.to_owned(),
            reason: "a bug of the check itself".to_owned(),
            ..self.ask()
        }
    }

    // The command with every check green and promotion running.
    fn run(&self, ask: &Ask) -> (Reply, Vec<String>) {
        self.run_with(ask, &|_, _| 0, &|| Ok(true))
    }

    // The command: each check's exit `code`'s of the tree and the target, promotion's stop `pause`'s. Beside its reply, what it did
    // in order.
    fn run_with(
        &self,
        ask: &Ask,
        code: &dyn Fn(&Path, &str) -> i32,
        pause: &dyn Fn() -> Result<bool, String>,
    ) -> (Reply, Vec<String>) {
        let did = RefCell::new(Vec::new());
        let said = |s: &str| did.borrow_mut().push(s.to_owned());
        let checks = ["rust-changed", "lint-changed", "builder-steps"].map(str::to_owned);
        let fix = Fix {
            common: &self.common,
            cwd: &self.root,
            now: &|| self.now.get(),
            checks: &checks,
            make: &|tree, target, attempt| {
                assert!(attempt.is_file());
                said(target);
                code(tree, target)
            },
            pause: &|| {
                said("pause");
                pause()
            },
            resume: &|| {
                said("resume");
                Reply {
                    stdout: "runner started\n".to_owned(),
                    stderr: String::new(),
                    code: 0,
                }
            },
            refresh: &|_| said("refresh"),
        };
        let reply = develop_fix(&fix, ask);
        (reply, did.into_inner())
    }

    // A refusal of exit `code` holding `words`: nothing moved, no line written.
    fn refused(&self, reply: &Reply, code: i32, words: &str) {
        assert_eq!(reply.code, code, "{}{}", reply.stdout, reply.stderr);
        assert!(reply.stderr.contains(words), "{}", reply.stderr);
        assert!(!lines(&self.common).iter().any(|l| l["event"] == EVENT));
        assert!(!self.holds(DEVELOP, "a.rs").contains("steady"));
    }
}

// Another writer of `develop` beside the command, as `held::rival` is one of a repository in memory: before each of the next `swaps`
// swaps it moves `develop` to whichever of `to` it does not stand at, and the swap is lost. The swap itself is still git's own.
pub(crate) fn rival(root: &Path, to: [&str; 2], swaps: usize) {
    let (root, to) = (root.to_path_buf(), to.map(str::to_owned));
    let left = Cell::new(swaps);
    let own = move |args: &[&str]| {
        let mut c = std::process::Command::new("git");
        let done = c.arg("-C").arg(&root).args(args).output().unwrap();
        assert!(done.status.success(), "{done:?}");
        String::from_utf8_lossy(&done.stdout).trim().to_owned()
    };
    let answers = move |cmd: &std::process::Command, _: &str| {
        let words: Vec<_> = cmd.get_args().map(|w| w.to_string_lossy()).collect();
        let swap = words
            .windows(2)
            .any(|w| w[0] == "update-ref" && w[1] == DEVELOP);
        if swap && left.get() > 0 {
            left.set(left.get() - 1);
            let stands = own(&["rev-parse", DEVELOP]);
            own(&["update-ref", DEVELOP, &to[usize::from(stands == to[0])]]);
        }
        None
    };
    l7r_os::spawn::answering(Some(std::rc::Rc::new(answers)));
}

fn afresh() -> String {
    format!("rust-test CRATE={CRATE} L7R_RUST_FRESH=1")
}

// Asserts EXPEDITE_BYPASSES_FULL_GATE.mends_what_stops_it.
// Asserts EXPEDITE_BYPASSES_FULL_GATE.develop_tests_first.
// Asserts EXPEDITE_BYPASSES_FULL_GATE.gm_told_each_time.
#[test]
fn the_fix_alone_reaches_develop_after_its_tests_and_staging_holds_it() {
    let w = World::new("develop-fix");
    let before = (w.tip(DEVELOP), w.tip(STAGING));
    // the tests run on develop with the fix and without the change that waits
    let alone = |tree: &Path, _: &str| {
        assert_eq!(
            std::fs::read_to_string(tree.join("a.rs")).unwrap(),
            "steady\n"
        );
        i32::from(tree.join("w.rs").exists())
    };
    let (r, did) = w.run_with(&w.ask(), &alone, &|| Ok(true));
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(r.stdout.ends_with("runner started\n"), "{}", r.stdout);
    let first = afresh();
    let order = [
        first.as_str(),
        "rust-changed",
        "builder-steps",
        "pause",
        "resume",
        "refresh",
    ];
    assert_eq!(did, order);
    let (develop, staging) = (w.tip(DEVELOP), w.tip(STAGING));
    assert_eq!(w.tip(&format!("{DEVELOP}^")), before.0);
    let files = git(&w.root, &["ls-tree", "--name-only", DEVELOP]);
    assert_eq!(files, "a.rs", "the change that waits is not on develop");
    // staging holds develop, its own files as they were
    assert_eq!(w.tip(&format!("{STAGING}^1")), before.1);
    assert_eq!(w.tip(&format!("{STAGING}^2")), develop);
    git(&w.root, &["diff", "--quiet", &before.1, &staging]);
    let all = lines(&w.common);
    let put = all.iter().find(|l| l["event"] == EVENT).unwrap();
    for (field, is) in [
        ("change", &w.fix),
        ("from", &before.0),
        ("to", &develop),
        ("staging", &staging),
    ] {
        assert_eq!(put[field], is.as_str(), "{field}");
    }
    assert_eq!(
        (&put["batches"], &put["crates"]),
        (&json!(["check-7"]), &json!([CRATE]))
    );
    assert_eq!(put["reason"], "a test that fails by chance");
    let owed = all.iter().find(|l| l["event"] == "owed").unwrap();
    let told = owed["line"].as_str().unwrap();
    let both = told.contains("TELL THE GM") && told.contains("every check of promotion's");
    assert!(both, "{told}");
    // asked again, develop holds it as a copy; and what develop holds itself is refused the same way
    let (r, did) = w.run(&w.ask());
    assert_eq!((r.code, did.len()), (1, 0));
    assert!(r.stderr.contains("already"), "{}", r.stderr);
    let (r, _) = w.run(&Ask {
        change: develop,
        ..w.ask()
    });
    assert!(r.stderr.contains("already"), "{}", r.stderr);
}

// Asserts EXPEDITE_BYPASSES_FULL_GATE.mends_what_stops_it.
#[test]
fn an_ask_the_command_is_not_for_is_refused_before_anything_runs() {
    let w = World::new("develop-fix-asks");
    let own = |s: &str| s.to_owned();
    let aside = on(&w.root, "main", &[("b.rs", "b\n")], "on no branch");
    let asks = [
        (
            Ask {
                change: own(" "),
                ..w.ask()
            },
            2,
            "make develop-fix C=",
        ),
        (
            Ask {
                batches: own(","),
                ..w.ask()
            },
            1,
            "promotion is not stopped",
        ),
        (
            Ask {
                crates: own(""),
                ..w.ask()
            },
            2,
            "make develop-fix C=",
        ),
        (
            Ask {
                reason: own("flaky"),
                ..w.ask()
            },
            2,
            "make develop-fix C=",
        ),
        // green, and never run, beside one that was red
        (
            Ask {
                batches: own("check-7 check-8"),
                ..w.ask()
            },
            1,
            "no red run of check-8",
        ),
        (
            Ask {
                batches: own("check-7,check-9"),
                ..w.ask()
            },
            1,
            "no red run of check-9",
        ),
        (
            Ask {
                change: own("no-such"),
                ..w.ask()
            },
            1,
            "no-such names no commit",
        ),
        (
            Ask {
                change: aside,
                ..w.ask()
            },
            1,
            "is not on staging",
        ),
    ];
    for (ask, code, words) in asks {
        let (r, did) = w.run(&ask);
        w.refused(&r, code, words);
        assert!(did.is_empty(), "{did:?}");
    }
    line(
        &w.common,
        "eject",
        &json!({"id": "check-7", "change": w.fix}),
    )
    .unwrap();
    let (r, did) = w.run(&w.ask());
    w.refused(&r, 1, "was ejected");
    assert!(did.is_empty(), "{did:?}");
    git(&w.root, &["update-ref", "-d", STAGING]);
    let (r, _) = w.run(&w.ask());
    w.refused(&r, 1, "names no commit");
}

// Asserts EXPEDITE_BYPASSES_FULL_GATE.develop_tests_first.
#[test]
fn a_red_check_moves_nothing_and_leaves_promotion_running() {
    let w = World::new("develop-fix-red");
    let staging = w.tip(STAGING);
    let red = |_: &Path, target: &str| i32::from(target == "rust-changed");
    let (r, did) = w.run_with(&w.ask(), &red, &|| Ok(true));
    w.refused(&r, 1, "is red in make rust-changed");
    assert_eq!(did, [afresh().as_str(), "rust-changed"]);
    assert_eq!(w.tip(STAGING), staging);
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.unrun_check_is_no_red.
// Asserts EXPEDITE_BYPASSES_FULL_GATE.develop_tests_first.
#[test]
fn a_check_another_run_s_lock_refused_is_asked_again_and_the_fix_goes_on() {
    let w = World::new("develop-fix-refused");
    let mut holder = std::process::Command::new("sleep")
        .arg("0.3")
        .spawn()
        .unwrap();
    let (pid, first) = (holder.id(), Cell::new(true));
    let dir = w.common.join(crate::log::DIR).join(crate::ask::ATTEMPTS);
    let refused = |_: &Path, target: &str| {
        if target != "rust-changed" || !first.replace(false) {
            return 0;
        }
        let attempt = std::fs::read_dir(&dir).unwrap().next().unwrap().unwrap();
        let said = format!(
            "{}held, or stop it (`kill {pid}`)\n",
            l7r_gate_rustc_base::RUN_REFUSED
        );
        std::fs::write(attempt.path(), said).unwrap();
        2
    };
    let (r, did) = w.run_with(&w.ask(), &refused, &|| Ok(true));
    holder.wait().unwrap();
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(did.iter().filter(|d| *d == "rust-changed").count(), 2);
}

#[test]
fn a_fix_built_on_a_change_that_waits_or_that_changes_nothing_is_refused() {
    let w = World::new("develop-fix-apply");
    let later = on(
        &w.root,
        &w.fix,
        &[("w.rs", "mended\n")],
        "a fix of the change that waits",
    );
    let same = on(
        &w.root,
        &later,
        &[("c.rs", "same\n")],
        "develop has these words",
    );
    git(&w.root, &["update-ref", STAGING, &same]);
    let (r, did) = w.run(&Ask {
        change: later,
        ..w.ask()
    });
    w.refused(&r, 1, "does not apply to develop");
    let to = on(
        &w.root,
        DEVELOP,
        &[("c.rs", "same\n")],
        "the same by another commit",
    );
    git(&w.root, &["update-ref", DEVELOP, &to]);
    // staging holds what develop holds
    git(&w.root, &["checkout", "-q", "--detach", &same]);
    git(&w.root, &["merge", "-q", "-m", "develop taken", &to]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    let (r, again) = w.run(&Ask {
        change: same,
        ..w.ask()
    });
    w.refused(&r, 1, "changes nothing on develop");
    assert!(did.is_empty() && again.is_empty(), "{did:?} {again:?}");
    // the waiting change itself applies: what is refused is the need of another
    assert_eq!(
        w.run(&Ask {
            change: w.waiting.clone(),
            ..w.ask()
        })
        .0
        .code,
        0
    );
}

// Asserts EXPEDITE_BYPASSES_FULL_GATE.develop_tests_first.
#[test]
fn code_develop_took_during_the_tests_has_them_run_again_and_a_filing_does_not() {
    let w = World::new("develop-fix-moved");
    // a promotion's code once, then a filing
    let n = Cell::new(0);
    let moving = |_: &Path, target: &str| {
        if target == "builder-steps" {
            n.set(n.get() + 1);
            w.develop_takes(["code.rs", "specs/open/features/9-x/tasks.md"][n.get() - 1]);
        }
        0
    };
    let (r, did) = w.run_with(&w.ask(), &moving, &|| Ok(true));
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(did.iter().filter(|d| **d == afresh()).count(), 2);
    for (r, file, is) in [
        (DEVELOP, "a.rs", "steady"),
        (DEVELOP, "code.rs", "meanwhile"),
        (DEVELOP, "specs/open/features/9-x/tasks.md", "meanwhile"),
        (STAGING, "specs/open/features/9-x/tasks.md", "meanwhile"),
        (STAGING, "w.rs", "waits"),
    ] {
        assert_eq!(w.holds(r, file), is, "{r} {file}");
    }
    // code at every run: given up, promotion never stopped
    let w = World::new("develop-fix-moving");
    let n = Cell::new(0);
    let moving = |_: &Path, target: &str| {
        if target == "builder-steps" {
            n.set(n.get() + 1);
            w.develop_takes(&format!("code{}.rs", n.get()));
        }
        0
    };
    let (r, did) = w.run_with(&w.ask(), &moving, &|| Ok(true));
    w.refused(&r, 1, "took other code during each");
    assert_eq!((n.get(), did.contains(&"pause".to_owned())), (TRIES, false));
}

#[test]
fn promotion_is_started_again_whatever_came_of_the_move_and_only_where_it_ran() {
    let w = World::new("develop-fix-pause");
    // promotion moved develop to code as it was stopped
    let (r, did) = w.run_with(&w.ask(), &|_, _| 0, &|| {
        w.develop_takes("late.rs");
        Ok(true)
    });
    w.refused(&r, 1, "took other code");
    assert!(r.stderr.ends_with("runner started\n"), "{}", r.stderr);
    assert_eq!(did.last().unwrap(), "resume");
    // a runner that did not stop: nothing moved
    let (r, did) = w.run_with(&w.ask(), &|_, _| 0, &|| Err("it did not stop".to_owned()));
    w.refused(&r, 1, "it did not stop");
    assert_eq!(did.last().unwrap(), "pause");
    // every swap lost to another writer
    let d = w.tip(DEVELOP);
    let filed = on(
        &w.root,
        &d,
        &[("specs/open/features/9-x/a.md", "a\n")],
        "one filing",
    );
    let other = on(
        &w.root,
        &d,
        &[("specs/open/features/9-x/b.md", "b\n")],
        "another",
    );
    rival(&w.root, [&filed, &other], usize::MAX);
    let (r, _) = w.run(&w.ask());
    l7r_os::spawn::answering(None);
    w.refused(&r, 1, "was lost 3 times running");
    // none ran, so none is started; the one swap lost is made again
    git(&w.root, &["update-ref", DEVELOP, &d]);
    rival(&w.root, [&d, &filed], 1);
    let (r, did) = w.run_with(&w.ask(), &|_, _| 0, &|| Ok(false));
    l7r_os::spawn::answering(None);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(r.stdout.contains("is left so"), "{}", r.stdout);
    assert_eq!(did.last().unwrap(), "refresh");
    assert_eq!(w.holds(DEVELOP, "specs/open/features/9-x/a.md"), "a");
}

#[test]
fn a_scratch_tree_that_cannot_be_brought_to_develop_is_said() {
    let w = World::new("develop-fix-tree");
    let e = super::picked(&w.root, &w.fix, "0123456789abcdef").unwrap_err();
    assert!(e.contains("could not be brought to 0123456789"), "{e}");
}

// Catches a fix held behind the check it mends, a skip nobody writes down, and any other check left out with it.
// Asserts EXPEDITE_BYPASSES_FULL_GATE.broken_check_alone_skipped.
#[test]
fn the_one_broken_check_is_left_out_named_and_owed() {
    let w = World::new("develop-fix-skip");
    let (r, did) = w.run(&w.ask_without("builder-steps"));
    assert_eq!(r.code, 0, "{}", r.stderr);
    let first = afresh();
    let order = [first.as_str(), "rust-changed", "pause", "resume", "refresh"];
    assert_eq!(did, order);
    let all = lines(&w.common);
    let of = |e: &str| all.iter().find(|l| l["event"] == e).unwrap();
    let debt = of(skipped::EVENT);
    let develop = w.tip(DEVELOP);
    for (field, is) in [
        ("state", "owed"),
        ("check", "builder-steps"),
        ("change", &w.fix),
        ("to", &develop),
    ] {
        assert_eq!(debt[field], is, "{field}");
    }
    assert_eq!(of(EVENT)["skipped"], "builder-steps");
    let told = of("owed")["line"].as_str().unwrap();
    let named = told.contains("but builder-steps, which is broken");
    assert!(named, "{told}");
}

// Catches a fix of a hook suite, in no crate, that the command has no way to take: the hang of 2026-12-01 was mended by one.
// Asserts EXPEDITE_BYPASSES_FULL_GATE.develop_tests_first.
#[test]
fn a_fix_in_no_crate_is_tested_by_the_suite_named() {
    let w = World::new("develop-fix-suite");
    let ask = Ask {
        crates: String::new(),
        suites: "sync-with-main".to_owned(),
        ..w.ask()
    };
    let (r, did) = w.run(&ask);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(
        did[..2],
        ["hooks-test SUITE=sync-with-main", "rust-changed"]
    );
}

// Asserts EXPEDITE_BYPASSES_FULL_GATE.broken_check_alone_skipped.
#[test]
fn a_check_the_log_does_not_show_broken_is_not_left_out() {
    let w = World::new("develop-fix-skip-no");
    let tests = afresh();
    for (skip, words) in [
        ("rust-changed", "shows rust-changed broken"),
        (
            "lint-changed",
            "names one check of promotion's that can stop it (rust-changed, builder-steps)",
        ),
        (tests.as_str(), "names one check"),
        ("rust-changed builder-steps", "names one check"),
    ] {
        let (r, did) = w.run(&w.ask_without(skip));
        w.refused(&r, 1, words);
        assert!(did.is_empty(), "{did:?}");
    }
}

// Catches a hang, which leaves no red run, and a change that only waits its turn read as one.
// Asserts EXPEDITE_BYPASSES_FULL_GATE.mends_what_stops_it.
// Asserts EXPEDITE_BYPASSES_FULL_GATE.broken_check_alone_skipped.
#[test]
fn with_no_red_batch_promotion_must_have_stood_still_and_the_check_it_hangs_in_is_the_broken_one() {
    let w = World::new("develop-fix-hung");
    let hung = |skip: &str| Ask {
        batches: String::new(),
        ..w.ask_without(skip)
    };
    w.later(29.0);
    w.refused(&w.run(&hung("")).0, 1, "promotion is not stopped");
    w.later(31.0);
    // no snapshot, one whose run ended, and one with no file of its attempt: none hangs
    w.refused(
        &w.run(&hung("rust-changed")).0,
        1,
        "shows rust-changed broken",
    );
    line(&w.common, "snapshot", &json!({"id": "check-8"})).unwrap();
    w.refused(
        &w.run(&hung("rust-changed")).0,
        1,
        "shows rust-changed broken",
    );
    line(&w.common, "snapshot", &json!({"id": "check-9"})).unwrap();
    w.refused(
        &w.run(&hung("rust-changed")).0,
        1,
        "shows rust-changed broken",
    );
    let dir = w.common.join(crate::log::DIR).join(crate::ask::ATTEMPTS);
    std::fs::create_dir_all(&dir).unwrap();
    let text = "== make check-tier builder-steps ==\nfine\n== make check-tier rust-changed RUST_OWN=abc ==\nrunning\n";
    std::fs::write(dir.join("check-9.log"), text).unwrap();
    w.refused(
        &w.run(&hung("builder-steps")).0,
        1,
        "shows builder-steps broken",
    );
    let (r, did) = w.run(&hung("rust-changed"));
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(did[1], "builder-steps");
    // a promotion a moment ago: the change waits its turn
    let w = World::new("develop-fix-moved-now");
    line(&w.common, "moved", &json!({"id": "check-8"})).unwrap();
    w.later(29.0);
    let ask = Ask {
        batches: String::new(),
        ..w.ask()
    };
    w.refused(&w.run(&ask).0, 1, "promotion is not stopped");
}
