// What is no moved code: a key no git call could read, a base with develop that moved under the same files, and
// object names git spells longer.

use std::process::Command;

use super::{busy, cut, first, gated, lines, put, shell, start, start_of, within, World, CHECK};
use l7r_base::signal::SIGKILL;

// A `git` first on the PATH of the world's calls: it fails its next calls, as many as `fails` says, and each `git diff` past the count
// `diffs-left` says. Each failed call is a line of `failed`.
fn failing_git(w: &World) {
    let base = w.base.display();
    let text = format!(
        "#!/usr/bin/env bash\n\
         fail() {{ echo \"$1\" >> {base}/failed; exit 128; }}\n\
         n=$(cat {base}/fails 2>/dev/null || echo 0)\n\
         [ \"$n\" -le 0 ] || {{ echo $((n - 1)) > {base}/fails; fail \"$1\"; }}\n\
         if [ \"$1\" = diff ] && [ -e {base}/diffs-left ]; then\n\
         n=$(cat {base}/diffs-left); [ \"$n\" -gt 0 ] || fail diff\n\
         echo $((n - 1)) > {base}/diffs-left\n\
         fi\n\
         PATH=${{PATH//\"{base}/bin:\"/}} exec git \"$@\"\n"
    );
    let shim = w.base.join("bin/git");
    std::fs::create_dir_all(shim.parent().unwrap()).unwrap();
    l7r_base::testkit::write_executable(&shim, &text);
}

fn git(w: &World, args: &[&str]) {
    let mut cmd = Command::new("git");
    for var in ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE"] {
        cmd.env_remove(var);
    }
    let out = cmd.arg("-C").arg(&w.tree).args(args).output().unwrap();
    assert!(out.status.success(), "{args:?}: {out:?}");
}

// A git call that fails on a busy machine reads as nothing, which must not pass for code that moved and end the run.
// Asserts CHECK_OUTLIVES_ITS_CALL.ended_on_moved_code_alone.
#[test]
fn a_key_that_cannot_be_read_ends_no_run() {
    let w = gated("last-run-unread");
    failing_git(&w);
    let mut call = start(&w, "0.2");
    assert_eq!(first(&mut call), "one\n");
    cut(call, SIGKILL);
    put(&w.base.join("fails"), "1000000\n");
    // four looks of the run's own watch, none of which reads the code
    assert!(within(|| lines(&w, "failed") >= 4));
    assert!(busy(&w.tree));
    put(&w.base.join("fails"), "0\n");
    let mut next = start(&w, "0.2");
    assert_eq!(first(&mut next), "one\n");
    put(&w.base.join("gate"), "");
    assert_eq!(next.wait().unwrap().code(), Some(2));
    assert_eq!((lines(&w, "count"), lines(&w, "ends")), (1, 1));
}

// The ask read the moved code once, and no later look could: it answers by what it read, never with the old code's run.
// Asserts CHECK_OUTLIVES_ITS_CALL.ended_on_moved_code_alone.
#[test]
fn an_ask_whose_later_looks_fail_goes_by_the_code_it_read() {
    let w = gated("last-run-unread-ask");
    failing_git(&w);
    let mut call = start(&w, "30");
    assert_eq!(first(&mut call), "one\n");
    cut(call, SIGKILL);
    put(&w.tree.join("rust/new.rs"), "fn x() {}\n");
    // the code's two and the files beside it
    put(&w.base.join("diffs-left"), "3\n");
    let mut next = start(&w, "30");
    assert_eq!(first(&mut next), "one\n");
    assert!(lines(&w, "failed") > 0);
    put(&w.base.join("gate"), "");
    assert_eq!(next.wait().unwrap().code(), Some(2));
    assert_eq!((lines(&w, "count"), lines(&w, "ends")), (2, 1));
}

// The checks report their own rewrite of the code through `--state`. A read that fails there must be tried again, or it is not known
// which code the run checks.
// Asserts CHECK_OUTLIVES_ITS_CALL.ended_on_moved_code_alone.
#[test]
fn the_state_a_check_says_is_read_again_where_a_git_call_fails() {
    let w = gated("last-run-unread-state");
    failing_git(&w);
    let state = || {
        let out = Command::new("bash")
            .args(["scripts/gates/last-run.sh", "--state"])
            .env("PATH", w.path())
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .current_dir(&w.tree)
            .output()
            .unwrap();
        String::from_utf8(out.stdout).unwrap()
    };
    let read = state();
    assert_eq!(read.trim().len(), 32);
    put(&w.base.join("fails"), "2\n");
    assert_eq!(state(), read);
    assert_eq!(lines(&w, "failed"), 2);
}

// Every read of such a rewrite failed: which code the run checks is not known. Nothing ends it, and no ask takes its answer.
// Asserts CHECK_OUTLIVES_ITS_CALL.ended_on_moved_code_alone.
#[test]
fn a_run_whose_code_is_unread_ends_by_itself_and_answers_no_ask() {
    for ended in [false, true] {
        let w = gated(&format!("last-run-unread-run-{ended}"));
        let make = std::fs::read_to_string(w.tree.join("Makefile")).unwrap();
        let unread = format!(
            "[ -e {0} ] || echo unread > $$L7R_LAST_RUN_STATE; touch {0}; echo one",
            w.base.join("said").display()
        );
        let make = make.replacen("echo one", &unread, 1);
        put(&w.tree.join("Makefile"), &make);
        let mut call = start(&w, "0.2");
        assert_eq!(first(&mut call), "one\n");
        cut(call, SIGKILL);
        // five looks of the run's own watch
        std::thread::sleep(std::time::Duration::from_secs(1));
        assert!(busy(&w.tree));
        if ended {
            put(&w.base.join("gate"), "");
            assert!(within(|| lines(&w, "ends") == 1 && !busy(&w.tree)));
        }
        let mut next = start(&w, "0.2");
        assert_eq!(first(&mut next), "one\n");
        put(&w.base.join("gate"), "");
        let out = next.wait_with_output().unwrap();
        assert_eq!(out.status.code(), Some(2));
        assert_eq!((lines(&w, "count"), lines(&w, "ends")), (2, 2));
        let said = String::from_utf8_lossy(&out.stderr).into_owned();
        assert_eq!(said.contains("could not be read"), !ended, "{said}");
        // the second run is the answer, and is kept
        assert_eq!(shell(&w, CHECK).1, 2);
    }
}

// Develop taking in the commit a tree stands on moves the base and no file: a check under way must not be started over for it.
// Asserts CHECK_OUTLIVES_ITS_CALL.unread_edit_stops_no_run.
#[test]
fn a_base_that_moves_under_the_same_files_stops_no_run() {
    for (tag, cmd) in [
        ("develop", CHECK.to_owned()),
        ("own", format!("{CHECK} RUST_OWN=theirs")),
    ] {
        let w = gated(&format!("last-run-base-{tag}"));
        let base = if tag == "own" { "theirs" } else { "develop" };
        git(&w, &["branch", "-f", base, "HEAD"]);
        let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
        let commit = ["commit", "-q", "--no-verify", "--allow-empty", "-m", "x"];
        git(&w, &[&who[..], &commit[..]].concat());
        let mut call = start_of(&w, &cmd, "0.2");
        assert_eq!(first(&mut call), "one\n");
        cut(call, SIGKILL);
        git(&w, &["branch", "-f", base, "HEAD"]);
        // five looks of the run's own watch
        std::thread::sleep(std::time::Duration::from_secs(1));
        let mut next = start_of(&w, &cmd, "0.2");
        assert_eq!(first(&mut next), "one\n");
        put(&w.base.join("gate"), "");
        let out = next.wait_with_output().unwrap();
        assert_eq!(out.status.code(), Some(2));
        let runs = (lines(&w, "count"), lines(&w, "ends"));
        assert_eq!(runs, (1, 1), "{tag}");
        // a red is told as it ended, the base said to have moved
        let said = String::from_utf8_lossy(&out.stderr).into_owned();
        assert!(
            said.contains("the base") && said.contains("moved since it began"),
            "{said}"
        );
        // what it ended with stands for the base it began on alone
        assert_eq!(shell(&w, &cmd).1, 2, "{tag}");
    }
}

// Git shortens the object names in a diff by how many objects its packs hold, so a repack in any tree spells them longer for a while.
// `core.abbrev` stands in for one here: the same files must stay the same code, to a run under way and to a kept answer.
// Asserts CHECK_OUTLIVES_ITS_CALL.ended_on_moved_code_alone.
#[test]
fn object_names_spelled_longer_stop_no_run_and_lose_no_kept_answer() {
    let w = gated("last-run-abbrev");
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    put(&w.tree.join("rust/old.rs"), "fn x() {}\n");
    git(&w, &["add", "rust/old.rs"]);
    let commit = ["commit", "-q", "--no-verify", "-m", "x"];
    git(&w, &[&who[..], &commit[..]].concat());
    put(&w.tree.join("rust/old.rs"), "fn y() {}\n");
    let mut call = start(&w, "0.2");
    assert_eq!(first(&mut call), "one\n");
    cut(call, SIGKILL);
    git(&w, &["config", "core.abbrev", "12"]);
    // five looks of the run's own watch
    std::thread::sleep(std::time::Duration::from_secs(1));
    let mut next = start(&w, "0.2");
    assert_eq!(first(&mut next), "one\n");
    put(&w.base.join("gate"), "");
    assert_eq!(next.wait().unwrap().code(), Some(2));
    assert_eq!((lines(&w, "count"), lines(&w, "ends")), (1, 1));
    git(&w, &["config", "core.abbrev", "14"]);
    assert_eq!(shell(&w, CHECK).1, 1);
}
