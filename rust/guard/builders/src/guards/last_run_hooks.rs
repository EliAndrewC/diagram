// `last-run-hooks`: a builder's slow check asked again on the same code is answered from its last output, since running it whole
// again to see another part of what it printed costs minutes.
//
// BEFORE a pool builder's Bash call that runs one of [`SLOW`], the call is given `scripts/gates/last-run/` first on PATH, its own
// tree's or, in a project with none of our scripts, the running build's, whose `make` (`scripts/gates/last-run.sh`) keeps a finished run's whole output and, the same words on the same code, prints
// it with its exit code. The command's own words stand, so a pipe to another `grep` reads the kept output. AFTER the call, what was
// answered so is said in the session's context, since the pipe may hide anything the output itself says. [`TOKEN`] with a reason
// runs it again, and that run's output is the one kept. No other caller is touched: the lane's and a tier's runs always run.
//
// A RED'S WHOLE OUTPUT COMES WITH THE CALL THAT MET IT ([`red`]), whatever `tail`, `head` or `grep` kept of it: a builder that saw a part
// asked again to read the rest, a call and a turn for what was known.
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

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::Value;

use crate::guards::builder_confine_hooks::{briefed_tree_of, tree_of};
use karo_base::escape::{escape_or_refuse, Escape};
use karo_base::make::{invoked, POS};
use karo_base::state::field;
use karo_event_log::guards::event_log_hooks::own_git_dir;
use karo_hooks::protocol::{Answer, Event, Guard};
use karo_os::log::fire;
use karo_os::session::Session;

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

// The stand-in `make`, from the top of a tree or of a kept build.
const SHIM: &str = "scripts/gates/last-run/make";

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
        let mut told = Vec::new();
        let lines = lines(&tree, &id);
        if let Some(text) = said(&lines) {
            record("reminded", &text, "answered-from-last-run");
            told.push(Answer::Notice(text));
        }
        let reds = red::of(&lines);
        if reds.iter().any(|r| r.again) {
            record("reminded", cmd, "red-read-again");
        }
        if let Some(text) = red::handed(&reds, &red::printed(&event.input)) {
            record("reminded", cmd, "red-output-given");
            told.push(Answer::Notice(text));
        }
        return told;
    }
    // where neither the tree nor the running build has a stand-in, make runs itself
    // PROCESS: HOOK_AND_GUARD_BRANCH.running_build_named
    let shim = karo_os::kept_build::script(&tree, SHIM);
    let Some(shim) = shim.parent().filter(|_| shim.is_file()) else {
        return Vec::new();
    };
    let again = match escape_or_refuse(cmd, TOKEN) {
        Escape::Refused(text) => {
            record("blocked", cmd, "LAST_RUN_OK-no-reason");
            return vec![Answer::Refuse(text)];
        }
        Escape::Escaped(why) => {
            record("escaped", &why, "last-run-ok");
            " KARO_LAST_RUN_AGAIN=1"
        }
        Escape::None => "",
    };
    let mut ti = input.clone();
    ti["command"] = Value::from(format!(
        "export PATH=\"{}:$PATH\" KARO_LAST_RUN={id}{again}; {cmd}",
        shim.display()
    ));
    vec![Answer::Rewrite(ti)]
}

// The targets of the script files `cmd` runs (`bash <file>`, `source <file>`, `<file>.sh`) and of those they run, each file read once
// as it stands, and of the command's own lines, a heredoc's among them, since one call may write a script and run it. A file only
// named (`cat x.sh`) is read too, which is harmless: with the stand-in on its PATH, a command that runs no make does what it did.
fn scripted(cmd: &str, cwd: &Path) -> Vec<String> {
    let mut found = Scripts {
        dirs: vec![cwd.to_owned()],
        ..Scripts::default()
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
        // a comment runs nothing, and the tree's scripts name each other in theirs: followed, one led to ten more
        let lines = text.lines().filter(|l| !l.trim_start().starts_with('#'));
        let text = lines.collect::<Vec<_>>().join("\n");
        // line by line too: an apostrophe in a comment after a command hides what follows it from a reading of the whole
        targets.extend(invoked(&text));
        targets.extend(text.lines().flat_map(invoked));
        found.name(&text);
    }
    targets
}

// A shell or a `source` that opens its command, and the file it is given. Anywhere else the word is another command's argument: the
// `.` of `grep -c . <log>` is a pattern, and read as a `source` it had the guard parse a log of megabytes as a script (S2325).
static RAN: LazyLock<Option<Regex>> = LazyLock::new(|| {
    let name = "([^\\s\"'`();&|<>=-][^\\s\"'`();&|<>=]*)";
    let pattern = format!("(?:{POS}|`\\s*)(?:bash|sh|source|\\.)\\s+[\"'(]*{name}");
    karo_text::regex::build(&pattern).ok()
});

// The script files found so far, each once, and the directories a name is looked for in: the call's, and each a `cd` names.
#[derive(Default)]
struct Scripts {
    dirs: Vec<PathBuf>,
    files: Vec<PathBuf>,
    // the paths of `files`: a script's text can name thousands, and looking each up in the list itself took minutes
    known: HashSet<PathBuf>,
}

impl Scripts {
    // Adds what the shell text `text` names.
    fn name(&mut self, text: &str) {
        let mut last = "";
        let mut shells = false;
        // an operator may touch the name (`bash x.sh|tail -4`)
        let parts = text.split(|c: char| c.is_whitespace() || "\"'`();&|<>=".contains(c));
        for word in parts.filter(|w| !w.is_empty()) {
            if last == "cd" {
                let to = self.dirs[0].join(word);
                if !self.dirs.contains(&to) {
                    self.dirs.push(to);
                }
            } else if Path::new(word).extension().is_some_and(|e| e == "sh") {
                self.add(word);
            }
            shells |= ["bash", "sh", "source", "."].contains(&word);
            last = word;
        }
        // the pattern compiles anew in each hook's process, so only for a text that holds one of its words
        if let Some(ran) = shells.then(|| RAN.as_ref()).flatten() {
            for found in ran.captures_iter(text).map_while(Result::ok) {
                self.add(&found[1]);
            }
        }
    }

    // Adds `word` as a file of each directory, once.
    fn add(&mut self, word: &str) {
        for dir in &self.dirs {
            let file = dir.join(word);
            if self.known.insert(file.clone()) {
                self.files.push(file);
            }
        }
    }
}

// What the stand-in left for the guard of the call `id`, a line a run, read once: then gone.
fn lines(tree: &Path, id: &str) -> String {
    let file = own_git_dir(tree)
        .join("last-run")
        .join(format!("said-{id}"));
    let text = std::fs::read_to_string(&file).unwrap_or_default();
    let _ = std::fs::remove_file(&file);
    text
}

// What the call was answered from its last run, by the stand-in's lines of four words: goal, exit, when, the output's file.
fn said(text: &str) -> Option<String> {
    let runs: Vec<String> = text
        .lines()
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(|w| w.len() == 4)
        .map(|w| format!("`make {}` (exit {}, run {}): {}", w[0], w[1], w[2], w[3]))
        .collect();
    (!runs.is_empty()).then(|| {
        format!(
            "last-run: not run again - nothing changed since its last run, whose output you were given:\n  {}\nTo \
             truly run it again (a flaky test): {TOKEN}=\"<reason: 2+ words, 8+ characters>\" in the command.",
            runs.join("\n  ")
        )
    })
}

mod red;

#[cfg(test)]
mod tests;
