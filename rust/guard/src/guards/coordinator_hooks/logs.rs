//! Rule (d) `logs` of `coordinator-hooks` (461 T255; the GM 2026-11-30: "I'm continuing to see lots and lots of activity and
//! diffs in this session, even though I thought this was just supposed to be orchestration and talking to me"): a Bash SCRIPT over
//! the event logs (`.git/l7r-events`), the pool's log (`.git/builder-pool.log`) or the lane's logs (`.git/l7r-lane`) is a
//! measurement's or a read agent's, not the coordinator's - that morning the session computed the task-time and lint figures by
//! hand. A ONE-LINE READ stays free: a single line of at most `ONE_LINE_COMMANDS` commands, none of them a program interpreter.
//!
//! INVOCATIONS, NOT MENTIONS: a log is read when a command's own word names it - its quoted strings and heredoc bodies stood in for
//! by `tree::commands`, so a `make task-add TITLE="..."`, a commit message or a request.md note naming a log reads nothing - or
//! when the command runs an interpreter and names a log anywhere, its program's text among it (`python3 -c "open('...')"`, a
//! heredoc program).

use crate::shared::spelled::{command_at, name_of};
use crate::shared::tree::commands;

/// The path words that name the logs: the event logs' directory (and its `-dispatches` sibling), the pool's log, the lane's
/// directory.
const LOGS: [&str; 3] = ["l7r-events", "builder-pool.log", "l7r-lane"];

/// The most commands a one-line read runs (`tail -n 50 <log> | grep x`, `cd <clone> && tail <log>`). A GUESS knob: a third
/// command (`| sort | uniq -c`, `| cut`) is a tally, the hand computation the rule sends to a measurement.
const ONE_LINE_COMMANDS: usize = 2;

/// The programs that run a script: a read through one is a computation, whatever its length.
const INTERPRETERS: [&str; 12] = [
    "python", "python3", "awk", "gawk", "mawk", "perl", "jq", "ruby", "node", "bash", "sh", "zsh",
];

/// Whether `cmd` names a log at all: the cheap screen's words.
pub(super) fn named(cmd: &str) -> bool {
    LOGS.iter().any(|l| cmd.contains(l))
}

/// Whether a command's word is a path into a log (`.git/builder-pool.log`, `$G/l7r-events/x`): a log's name behind a `/`. A bare
/// name is a search's pattern (`grep -rn builder-pool.log rust`), a mention.
fn a_path(word: &str) -> bool {
    LOGS.iter().any(|l| word.contains(&format!("/{l}")))
}

/// Whether one simple command's command word is an interpreter, a version suffix dropped (`python3.12`).
fn interpreter(command: &str) -> bool {
    let words: Vec<&str> = command.split_whitespace().collect();
    let Some(word) = words.get(command_at(&words)) else {
        return false;
    };
    let name = name_of(word);
    let bare = name.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
    INTERPRETERS.contains(&name) || INTERPRETERS.contains(&bare)
}

/// Whether `cmd` is a script over the logs, longer than a one-line read.
pub(super) fn script(cmd: &str) -> bool {
    if !named(cmd) {
        return false;
    }
    let all = commands(cmd);
    let runs_program = all.iter().any(|c| interpreter(c));
    let reads = runs_program || all.iter().any(|c| c.split_whitespace().skip(1).any(a_path));
    reads && (runs_program || cmd.trim().contains('\n') || all.len() > ONE_LINE_COMMANDS)
}

/// The refusal, naming the two dispatches and the escape in the command.
pub(super) fn refusal(token: &str) -> String {
    format!(
        "BLOCKED: a script over the lane's logs (.git/l7r-events, .git/builder-pool.log, .git/l7r-lane) - a figure computed from \
         them is a measurement's, not the coordinating session's.\n\
         Brief one:  make builder-brief T=<task> F=<feature> KIND=measurement   or read it with an agent:  Agent(model: \"sonnet\", \
         run_in_background: true, prompt: \"<the log, what to report>\")\n\
         A one-line read stays free:  tail -n 50 <log>   or   grep <word> <log> | tail -5\n\
         Truly the coordinator's:  {token}=\"<why, two words or more>\" before the command\n"
    )
}
