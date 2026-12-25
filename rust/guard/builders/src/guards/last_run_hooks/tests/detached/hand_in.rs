// A hand-in outlives the call that asked for it, since one that builds its tree's tools first can outlast its call's limit. It moves
// the tree itself and frees it at its end, so no edit stops it and its end is told though the tree is held no more.

use std::os::unix::process::CommandExt as _;
use std::process::{Command, Stdio};

use serde_json::json;

use super::super::{ask, built, knobs, left, put, shell, World, CHECK};
use super::{cut, finished, first, lines, start_of, within};
use l7r_base::signal::{SIGKILL, SIGTERM};

const HAND: &str = "make builder-done T=T06 F=470 MSG='a subject'";

// A tree whose hand-in writes a source, as the apply onto staging does, says `one`, waits for the gate and ends by `end`.
fn handing(tag: &str, end: &str) -> World {
    let w = built(tag);
    let base = w.base.display();
    let stands = l7r_base::poll::stands(&w.base);
    let recipe = format!(
        "builder-done:\n\t@echo ran >> {base}/count; mkdir -p rust; echo x >> rust/applied.rs; echo one; until [ -e {base}/gate ] || ! {stands}; do sleep 0.05; done; echo \"$$MSG\"; echo ended >> {base}/ends; {end}\n"
    );
    put(&w.tree.join("Makefile"), &recipe);
    w
}

// The registry as the hand-in's release leaves it: the tree held by no task.
fn released(w: &World) {
    let pool = json!({"trees": [{"tree": w.tree, "feature": "", "tasks": [], "since": ""}]});
    put(&w.clone.join(".git/builder-pool.json"), &pool.to_string());
}

// Asserts CHECK_OUTLIVES_ITS_CALL.hand_in_followed.
#[test]
fn a_cut_hand_in_goes_on_whatever_it_moves_and_the_same_command_follows_it() {
    let w = handing("last-run-hand-cut", "exit 1");
    for sig in [SIGKILL, SIGTERM] {
        let mut call = start_of(&w, HAND, "0.2");
        assert_eq!(first(&mut call), "one\n");
        let said = cut(call, sig);
        assert_eq!(
            said.contains("the hand-in goes on"),
            sig == SIGTERM,
            "{said}"
        );
        assert!(!said.contains("kill"), "{said}");
        // an edit beside it, over five looks of the run's own watch
        put(&w.tree.join("rust/new.rs"), "fn x() {}\n");
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
    let last = start_of(&w, HAND, "0.2");
    put(&w.base.join("gate"), "");
    let out = last.wait_with_output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    // its stdout and stderr are kept by a `tee` each, so make's own last line may stand before the recipe's
    let whole = text.starts_with("one\n") && text.contains("\na subject\n");
    assert!(whole, "{text}");
    assert_eq!(out.status.code(), Some(2));
    assert_eq!((lines(&w, "count"), lines(&w, "ends")), (1, 1));
    // no kept check: nothing says it was not run again, and a refusal answered is asked anew with no file changed
    assert!(ask(&w, "PostToolUse", "a1", HAND).is_empty());
    assert_eq!(shell(&w, HAND).1, 2);
}

// Asserts CHECK_OUTLIVES_ITS_CALL.hand_in_followed.
#[test]
fn a_hand_in_that_freed_its_tree_before_the_next_ask_is_told_once() {
    let w = handing("last-run-hand-freed", "exit 0");
    let mut call = start_of(&w, HAND, "30");
    assert_eq!(first(&mut call), "one\n");
    cut(call, SIGKILL);
    put(&w.base.join("gate"), "");
    assert!(within(|| finished(&w) == 1));
    released(&w);
    let told = shell(&w, &format!("{HAND}; echo $?"));
    assert_eq!(told, ("one\na subject\n0".to_owned(), 1));
    assert_eq!(shell(&w, HAND).1, 2);
    // a check there is no more this builder's
    assert!(ask(&w, "PreToolUse", "a1", super::CHECK).is_empty());
}

// Two at once would apply the work twice over one tree; a message exported is part of the words.
// Asserts CHECK_OUTLIVES_ITS_CALL.hand_in_followed.
#[test]
fn a_hand_in_in_other_words_starts_none_beside_the_one_under_way() {
    let w = handing("last-run-hand-words", "exit 0");
    let exported = "export MSG=\"$(printf 'a\\n\\nDecisions: none')\"; make builder-done T=T06";
    let mut call = start_of(&w, exported, "30");
    assert_eq!(first(&mut call), "one\n");
    cut(call, SIGKILL);
    let other = exported.replace("none", "one");
    let (text, runs) = shell(&w, &format!("{other} 2>&1; echo $?"));
    assert!(text.contains("goes on") && text.contains("T=T06"), "{text}");
    assert!(text.ends_with("\n1") && runs == 1, "{text}");
    put(&w.base.join("gate"), "");
    let (text, runs) = shell(&w, exported);
    assert_eq!((text.as_str(), runs), ("one\na\n\nDecisions: none", 1));
}

// The hand-in's apply onto staging can lay another version of the script in the tree, one whose key names other things; the same words
// must still be read as the same words. The files are put as an older script leaves them: a name of its own for the run, and a knob
// among the words.
// Asserts CHECK_OUTLIVES_ITS_CALL.hand_in_followed.
#[test]
fn a_hand_in_another_version_of_the_script_began_is_followed_by_the_same_words() {
    let w = handing("last-run-hand-version", "exit 0");
    let as_older = || {
        let live =
            l7r_event_log::guards::event_log_hooks::own_git_dir(&w.tree).join("last-run/live");
        for at in std::fs::read_dir(&live).unwrap().flatten() {
            let (path, hand) = (at.path(), at.path().join("hand"));
            if hand.is_file() {
                let words = std::fs::read_to_string(&hand).unwrap();
                put(&hand, &format!("{words}L7R_GATE_STARTED=1\n"));
            } else if path.file_name().unwrap() != "lock" {
                std::fs::remove_file(path).unwrap();
            }
        }
    };
    let mut call = start_of(&w, HAND, "30");
    assert_eq!(first(&mut call), "one\n");
    cut(call, SIGKILL);
    as_older();
    // a knob of a check in the environment is none of the hand-in's words either
    let mut next = start_of(&w, &format!("export BUILDER_LINT=1; {HAND}"), "30");
    assert_eq!(first(&mut next), "one\n");
    cut(next, SIGKILL);
    put(&w.base.join("gate"), "");
    assert!(within(|| finished(&w) == 1));
    as_older();
    assert_eq!(shell(&w, HAND), ("one\na subject".to_owned(), 1));
    // told once, and the newest of two ends is the one that answers
    assert_eq!(shell(&w, HAND).1, 2);
    assert_eq!(shell(&w, HAND).1, 3);
}

// Asserts CHECK_OUTLIVES_ITS_CALL.hand_in_followed.
#[test]
fn a_hand_in_beside_another_goal_is_refused_naming_it() {
    let w = handing("last-run-hand-beside", "exit 0");
    put(&w.base.join("gate"), "");
    for both in [
        "make builder-done builder-checks T=T06",
        "make other builder-done T=T06",
    ] {
        let (text, runs) = shell(&w, &format!("{both} 2>&1; echo $?"));
        assert!(
            text.contains("asked alone") && text.ends_with("\n2"),
            "{text}"
        );
        assert_eq!(runs, 0);
    }
    // a word that asks a check for a new run is none of its goals
    assert_eq!(shell(&w, &format!("{HAND} FRESH=1")).1, 1);
    assert_eq!(finished(&w), 1);
}

// The real Makefile's own words for a hand-in's hold, which its recipe opens by.
fn held() -> &'static str {
    let makefile = include_str!("../../../../../../../../Makefile");
    let recipe = makefile.split("\nbuilder-done:").nth(1).unwrap();
    assert!(recipe
        .lines()
        .any(|l| l.starts_with("\t@$(HELD_HAND_IN); ")));
    let mut lines = makefile.lines();
    lines.find(|l| l.starts_with("HELD_HAND_IN = ")).unwrap()
}

// `cmd` run with no guard before it, as a program of the builder's own asks.
fn bare(w: &World, cmd: &str) -> Command {
    let mut call = Command::new("bash");
    for name in knobs() {
        call.env_remove(name);
    }
    for name in ["GIT_DIR", "GIT_WORK_TREE", "MAKEFLAGS", "MAKELEVEL"] {
        call.env_remove(name);
    }
    call.args(["-c", cmd]).current_dir(&w.tree);
    call.stdout(Stdio::piped()).stderr(Stdio::piped());
    call.process_group(0);
    call
}

// A hand-in run from a script file is one the guard may never see, and make's own would die with its call. Catches a hand-in that dies
// with its call however it is asked, one whose words differ by the way of asking, one asked again after a red end that is held no
// more, and the mark left for what the hand-in starts.
// Asserts CHECK_OUTLIVES_ITS_CALL.hand_in_followed.
#[test]
fn a_hand_in_the_guard_never_saw_is_held_and_followed_by_the_same_words() {
    let w = handing("last-run-hand-bare", "exit 1");
    let text = std::fs::read_to_string(w.tree.join("Makefile")).unwrap();
    let recipe = text.replacen(
        "\t@echo ran",
        "\t@$(HELD_HAND_IN); echo \"mark $${L7R_HAND_IN_HELD-none}\" >&2; echo ran",
        1,
    );
    put(&w.tree.join("Makefile"), &format!("{}\n{recipe}", held()));
    let mut call = bare(&w, HAND).spawn().unwrap();
    assert_eq!(first(&mut call), "one\n");
    assert!(cut(call, SIGTERM).contains("the hand-in goes on"));
    // it ends red with no call to read it: the next ask, with -C from beside the tree, is told; the one after is held as the first was
    let name = w.tree.file_name().unwrap().to_string_lossy();
    let from = HAND.replace("make ", &format!("cd .. && make -C {name} "));
    put(&w.base.join("gate"), "");
    assert!(within(|| finished(&w) == 1));
    std::fs::remove_file(w.base.join("gate")).unwrap();
    let told = bare(&w, &from).output().unwrap();
    let said = String::from_utf8_lossy(&told.stdout);
    assert!(said.contains("mark none"), "{said}");
    assert_eq!((told.status.code(), lines(&w, "count")), (Some(2), 1));
    let mut call = bare(&w, HAND).spawn().unwrap();
    assert_eq!(first(&mut call), "one\n");
    assert!(cut(call, SIGTERM).contains("the hand-in goes on"));
    // the guarded way of asking follows the same run
    put(&w.base.join("gate"), "");
    assert_eq!(shell(&w, HAND).1, 2);
}

// The guard reads the script a call runs. Catches a slow check in a file, or in one the same call writes, that make runs bare.
// Asserts CHECK_OUTLIVES_ITS_CALL.run_followed_not_restarted.
#[test]
fn a_check_in_a_script_file_is_given_the_stand_in() {
    let w = built("last-run-script");
    let at = w.base.display();
    let script = format!("cd {}\ntimeout 170 {CHECK}\n", w.tree.display());
    put(&w.base.join("check.sh"), &script);
    put(&w.base.join("plain"), "make other\n");
    for cmd in [
        format!("bash {at}/check.sh"),
        format!("{at}/check.sh > {at}/log 2>&1"),
        format!("cat > {at}/new <<'E'\n{HAND}\nE\nbash {at}/new"),
        format!("if true; then . \"{at}/check.sh\"; fi"),
    ] {
        let got = left(&w, &cmd);
        assert!(got.contains("scripts/gates/last-run:$PATH"), "{got}");
    }
    for cmd in [
        format!("bash {at}/plain"),
        format!("bash {at}/gone; cat {at}/check"),
        format!("bash -c 'echo {CHECK}'"),
    ] {
        assert!(ask(&w, "PreToolUse", "a1", &cmd).is_empty(), "{cmd}");
    }
    // run so, the check answers from its kept output the second time
    let run = format!("bash {at}/check.sh | grep one");
    assert_eq!(shell(&w, &run), ("one".to_owned(), 1));
    assert_eq!(shell(&w, &run), ("one".to_owned(), 1));
}
