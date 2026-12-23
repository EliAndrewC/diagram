// PROCESS: AGENT_MODEL_BY_WORK_KIND
//
// `agent-model-hooks`: an agent dispatch of a type with no file under `.claude/agents/` says which model it runs on, or is refused.
// With no `model` such an agent runs on the session's model, which may be an expensive one, and nothing says so. Only the caller knows
// which model fits the work, so the guard asks and fills in no default. There is no escape, because a dispatch that complies is always
// possible. A fork passes and is recorded: the harness ignores a model named on it.
//
// Two forms comply:
// - Reading work names `sonnet` or `haiku`. The refusal's text puts `sonnet` first, because `haiku` misread the columns of a table that
//   `sonnet` extracted exactly.
// - Judging or building work names no model and has a line `SESSION_MODEL: <what it judges or builds>` in its prompt. It then runs on the
//   session's model and follows it when that is switched. The line is owed because an omitted model may be an oversight. It is read from
//   the prompt alone, and is best not its first line: other guards read the task a dispatch serves from the description and the prompt's
//   opening (`set_down_hooks/builders.rs`, `check_bundle_hooks/own.rs`).
//
// Any other model named is refused, the session's own included, since a name does not follow the next switch. The allowed names are a
// list, so an alias the harness adds later is refused until someone decides what work it is for.
//
// A defined type whose file pins a model passes whatever the dispatch names. One whose file pins none (`builder`, [`session_type`]) runs
// on the session's model, and a model named on it is refused.
//
// The `SESSION_MODEL:` line passes only on a type measured to inherit the session's model ([`INHERITS`]). A built-in type's own
// definition can set a model, which the harness then runs whatever the prompt says. The list holds what was measured to inherit, not
// what was found pinned, so on a type nobody has probed (`web-fetch`, `claude-code-guide`, `statusline-setup`) it is refused. An unlisted
// type gets a refusal of its own, with the two routes that work for it: name `sonnet` to read, or dispatch `general-purpose` to judge or
// build. Told to send the same dispatch again with the line, it would only be refused again.

use std::path::{Path, PathBuf};

use std::sync::LazyLock;

use fancy_regex::Regex;

use l7r_base::escape::enough;
use l7r_base::log;
use l7r_base::session::Session;
use l7r_base::state::field;
use l7r_check_rounds::checks;
use l7r_hooks::protocol::{Answer, Event, Guard};

pub const GUARD: Guard = Guard {
    name: "agent-model-hooks",
    events: &["PreToolUse"],
    matcher: "Agent",
    decide,
};

// The rule the refusal states, in a file of its own. `tests/hooks/test-agent-model-hooks.sh` checks that the root `CLAUDE.md` holds the
// rule's two clauses and its `SESSION_MODEL:` line.
const RULE: &str = include_str!("agent_model_rule.txt");

// PROCESS: AGENT_MODEL_BY_WORK_KIND.reading_names_sonnet
// PROCESS: AGENT_MODEL_BY_WORK_KIND.other_names_refused
// The models an ad-hoc dispatch may name, those for reading work. Any other name is refused, as the opening comment explains.
pub(crate) const READING: [&str; 2] = ["sonnet", "haiku"];

// PROCESS: AGENT_MODEL_BY_WORK_KIND.line_on_measured_types
// The ad-hoc types that run on the session's model when none is named, the only ones the `SESSION_MODEL:` line passes on. Each was
// measured by asking an agent of that type, dispatched with no model, which model it was. `Explore` is not here: it ran on the model its
// built-in definition sets, not on the session's. A model named on the dispatch did override that definition, so `sonnet` may be named
// for an unlisted type. Names are matched exactly, as the harness spells them. A type joins the list once the same probe shows that it
// inherits.
pub(crate) const INHERITS: [&str; 3] = ["general-purpose", "Plan", "claude"];

// PROCESS: AGENT_MODEL_BY_WORK_KIND.file_decides_defined_type
// Whether the agent file `file` pins no `model:`, or pins `model: inherit`, so that its type runs on the session's model, as `builder`
// does. A file with no frontmatter, or one that cannot be read, counts as pinning one. Probed under two models, an agent of such a type
// ran on the session's model when dispatched, and on the session default or the `--model` given when started headless
// (`claude -p --agent builder`). A model named on the dispatch would override the file and stop following the session's switches, so
// [`judge`] refuses it.
pub(crate) fn session_type(file: &Path) -> bool {
    let text = std::fs::read_to_string(file).unwrap_or_default();
    let mut lines = text.lines();
    if lines.next().map(str::trim) != Some("---") {
        return false;
    }
    !lines
        .take_while(|l| l.trim() != "---")
        .filter_map(|l| l.split_once(':'))
        .any(|(k, v)| k.trim() == "model" && v.trim() != "inherit")
}

// `INHERITS` as a refusal says it: `` `general-purpose`, `Plan` and `claude` ``.
pub(crate) fn inheriting() -> String {
    let [head @ .., last] = INHERITS;
    format!("`{}` and `{last}`", head.join("`, `"))
}

// The marker's token (`workflow_hooks` reads the same token in a script's `agent()` call).
const MARKER: &str = "SESSION_MODEL";

// PROCESS: AGENT_MODEL_BY_WORK_KIND.judging_inherits_session
// The prompt's `SESSION_MODEL: <reason>` line. It must be a line of its own, so that a sentence mentioning the token decides nothing.
static MARKED: LazyLock<Regex> = LazyLock::new(|| {
    l7r_base::regex::build(r"(?m)^[ \t]*SESSION_MODEL:[ \t]*(.*)$")
        .unwrap_or_else(|e| unreachable!("{e}"))
});

// Whether `why` is a reason: it is as long as every escape's reason must be, and it is not the refusal's own placeholder
// (`<what it judges or builds ...>`) pasted back, which decides nothing and would fill the guard log with the template.
pub(crate) fn decided(why: &str) -> bool {
    enough(why) && !why.starts_with('<')
}

// The reason on the prompt's `SESSION_MODEL:` line where it is one ([`decided`]: two words and eight characters at least), else none.
fn session_model(prompt: &str) -> Option<String> {
    MARKED
        .captures_iter(prompt)
        .map_while(Result::ok)
        .filter_map(|c| c.get(1).map(|g| g.as_str().trim().to_owned()))
        .find(|why| decided(why))
}

// The tree whose `.claude/agents/` says which types are defined: the coordinating session's tree, or the session's own clone where the
// registry names none (`Session::clone_dir`); else the work tree `cwd` stands in; else `tree`'s scripts directory. The work tree is
// found by the nearest `.git`, a directory or a worktree's file, so that no git process is started for each dispatch.
fn root_of(event: &Event, session: &Session, tree: &Path) -> PathBuf {
    if let Some(clone) = session.clone_dir().filter(|c| c.is_dir()) {
        return clone.to_path_buf();
    }
    checks::clone_root(field(&event.input, "cwd")).unwrap_or_else(|| tree.join("scripts"))
}

pub(crate) fn judge(event: &Event, session: &Session, tree: &Path) -> Vec<Answer> {
    if event.tool() != "Agent" {
        return Vec::new();
    }
    let input = event.input.get("tool_input");
    let given = |key: &str| input.map_or("", |t| field(t, key));
    let kind = Some(given("subagent_type"))
        .filter(|k| !k.is_empty())
        .unwrap_or("general-purpose");
    let model = given("model");
    let note = |detail: &str, rule: &str| {
        log::fire(
            "agent-model",
            "permitted",
            detail,
            rule,
            &event.input,
            session,
        );
    };
    // PROCESS: AGENT_MODEL_BY_WORK_KIND.fork_passes
    if kind == "fork" {
        note(
            "a fork runs on its parent's model; a model on it is ignored",
            "fork-inherits",
        );
        return Vec::new();
    }
    let file = root_of(event, session, tree)
        .join(".claude/agents")
        .join(format!("{kind}.md"));
    // PROCESS: AGENT_MODEL_BY_WORK_KIND.file_decides_defined_type
    if file.is_file() && !session_type(&file) {
        note(&format!("{kind} pins its tier in its file"), "pinned-type");
        return Vec::new();
    }
    if file.is_file() {
        return session_typed(event, session, kind, model);
    }
    // PROCESS: AGENT_MODEL_BY_WORK_KIND.reading_names_sonnet
    if READING.contains(&model) {
        note(&format!("{kind} on {model}"), "model-named");
        return Vec::new();
    }
    // PROCESS: AGENT_MODEL_BY_WORK_KIND.line_on_measured_types
    if !INHERITS.contains(&kind) {
        // The type's own definition may set its model, so neither the line nor an omitted model settles what it runs on.
        let (detail, rule) = if !model.is_empty() {
            (format!("{kind} on {model}"), "judging-model-named")
        } else if session_model(given("prompt")).is_some() {
            (
                format!("{kind} marked {MARKER}, a type not measured to inherit"),
                "type-not-inheriting",
            )
        } else {
            (
                format!("{kind} dispatched with no model and no {MARKER} line"),
                "no-model",
            )
        };
        log::fire(
            "agent-model",
            "blocked",
            &detail,
            rule,
            &event.input,
            session,
        );
        return vec![Answer::Refuse(format!(
            "\n\u{1b}[1mBLOCKED: this `{kind}` agent would not run on the session's model - only {} inherit it.\u{1b}[0m\n  - to read, fetch, translate or extract, re-send it with\n        model: \"sonnet\"\n  - for anything that judges or builds, dispatch `general-purpose` instead, with NO `model` and a prompt\n    line of its own (not the first):\n        {MARKER}: <what it judges or builds, two words or more>\n",
            inheriting()
        ))];
    }
    // PROCESS: AGENT_MODEL_BY_WORK_KIND.judging_inherits_session
    // PROCESS: AGENT_MODEL_BY_WORK_KIND.undecided_refused
    // PROCESS: AGENT_MODEL_BY_WORK_KIND.other_names_refused
    let (detail, rule, head) = if model.is_empty() {
        if let Some(why) = session_model(given("prompt")) {
            note(
                &format!("{kind} on the session's model: {why}"),
                "session-model",
            );
            return Vec::new();
        }
        (
            format!("{kind} dispatched with no model and no {MARKER} line"),
            "no-model",
            format!("this `{kind}` agent names no model and carries no `{MARKER}:` line, so nobody decided what it runs on."),
        )
    } else {
        (
            format!("{kind} on {model}"),
            "judging-model-named",
            format!("this `{kind}` agent names `{model}`, which would not follow the session's model when the GM switches it - omit `model`, unless it only reads."),
        )
    };
    log::fire(
        "agent-model",
        "blocked",
        &detail,
        rule,
        &event.input,
        session,
    );
    vec![Answer::Refuse(format!(
        "\n\u{1b}[1mBLOCKED: {head}\u{1b}[0m\n{RULE}"
    ))]
}

// PROCESS: AGENT_MODEL_BY_WORK_KIND.file_decides_defined_type
// A dispatch of a defined type whose file pins no model ([`session_type`]). With no model named it runs on the session's and passes; it
// owes no `SESSION_MODEL:` line, because its file has decided. With a model named it is refused.
fn session_typed(event: &Event, session: &Session, kind: &str, model: &str) -> Vec<Answer> {
    let (verdict, detail, rule) = if model.is_empty() {
        (
            "permitted",
            format!("{kind} on the session's model: its file pins none"),
            "session-type",
        )
    } else {
        (
            "blocked",
            format!("{kind} on {model}"),
            "session-type-named",
        )
    };
    log::fire("agent-model", verdict, &detail, rule, &event.input, session);
    if model.is_empty() {
        return Vec::new();
    }
    vec![Answer::Refuse(format!(
        "\n\u{1b}[1mBLOCKED: this `{kind}` agent names `{model}`, but its file pins no model so that it runs on the session's - omit `model`.\u{1b}[0m"
    ))]
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let here = std::env::current_dir().unwrap_or_default();
    let tree = std::env::var("L7R_GUARD_TREE").map_or(here, PathBuf::from);
    judge(event, session, &tree)
}

#[cfg(test)]
mod tests;
