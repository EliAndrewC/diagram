//! PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.log_scripts` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
//! Rule `COORDINATOR_ONLY_ORCHESTRATES.log_scripts`, `logs` of `coordinator-hooks` (461 T255; the GM 2026-11-30: "I'm continuing to see lots and lots of activity and
//! diffs in this session, even though I thought this was just supposed to be orchestration and talking to me"): a Bash SCRIPT over
//! the event logs (`.git/l7r-events`), the pool's log (`.git/builder-pool.log`) or the lane's logs (`.git/l7r-lane`) is a
//! measurement's or a read agent's, not the coordinator's - that morning the session computed the task-time and lint figures by
//! hand. A ONE-LINE READ stays free: ONE pipeline reading the logs, of at most `ONE_LINE_COMMANDS` commands, no interpreter in
//! the command and no loop over them - WHEREVER IT SITS in the command (461 T260: the coordinator's hourly heartbeat, a `tail -n 3`
//! of the lane's log among `git log`s and a `git rev-list`, was refused as a script by the whole command's count and lines).
//!
//! INVOCATIONS, NOT MENTIONS: a log is read when a command's own word names it - its quoted strings and heredoc bodies stood in for
//! by `tree::commands`, so a `make task-add TITLE="..."`, a commit message or a request.md note naming a log reads nothing - or
//! when the command runs an interpreter and names a log anywhere, its program's text among it (`python3 -c "open('...')"`, a
//! heredoc program).

use crate::shared::spelled::{command_at, name_of};
use crate::shared::tree::{commands, fed};

/// The path words that name the logs: the event logs' directory (and its `-dispatches` sibling), the pool's log, the lane's
/// directory.
const LOGS: [&str; 3] = ["l7r-events", "builder-pool.log", "l7r-lane"];

/// The most commands the one pipeline reading a log runs (`tail -n 50 <log> | grep x`). A GUESS knob: a third command (`| sort |
/// uniq -c`, `| cut -f2`) is a tally, the hand computation the rule sends to a measurement - but a cut of the shown lines' width
/// (`| cut -c1-200`, `| head -c 600`) shows the same read, so it is not counted (461 T260).
/// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.log_scripts` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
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

/// The words that open or close a shell loop: a log read inside one is a computation over its lines or files.
const LOOPS: [&str; 5] = ["for", "while", "until", "do", "done"];

/// Whether one simple command reads a log by a word of its own: a path into one, past its command word, not an assignment's value
/// (`make task-add TITLE="... .git/l7r-lane/x ..."` names it, reads nothing).
fn reads_log(command: &str) -> bool {
    command.split_whitespace().skip(1).any(|w| {
        let assigned = w.split_once('=').is_some_and(|(k, _)| {
            !k.is_empty() && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        });
        !assigned && a_path(w)
    })
}

/// Whether one simple command only cuts the width of the lines it is shown (`cut -c1-200`, `head -c 600`).
fn width_cut(command: &str) -> bool {
    let words: Vec<&str> = command.split_whitespace().collect();
    match words.first().map(|w| name_of(w)) {
        Some("cut") => words[1..]
            .iter()
            .all(|w| w.starts_with("-c") || w.starts_with("--characters")),
        Some("head") => words[1..].first().is_some_and(|w| w.starts_with("-c")),
        _ => false,
    }
}

/// Whether `cmd` is a script over the logs, longer than a one-line read.
/// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.log_scripts` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
pub(super) fn script(cmd: &str) -> bool {
    if !named(cmd) {
        return false;
    }
    let all = commands(cmd);
    if all.iter().any(|c| interpreter(c)) {
        return true;
    }
    // the command's pipelines: a command a pipe feeds joins the one before it
    let mut pipes: Vec<Vec<String>> = Vec::new();
    for (c, from) in fed(cmd) {
        match (pipes.last_mut(), from) {
            (Some(pipe), Some(_)) => pipe.push(c),
            _ => pipes.push(vec![c]),
        }
    }
    let reading: Vec<&Vec<String>> = pipes
        .iter()
        .filter(|p| p.iter().any(|c| reads_log(c)))
        .collect();
    let looped = |p: &&Vec<String>| {
        p.iter().any(|c| {
            let words: Vec<&str> = c.split_whitespace().collect();
            words.first().is_some_and(|w| LOOPS.contains(w))
        })
    };
    match reading[..] {
        [] => false,
        [one] => looped(&one) || one.iter().filter(|c| !width_cut(c)).count() > ONE_LINE_COMMANDS,
        _ => true,
    }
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
