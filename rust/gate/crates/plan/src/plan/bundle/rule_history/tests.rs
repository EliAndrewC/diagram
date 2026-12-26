// The earlier attempts at a rule in a plan review's bundle, the gate answered by a stand-in.

use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Command, ExitStatus, Output};
use std::rc::Rc;

use super::printed;

// `f` run with the gate answered by the words it was given, or, for the rule `A.lost`, by a failure.
pub(in crate::plan) fn answered<T>(f: impl FnOnce() -> T) -> T {
    let gate = |cmd: &Command, _: &str| {
        let words: Vec<String> = cmd
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        let of = words.iter().position(|w| w == "--rule-history")?;
        let code = i32::from(words[of + 1] == "A.lost") << 8;
        Some(Output {
            status: ExitStatus::from_raw(code),
            stdout: format!("asked {}\n", words[of + 1..].join(" ")).into_bytes(),
            stderr: Vec::new(),
        })
    };
    let before = l7r_os::spawn::answering(Some(Rc::new(gate)));
    let out = f();
    l7r_os::spawn::answering(before);
    out
}

// Would catch a history that could not be read passed off as a rule never tried before; the task's files left out; and a copy of the
// histories made for the reviewer and not read.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.earlier_attempts_printed.
#[test]
fn the_history_is_read_from_its_place_and_one_that_cannot_be_says_so() {
    let (tree, copy) = (Path::new("/tree"), Path::new("/copy"));
    let files = ["src/a.rs".to_owned()];
    let of = |place, cited| answered(|| printed(tree, place, cited, &files));
    assert_eq!(of(tree, "A.one"), "asked A.one /tree src/a.rs\n");
    assert_eq!(
        of(copy, "A.one"),
        "asked --histories /copy A.one /tree src/a.rs\n"
    );
    assert!(of(tree, "A.lost").starts_with("NOT READ: `make rule-history RULE=A.lost` failed."));
}
