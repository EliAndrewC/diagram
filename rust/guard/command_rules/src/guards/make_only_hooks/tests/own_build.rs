// A builder's typed setting that compiles a tool of the tree's own: refused where the task has not changed the tool.

use std::path::{Path, PathBuf};
use std::process::Command;

use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;
use karo_os::tempdir::TempDir;
use serde_json::json;

use super::super::own_build::{refusal, spare, typed};
use super::super::{judge, Ctx};

fn git(dir: &Path, args: &[&str]) {
    let ok = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(args)
        .output()
        .unwrap();
    assert!(ok.status.success(), "{args:?}: {ok:?}");
}

// This repository's root, whose library is asked.
fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .unwrap()
        .to_path_buf()
}

// A checkout at `develop` with a builder's tree `b1` of it, both holding one file of each kind of code.
fn builder(tmp: &TempDir) -> PathBuf {
    let main = tmp.join("main");
    for f in [
        "rust/gate/crates/core/a.rs",
        "rust/gate/crates/plan/a.rs",
        "rust/guard/shared/base/a.rs",
        "rust/guard/questions/a.rs",
        "rust/embed/a.rs",
    ] {
        std::fs::create_dir_all(main.join(f).parent().unwrap()).unwrap();
        std::fs::write(main.join(f), "a\n").unwrap();
    }
    git(tmp, &["init", "-q", "-b", "develop", "main"]);
    git(&main, &["add", "-A"]);
    git(&main, &["commit", "-qm", "one"]);
    git(
        &main,
        &["worktree", "add", "-q", "--detach", ".worktrees/b1"],
    );
    main.join(".worktrees/b1")
}

// Asserts EVERYTHING_RUNS_THROUGH_MAKE.own_build_refused.
#[test]
fn a_setting_is_found_where_the_shell_would_give_it() {
    for (cmd, want) in [
        ("KARO_GATE_OWN_BUILD=1 make decide", Some(("GATE", "/t"))),
        (
            "cd /b/b7; export A=1 KARO_GUARD_OWN_BUILD=1; make x",
            Some(("GUARD", "/b/b7")),
        ),
        (
            "cd sub && timeout 170 env A=1 KARO_GUARD_OWN_BUILD=1 make guard-messages SUITE=a",
            Some(("GUARD", "/t/sub")),
        ),
        ("export KARO_GATE_OWN_BUILD=\nmake x", None),
        ("grep -rn KARO_GATE_OWN_BUILD=1 scripts", None),
        ("echo 'KARO_GATE_OWN_BUILD=1 make x'", None),
        ("cat > /tmp/x <<'E'\nKARO_GATE_OWN_BUILD=1 make x\nE", None),
        ("make x", None),
    ] {
        let want = want.map(|(w, d)| (w.to_owned(), d.to_owned()));
        assert_eq!(typed(cmd, "/t"), want, "{cmd}");
    }
}

// Asserts EVERYTHING_RUNS_THROUGH_MAKE.own_build_refused.
#[test]
fn a_tool_is_the_task_s_to_build_once_its_own_code_changes() {
    let tmp = TempDir::new("own-build");
    let b1 = builder(&tmp);
    let is = |dir: &Path, which: &str| spare(&repo(), &dir.to_string_lossy(), which);
    let both = |want: (bool, bool), why: &str| {
        assert_eq!((is(&b1, "GATE"), is(&b1, "GUARD")), want, "{why}");
    };
    both((true, true), "nothing changed");
    assert!(!is(&tmp.join("main"), "GATE"), "no builder's tree");
    assert!(!is(&tmp, "GATE"), "no repository");
    assert!(!spare(&tmp, &b1.to_string_lossy(), "GATE"), "no library");
    std::fs::write(b1.join("rust/gate/crates/core/a.rs"), "b\n").unwrap();
    std::fs::write(b1.join("rust/guard/shared/base/a.rs"), "b\n").unwrap();
    std::fs::write(b1.join("rust/guard/questions/tests.rs"), "b\n").unwrap();
    both((true, true), "the libraries and a test alone");
    std::fs::write(b1.join("rust/guard/questions/a.rs"), "b\n").unwrap();
    both((true, false), "the guard's code");
    git(&b1, &["add", "-A"]);
    git(&b1, &["commit", "-qm", "two"]);
    both((true, false), "the same, committed");
    std::fs::write(b1.join("rust/embed/a.rs"), "b\n").unwrap();
    both((false, false), "a program the gate's launcher builds");
}

// Asserts EVERYTHING_RUNS_THROUGH_MAKE.own_build_refused.
#[test]
fn the_needless_build_is_refused_and_a_reason_passes_it() {
    let tmp = TempDir::new("own-build-judged");
    let b1 = builder(&tmp);
    let ctx = Ctx {
        tree: repo(),
        here: b1.clone(),
    };
    let ask = |cmd: &str| {
        let event = Event {
            name: "PreToolUse".to_owned(),
            input: json!({"tool_name": "Bash", "cwd": b1, "tool_input": {"command": cmd}}),
        };
        judge(&event, &Session::from_input(&event.input), &ctx)
    };
    let set = "KARO_GUARD_OWN_BUILD=1 make guard-messages SUITE=a-hooks";
    assert_eq!(ask(set), [Answer::Refuse(refusal("GUARD"))]);
    assert_eq!(ask("make guard-messages SUITE=a-hooks"), []);
    let why = "OWN_BUILD_OK=\"the kept guard misreads this file\"";
    assert_eq!(ask(&format!("{why} {set}")), []);
    let short = ask(&format!("OWN_BUILD_OK=no {set}"));
    assert!(
        matches!(&short[..], [Answer::Refuse(t)] if *t != refusal("GUARD")),
        "{short:?}"
    );
    std::fs::write(b1.join("rust/guard/questions/a.rs"), "b\n").unwrap();
    assert_eq!(ask(set), []);
}
