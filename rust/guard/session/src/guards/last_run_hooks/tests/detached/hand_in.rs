// A hand-in outlives the call that asked for it (497 T14): 495 T29's built its tree's tools cold and was cut twice by its call's
// limit. It moves the tree itself and frees it at its end, so no edit stops it and its end is told though the tree is held no more.

use serde_json::json;

use super::super::{ask, built, put, shell, World};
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

// 497 T55: the hand-in's apply onto staging laid a script whose key left out names the one that began it had put in, and the same words
// were refused as other words (three times on 2026-12-20). The files are put as that older script left them: a name of its own for the
// run, and a knob among the words.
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
