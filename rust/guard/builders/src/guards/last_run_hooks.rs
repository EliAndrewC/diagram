// `last-run-hooks`: a builder's slow check asked again on the same code is answered from its last output, since running it whole
// again to see another part of what it printed costs minutes.
//
// BEFORE a pool builder's Bash call that runs one of [`SLOW`], the call is given its own tree's `scripts/gates/last-run/` first on
// PATH, whose `make` (`scripts/gates/last-run.sh`) keeps a finished run's whole output and, the same words on the same code, prints
// it with its exit code. The command's own words stand, so a pipe to another `grep` reads the kept output. AFTER the call, what was
// answered so is said in the session's context, since the pipe may hide anything the output itself says. [`TOKEN`] with a reason
// runs it again, and that run's output is the one kept. No other caller is touched: the lane's and a tier's runs always run.
//
// The stand-in's check also outlives its call, which the harness stops at 10 minutes: the same command again follows the run already
// under way to its end.
//
// A HAND-IN IS RUN SO TOO ([`HAND_IN`]), since it can outlast its call's limit as a check does. It is followed, never answered from
// a kept output. Its release takes the tree from the registry, so its tree is read from the builder's brief: the next ask can still
// be told how it ended.
//
// THE PLAN REVIEW'S TWO ASKS, `decide` AND `plan-delta`, AND `process-refs` ARE RUN AS CHECKS ARE, kept output and all: each builds the
// tree's own tool first, which can take longer than the call that asked, and without the stand-in nothing would carry that build on.
// `decide` and `plan-delta` write nothing that the stand-in compares, so the same words on the same plan are answered from the kept
// output.
//
// ONE GUARD'S SUITE, `guard-messages SUITE=`, IS FOLLOWED TOO, since it can wait for a compiler place longer than its call. The stand-in
// never answers it from a kept output, and leaves the target's other forms to make.
//
// A CHECK IN A SCRIPT FILE IS READ THERE ([`scripted`]): `bash <file>` names no target, so make would run bare and die with its
// call. So is one in a script which that script runs. The hand-in's recipe puts itself under the stand-in besides, for a way of
// asking no command shows.

use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::guards::builder_confine_hooks::{briefed_tree_of, tree_of};
use l7r_base::escape::{escape_or_refuse, Escape};
use l7r_base::make::invoked;
use l7r_base::state::field;
use l7r_event_log::guards::event_log_hooks::own_git_dir;
use l7r_hooks::protocol::{Answer, Event, Guard};
use l7r_os::log::fire;
use l7r_os::session::Session;

// The guard.
pub const GUARD: Guard = Guard {
    name: "last-run-hooks",
    events: &["PreToolUse", "PostToolUse", "PostToolUseFailure"],
    matcher: "Bash",
    decide,
};

// PROCESS: CHECK_OUTLIVES_ITS_CALL.run_followed_not_restarted
// The make targets run so: `last-run.sh`'s GOALS.
pub(crate) const SLOW: &[&str] = &[
    "builder-checks",
    "crate-checks",
    "rust-test",
    HAND_IN,
    "decide",
    "plan-delta",
    "process-refs",
    "guard-messages",
];

// PROCESS: CHECK_OUTLIVES_ITS_CALL.hand_in_followed
// The hand-in's target.
const HAND_IN: &str = "builder-done";

// PROCESS: EXPENSIVE_RUN_NOT_REPEATED.last_output_answers
// The escape's token, in the command.
pub(crate) const TOKEN: &str = "LAST_RUN_OK";

// The stand-in `make`'s directory in a tree.
const SHIM: &str = "scripts/gates/last-run";

pub(crate) fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let null = Value::Null;
    let input = event.input.get("tool_input").unwrap_or(&null);
    let cmd = field(input, "command");
    // the command's own words first, so that a call that names a slow check itself reads no script file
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
    // a tree whose commit has no stand-in runs make itself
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

// The targets of the script files `cmd` runs (`bash <file>`, `source <file>`, `<file>.sh`) and of those they run, each file read once
// as it stands, and of the command's own lines, a heredoc's among them, since one call may write a script and run it. A file only
// named (`cat x.sh`) is read too, which is harmless: with the stand-in on its PATH, a command that runs no make does what it did.
fn scripted(cmd: &str, cwd: &Path) -> Vec<String> {
    let mut found = Scripts {
        dirs: vec![cwd.to_owned()],
        files: Vec::new(),
    };
    found.name(cmd);
    if found.files.is_empty() {
        return Vec::new();
    }
    let mut targets: Vec<String> = cmd.lines().flat_map(invoked).collect();
    let mut at = 0;
    while let Some(file) = found.files.get(at).cloned() {
        at += 1;
        // a device or a pipe is never read: it may not end
        if !file.is_file() {
            continue;
        }
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        // line by line too: an apostrophe in a comment hides what follows it from a reading of the whole
        targets.extend(invoked(&text));
        targets.extend(text.lines().flat_map(invoked));
        found.name(&text);
    }
    targets
}

// The script files found so far, each once, and the directories a name is looked for in: the call's, and each a `cd` names.
struct Scripts {
    dirs: Vec<PathBuf>,
    files: Vec<PathBuf>,
}

impl Scripts {
    // Adds what the shell text `text` names.
    fn name(&mut self, text: &str) {
        let mut last = "";
        // an operator may touch the name (`bash x.sh|tail -4`)
        let parts = text.split(|c: char| c.is_whitespace() || "\"'`();&|<>=".contains(c));
        for word in parts.filter(|w| !w.is_empty()) {
            let ran = ["bash", "sh", "source", "."].contains(&last) && !word.starts_with('-');
            if last == "cd" {
                let to = self.dirs[0].join(word);
                add(&mut self.dirs, to);
            } else if ran || Path::new(word).extension().is_some_and(|e| e == "sh") {
                for dir in &self.dirs {
                    add(&mut self.files, dir.join(word));
                }
            }
            last = word;
        }
    }
}

// `path` at the end of `list`, once.
fn add(list: &mut Vec<PathBuf>, path: PathBuf) {
    if !list.contains(&path) {
        list.push(path);
    }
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
             another detail, grep that file. To truly run it again (a flaky test): {TOKEN}=\"<reason: 2+ words, 8+ characters>\" in the command.",
            runs.join("\n  ")
        )
    })
}

#[cfg(test)]
mod tests;
