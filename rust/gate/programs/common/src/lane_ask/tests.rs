// A lane step asked through a launcher - its input on stdin, its reply read from the file it is given; a launcher that answers no
// reply, or cannot be started, refused with the step named.

use std::path::Path;

use l7r_base::tempdir::TempDir;
use l7r_gate_core::Reply;
use serde_json::json;

use super::{ask, reply_json, reply_of, words};

#[test]
fn a_step_s_input_goes_on_stdin_and_its_reply_comes_back() {
    let d = TempDir::new("program-lane-ask");
    let launcher = d.join("l7r-gate.sh");
    // the launcher writes its first two words, its input and where it ran as the reply's stdout to the file its last word names
    std::fs::write(
        &launcher,
        "in=$(cat)\nprintf '{\"stdout\": \"%s %s|%s|%s\", \"stderr\": \"e\", \"code\": 3}' \"$1\" \"$2\" \"${in//\\\"/}\" \"$(pwd)\" > \"$3\"\n",
    )
    .unwrap();
    let r = ask(&launcher, "before-next", &json!({"a": 1}), d.path()).unwrap();
    let here = std::fs::canonicalize(d.path()).unwrap();
    assert_eq!(
        r,
        Reply {
            stdout: format!("lane-step before-next|{{a:1}}|{}", here.display()),
            stderr: "e".to_owned(),
            code: 3
        }
    );
}

#[test]
fn a_step_that_answers_no_reply_or_cannot_start_is_refused() {
    let d = TempDir::new("program-lane-ask-bad");
    let launcher = d.join("l7r-gate.sh");
    std::fs::write(
        &launcher,
        "cat > /dev/null; echo not-json > \"$3\"; exit 4\n",
    )
    .unwrap();
    let why = ask(&launcher, "task-add", &json!({}), d.path()).unwrap_err();
    assert_eq!(
        why,
        "l7r-gate: the lane step task-add answered no reply (exit 4) (499 T38)\n"
    );
    let r = super::refused(why.clone());
    assert_eq!((r.code, r.stderr), (1, why));
    let why = ask(&launcher, "x", &json!({}), Path::new("/no/such/dir")).unwrap_err();
    assert!(why.contains("could not be asked through"), "{why}");
}

#[test]
fn a_reply_and_words_carried_as_json() {
    let r = Reply {
        stdout: "o".to_owned(),
        stderr: "e".to_owned(),
        code: 7,
    };
    assert_eq!(reply_of(&reply_json(&r)), Some(r));
    assert_eq!(reply_of(&json!({"stdout": "o"})), None);
    let v = json!({"args": ["a", 1, "b"]});
    assert_eq!(words(&v, "args"), ["a", "b"]);
    assert!(words(&v, "none").is_empty());
}

#[test]
fn the_launcher_is_the_tree_the_program_was_started_from() {
    assert!(super::launcher().ends_with("scripts/gates/l7r-gate.sh"));
}
