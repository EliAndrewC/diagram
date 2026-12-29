// THE LAST CHECK A HELD TREE KEEPS, told to the builder briefed again in it, which would otherwise run a green check of the same
// code whole again. It is given the check's exact command, exit, end and output. For a green of the first tier whose code stands,
// it is also told that the hand-in is next or, where the builder before it left work open (`super::last_words`), that the work
// is.
//
// `scripts/gates/last-run.sh --last`, the tree's own or the running build's, reads it in the tree, since that script alone knows what a kept output answers for. It is
// asked only for checks since the task took the tree: an earlier one is another task's.

use std::path::Path;
use std::process::Command;

// PROCESS: CHECK_OUTLIVES_ITS_CALL.resumed_builder_told
// The `LAST CHECK:` line of `tree`, held since `since`, where the builder before left work `open` or not; empty where the tree
// keeps no check or cannot say.
pub(super) fn line(tree: &Path, since: &str, open: bool) -> String {
    let since = karo_os::iso::parse(since).unwrap_or(0.0);
    let script = karo_os::kept_build::script(tree, "scripts/gates/last-run.sh");
    let mut ask = Command::new("bash");
    ask.arg(script).args(["--last", &since.to_string()]);
    ask.current_dir(tree);
    // a hook's own git names would read another tree
    ask.env_remove("GIT_DIR").env_remove("GIT_WORK_TREE");
    let out = karo_gate_core::spawn::output(&mut ask)
        .ok()
        .filter(|o| o.status.success());
    let said = out.map(|o| String::from_utf8_lossy(&o.stdout).into_owned());
    worded(said.unwrap_or_default().trim_end(), open)
}

// [`line`] from what the script said: goals, exit, end, whether the code stands, output and command, a tab between each.
fn worded(said: &str, open: bool) -> String {
    let fields: Vec<&str> = said.split('\t').collect();
    let [goals, exit, at, code, log, cmd] = fields[..] else {
        return String::new();
    };
    let (green, moved) = (exit == "0", code == "moved");
    let color = if green { "GREEN" } else { "RED" };
    let next = match (green, moved) {
        (false, true) => format!("read its output first: {log}; the code has moved since"),
        (false, false) => format!("read its output first: {log}; the code has not moved since, so the same command prints it again"),
        (true, true) => "the code has moved since: ask it again, in these words, once your edits are done".to_owned(),
        (true, false) if !goals.contains("-checks") => {
            "the code has not moved since, but it is a part of the first tier: `make builder-checks` is still owed".to_owned()
        }
        (true, false) => {
            let beside = if code == "beside" {
                " (only specs/, docs/, a crate's notes or the base with develop moved: the hand-in reads them)"
            } else {
                ""
            };
            let next = if open {
                "run it again only once you have edited code: the builder before you left work open, so finish that first"
            } else {
                "run no check again: hand in next, its plan review CLEAR where one is asked"
            };
            format!("the code has not moved since{beside}, so {next}")
        }
    };
    format!("LAST CHECK: `{cmd}` ended {color} (exit {exit}) at {at} - {next}.\n")
}
