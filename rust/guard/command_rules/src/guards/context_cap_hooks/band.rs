// The wrap-up band: from the cap to `karo_lane_facts::context::CEILING_TOKENS` a builder may run only the steps of its stop point, where its
// brief tells it to stop building and only check its work, have it reviewed and hand it in. The cap prices new work;
// without the band it would also stop a builder with a few mechanical commands left, and the coordinating session would
// have to run them. Code still owed goes to a fresh builder.
//
// What is let through, each recorded under the rule `wrap-up` so the turns spent here can be counted:
//
// - a Read or Grep;
// - a Bash command whose every simple command is `make` of a stop point's target ([`MAKE`]), `git status`, `git diff`,
//   `git log`, `cp`, or a program that only reads ([`reads`]). Each redirect and copy must land under `/tmp` or in a file the
//   cap's exit allows, the handoff or the report: either can write a source file as well as a Write can. The hand-in's own
//   command ends in the copy that puts the report in place (S2543);
// - the one plan review's dispatch, as `make decide` and `make plan-delta` print it;
// - an Edit of the builder's own plan section ([`plan`]).
//
// The commands are read by `karo_tree_walk::tree::commands`, so a `make decide` inside quotes or a heredoc is not taken
// for a command. The handoff's own Write is the cap's exit, judged before the band. Everything else is refused, the
// refusal saying what is still allowed.

use serde_json::Value;

use karo_base::make::invoked;
use karo_base::state::field;
use karo_text::spelled::{command_at, name_of};
use karo_tree_walk::tree::{command_head, commands, shown, walk};

// The make targets of a stop point: the decision and its review, the wait for that review's reply, filing and
// withdrawing a task found, a builder's own checks (`builder-checks`), the hand-in, and the record that a refused dispatch
// is not owed, which the turn's end asks for (`pair_hooks/dropped.rs`). No claims command: the promotion asks them (516 T19).
pub(super) const MAKE: &[&str] = &[
    "decide",
    "plan-delta",
    "wait-reply",
    "plan-verdict",
    "task-add",
    "task-withdraw",
    "builder-checks",
    "builder-done",
    "dispatch-dropped",
];

// The plan reviewers and their prompt's opening.
const REVIEWERS: [&str; 3] = ["plan-review", "spec-fidelity", "rule-check"];
const REVIEW: &str = "MODE 4: PLAN REVIEW";

// Where a call stands, for its redirects: its cwd, the home `~` names, and whether a path is one the cap's exit allows.
pub(super) struct At<'a> {
    pub cwd: Option<&'a str>,
    pub home: &'a str,
    pub handoff: &'a dyn Fn(&str) -> bool,
    // What the brief says the builder owns, for an Edit of its own plan section; None where the brief holds no marker.
    pub own: Option<&'a plan::Own>,
}

// Where a redirect or a copy may land in the band beside the files the cap's exit allows. The session's scratchpad is under it.
const SCRATCH: &str = "/tmp/";

// What the band says of one call.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Band {
    // A stop point's step: let through; the string is what the log records.
    Allowed(String),
    // Anything else: refused, naming what.
    Refused(String),
}

// The band's verdict on a call of `tool` with `ti`.
// PROCESS: BUILDER_CONTEXT_CAP.wrap_up_band
pub(super) fn judge(tool: &str, ti: &Value, at: &At) -> Band {
    match tool {
        "Read" | "Grep" => Band::Allowed(tool.to_owned()),
        "Agent" | "Task" => {
            let kind = field(ti, "subagent_type");
            if REVIEWERS.contains(&kind) && field(ti, "prompt").trim_start().starts_with(REVIEW) {
                Band::Allowed("the plan review's dispatch".to_owned())
            } else {
                Band::Refused(format!("a dispatch of `{kind}`"))
            }
        }
        "Bash" => bash(field(ti, "command"), at),
        "Write" => Band::Refused(format!("a Write of {}", field(ti, "file_path"))),
        "Edit" if at.own.is_some_and(|own| plan::own_section(ti, own)) => {
            Band::Allowed("an Edit of its own plan section".to_owned())
        }
        "Edit" => Band::Refused(format!("an Edit of {}", field(ti, "file_path"))),
        _ => Band::Refused(format!("a {tool} call")),
    }
}

// A Bash command passes where the band runs each of its simple commands, each make target is a stop point's, and each
// redirect or copy lands under `/tmp` or in a file the cap's exit allows.
fn bash(cmd: &str, at: &At) -> Band {
    let cmds = commands(cmd);
    if cmds.is_empty() {
        return Band::Refused("an empty command".to_owned());
    }
    for c in &cmds {
        let head = command_head(c);
        let words: Vec<&str> = head.split_whitespace().collect();
        let at = command_at(&words);
        let program = words.get(at).map_or("", |w| name_of(w));
        // Where a redirect or a copy lands is judged below, once for the whole command.
        let ok = match program {
            // `make`'s targets are judged below; the empty name is a command of `VAR=value` words alone.
            "make" | "cp" | "" => true,
            "git" => git_reads(&words[at + 1..]),
            // The words are read as the command wrote them, quotes and all: the reader needs to see what was quoted.
            _ => reads::reads(&shown(&head)),
        };
        if !ok {
            return Band::Refused(format!("`{}`", shown(&head)));
        }
    }
    let goals = invoked(cmd);
    if let Some(goal) = goals.iter().find(|g| !MAKE.contains(&g.as_str())) {
        return Band::Refused(format!("make {goal}"));
    }
    if let Some(what) = misplaced(cmd, at) {
        return Band::Refused(what);
    }
    // Cut to 120 characters for the log.
    let head: String = command_head(&cmds.join("; ")).chars().take(120).collect();
    Band::Allowed(shown(&head))
}

// The first redirect or copy of `cmd` landing neither under `/tmp` nor in a file the cap's exit allows, named for the refusal.
// The walk reports `2>&1` and `> /dev/null` as no write; `make`'s own write is no redirect and is the stop point's.
fn misplaced(cmd: &str, at: &At) -> Option<String> {
    let found = walk(cmd, at.cwd, "", at.home).targets;
    let t = found
        .into_iter()
        .filter(|t| t.redirect || copies(&t.head))
        .find(|t| {
            !t.path
                .as_deref()
                .is_some_and(|p| p.starts_with(SCRATCH) || (at.handoff)(p))
        })?;
    let what = if t.redirect { "redirect" } else { "copy" };
    let place = t
        .path
        .unwrap_or_else(|| "a place the guard cannot resolve".to_owned());
    Some(format!(
        "a {what} writing {place} (in the band a {what} lands only under /tmp, in the handoff or in the report)"
    ))
}

// Whether the simple command `head` is a `cp`.
fn copies(head: &str) -> bool {
    let words: Vec<&str> = head.split_whitespace().collect();
    words
        .get(command_at(&words))
        .is_some_and(|w| name_of(w) == "cp")
}

// `git`'s words after it: `-C <path>`, `-c <k=v>` and `--no-pager` read past, then `status`, `diff` or `log`, no `--output`.
fn git_reads(rest: &[&str]) -> bool {
    let mut at = 0;
    while let Some(w) = rest.get(at) {
        match *w {
            "-C" | "-c" => at += 2,
            "--no-pager" => at += 1,
            _ => break,
        }
    }
    rest.get(at)
        .is_some_and(|sub| ["status", "diff", "log"].contains(sub))
        && !rest.iter().any(|w| w.starts_with("--output"))
}

pub(super) mod plan;
mod reads;

#[cfg(test)]
mod tests;
