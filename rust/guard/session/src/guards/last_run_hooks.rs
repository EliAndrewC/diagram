// `last-run-hooks` (489 T86; the GM 2026-12-18: "if we run the slow command a second time, then we probably do something in a hook,
// like change the command to instead just print the output from the previous time, and then also pass information to the session using
// that separate channel"): A BUILDER'S SLOW CHECK ASKED AGAIN ON THE SAME CODE IS ANSWERED FROM ITS LAST OUTPUT.
//
// BEFORE a pool builder's Bash call that runs one of [`SLOW`], the call is given its own tree's `scripts/gates/last-run/` first on
// PATH, whose `make` (`scripts/gates/last-run.sh`) keeps a finished run's whole output and, the same words on the same code, prints
// it with its exit code. The command's own words stand, so a pipe to another `grep` reads the kept output. AFTER the call, what was
// answered so is said in the session's context, since the pipe may hide anything the output itself says. [`TOKEN`] with a reason
// runs it again, and that run's output is the one kept. No other caller is touched: the lane's and a tier's runs always run.
//
// WHY (docs/records/measurements/2026-12-18/489-t86-no-edit-reruns/results.md): a builder piped a 7-minute red `make builder-checks`
// through a `grep` that hid the red, and ran it twice more to see it. Most same-command reruns follow a run the 10-minute limit cut:
// the stand-in's check outlives its call, and the same command again follows it to its end (489 T68).
//
// A HAND-IN IS RUN SO TOO ([`HAND_IN`], 497 T14): 495 T29's was cut twice by its call's limit. It is followed, never answered from a
// kept output. Its release takes the tree from the registry, so its tree is then the brief's: the next ask is told how it ended.
//
// SO ARE THE PLAN REVIEW'S TWO ASKS, `decide` AND `plan-delta` (497 T64): each builds the tree's own `l7r-gate` first, and in b6 on
// 2026-12-20 (495 T59) four `timeout 170` calls of them, up to 172 s, were killed while it built, nothing carrying the build on. They
// write nothing the key reads (their bundles go under `/tmp/l7r-check`), so the same words on the same plan are answered as a check's.
// SO IS `process-refs` (500 T89), whose tree's tool is built first too: 6 of 57 calls of it alone took 165 s or more, 2026-12-19 to 22.
//
// A CHECK IN A SCRIPT FILE IS READ THERE ([`scripted`], 500 T89): 498 T06, 500 T58 and T59 moved a hand-in into a file of their own and
// ran `bash <file>`, words that name no target, so make ran bare and each `timeout 170` killed it. The hand-in's recipe puts itself
// under the stand-in besides, for a way of asking no command shows.
// GUARD_EDIT_OK: 489 T86 - adding a guard, a slow check asked again answered from its last output
// GUARD_EDIT_OK: 497 T14 - a hand-in outlives its call as a check does, no refusal changed
// GUARD_EDIT_OK: 497 T64 - make decide and make plan-delta outlive their call as a check does, no refusal changed
// GUARD_EDIT_OK: 500 T89 - a slow check run from a script file outlives its call as one typed does, no refusal changed

use std::path::Path;

use serde_json::Value;

use crate::guards::builder_confine_hooks::{briefed_tree_of, tree_of};
use l7r_base::escape::{escape_or_refuse, Escape};
use l7r_base::log::fire;
use l7r_base::make::invoked;
use l7r_base::session::Session;
use l7r_base::state::field;
use l7r_event_log::guards::event_log_hooks::own_git_dir;
use l7r_hooks::protocol::{Answer, Event, Guard};

// The guard.
pub const GUARD: Guard = Guard {
    name: "last-run-hooks",
    events: &["PreToolUse", "PostToolUse", "PostToolUseFailure"],
    matcher: "Bash",
    decide,
};

// The make targets run so: `last-run.sh`'s GOALS.
pub(crate) const SLOW: [&str; 7] = [
    "builder-checks",
    "crate-checks",
    "rust-test",
    HAND_IN,
    "decide",
    "plan-delta",
    "process-refs",
];

// The hand-in's target.
const HAND_IN: &str = "builder-done";

// The escape's token, in the command.
pub(crate) const TOKEN: &str = "LAST_RUN_OK";

// The stand-in `make`'s directory in a tree.
const SHIM: &str = "scripts/gates/last-run";

pub(crate) fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let null = Value::Null;
    let input = event.input.get("tool_input").unwrap_or(&null);
    let cmd = field(input, "command");
    // the command's words first: a call that names no script reads no file
    let mut targets = invoked(cmd);
    if !targets.iter().any(|t| SLOW.contains(&t.as_str())) {
        targets = scripted(cmd, Path::new(field(&event.input, "cwd")));
    }
    if !targets.iter().any(|t| SLOW.contains(&t.as_str())) {
        return Vec::new();
    }
    let id: String = field(&event.input, "tool_use_id")
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect();
    let tree = if targets.iter().any(|t| t == HAND_IN) {
        briefed_tree_of(&event.input)
    } else {
        tree_of(&event.input)
    };
    let Some(tree) = tree.filter(|_| !id.is_empty()) else {
        return Vec::new();
    };
    let record = |what: &str, detail: &str, rule: &str| {
        fire("last-run", what, detail, rule, &event.input, session);
    };
    if event.name != "PreToolUse" {
        let said = said(&tree, &id);
        if let Some(text) = &said {
            record("reminded", text, "answered-from-last-run");
        }
        return said.into_iter().map(Answer::Notice).collect();
    }
    // a tree from before the stand-in runs make itself
    if !tree.join(SHIM).join("make").is_file() {
        return Vec::new();
    }
    let again = match escape_or_refuse(cmd, TOKEN) {
        Escape::Refused(text) => {
            record("blocked", cmd, "LAST_RUN_OK-no-reason");
            return vec![Answer::Refuse(text)];
        }
        Escape::Escaped(why) => {
            record("escaped", &why, "last-run-ok");
            " L7R_LAST_RUN_AGAIN=1"
        }
        Escape::None => "",
    };
    let mut ti = input.clone();
    ti["command"] = Value::from(format!(
        "export PATH=\"{}/{SHIM}:$PATH\" L7R_LAST_RUN={id}{again}; {cmd}",
        tree.display()
    ));
    vec![Answer::Rewrite(ti)]
}

// The targets of the script files `cmd` runs (`bash <file>`, `source <file>`, `<file>.sh`), read from `cwd`: of each file as it stands,
// and of the command's own lines, a heredoc's among them, since one call may write a script and run it. A file only named (`cat x.sh`)
// is read too: the stand-in on its PATH changes nothing.
fn scripted(cmd: &str, cwd: &Path) -> Vec<String> {
    let mut last = "";
    let mut files = Vec::new();
    for word in cmd.split_whitespace() {
        let word = word.trim_matches(|c| "\"'();&|".contains(c));
        let ran = ["bash", "sh", "source", "."].contains(&last) && !word.starts_with('-');
        if ran || Path::new(word).extension().is_some_and(|e| e == "sh") {
            files.push(cwd.join(word));
        }
        last = word;
    }
    if files.is_empty() {
        return Vec::new();
    }
    let mut targets: Vec<String> = cmd.lines().flat_map(invoked).collect();
    for file in files.iter().filter(|f| f.is_file()) {
        targets.extend(invoked(&std::fs::read_to_string(file).unwrap_or_default()));
    }
    targets
}

// What the call `id` was answered from its last run, said once: its stand-in's lines (goal, code, when, the output's file), then gone.
fn said(tree: &Path, id: &str) -> Option<String> {
    let file = own_git_dir(tree)
        .join("last-run")
        .join(format!("said-{id}"));
    let text = std::fs::read_to_string(&file).ok()?;
    let _ = std::fs::remove_file(&file);
    let runs: Vec<String> = text
        .lines()
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(|w| w.len() == 4)
        .map(|w| format!("`make {}` (exit {}, run {}): {}", w[0], w[1], w[2], w[3]))
        .collect();
    (!runs.is_empty()).then(|| {
        format!(
            "last-run: not run again - nothing changed since the last run of the same command, so you were given its output:\n  {}\nFor \
             another detail, grep that file. To truly run it again (a flaky test): {TOKEN}=\"<reason>\" in the command.",
            runs.join("\n  ")
        )
    })
}

#[cfg(test)]
mod tests;
