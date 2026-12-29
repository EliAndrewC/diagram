// `check-bundle-hooks`: a record check reads a BUNDLE, not the repository, since reading a file of the repository attaches every
// `CLAUDE.md` above that file, about 28,000 tokens a check. A dispatch of a record check whose prompt names a repository file and no
// bundle is refused with the `make check-bundle` command for what it names; one whose bundle does not owe that check is refused too; and
// each first waits on its task's decisions. Every Agent dispatch let through is then put to the check state, which counts the checks it
// knows and may refuse one; a `work-budget` or `quote-check` goes past a count of this project's own first (`budget`, `fixloop`).

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::{json, Value};

use l7r_base::escape;
use l7r_base::state::field;
use l7r_check_rounds::checks::handle;
use l7r_event_log::own;
use l7r_hooks::protocol::{timing, Answer, Event, Guard, OnPass};
use l7r_os::iso::now;
use l7r_os::log;
use l7r_os::session::Session;
use l7r_os::tool::{ask, ask_gate};
use l7r_text::layout;

mod budget;
mod fixloop;

// The guard.
pub const GUARD: Guard = Guard {
    name: "check-bundle-hooks",
    events: &["PreToolUse"],
    matcher: "Agent",
    decide,
};

const NAME: &str = "check-bundle";
// The checks whose contract reads a bundle (`.claude/agents/<name>.md`, "Read the BUNDLE").
// PROCESS: RECORD_CHECKS_OWED_BY_WORDS.bundle_not_repository
const CHECKS: &[&str] = &[
    "quote-check",
    "record-format",
    "source-applicability",
    "source-reader",
    "record-style",
    "translation-check",
    "intro-check",
    "impl-drift",
    "modal-form",
    "modal-research",
    "modal-depiction",
];
const MODALS: [&str; 3] = ["modal-form", "modal-research", "modal-depiction"];

fn re(pattern: &str) -> Regex {
    l7r_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

static DECIDE_OK: LazyLock<Regex> = LazyLock::new(|| re(r#"\bDECIDE_OK="([^"]*)""#));
static BUNDLE_NAMED: LazyLock<Regex> =
    LazyLock::new(|| re(r#"[^\s`"]*/MANIFEST\.md|/tmp/l7r-check/[^\s`")]+"#));
static CHECK_BUNDLE_OK: LazyLock<Regex> = LazyLock::new(|| re(r#"CHECK_BUNDLE_OK="([^"]*)""#));
static CHECK_NOT_OWED_OK: LazyLock<Regex> = LazyLock::new(|| re(r#"CHECK_NOT_OWED_OK="([^"]*)""#));
static MANIFESTS: LazyLock<Regex> = LazyLock::new(|| re(r#"(/[^\s`"<>)]*MANIFEST\.md)"#));
static OWED_LINE: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^owed-checks: *(.*)$"));
// A repository's research path, read whole with its tree's prefix where it has one: `/diagram/.clones/<name>/` or
// `/diagram/.worktrees/<role>/`, the two directories the layout resolver knows trees under.
static REPO_PATHS: LazyLock<Regex> = LazyLock::new(|| {
    let trees = [layout::CLONES, layout::WORKTREES].map(|d| d.replace('.', r"\."));
    re(&format!(
        r#"(?<![\w.-])(?:/diagram(?:/(?:{})/[\w.-]+)?/)?research/[^\s`"<>)]+"#,
        trees.join("|")
    ))
});
static QUESTION: LazyLock<Regex> = LazyLock::new(|| re(r"research/questions/(\d{4})-[^/]*\.html$"));
static WORK_CITED: LazyLock<Regex> =
    LazyLock::new(|| re(r"research/sources/010-works-cited/(?:\d+/)?\d+-([a-z0-9-]+)\.html$"));

fn fire(
    event: &Event,
    kind: &str,
    detail: &str,
    rule: &str,
    context: Option<&str>,
    session: &Session,
) {
    let _ = log::write(&log::Entry {
        guard: NAME,
        event: kind,
        detail,
        rule,
        context: context.map(|c| json!(c)),
        input: &event.input,
        session_name: &session.name(),
    });
}

fn capture(pattern: &Regex, text: &str) -> Option<String> {
    pattern
        .captures(text)
        .ok()
        .flatten()
        .and_then(|c| c.get(1).map(|g| g.as_str().to_owned()))
}

fn git_root(cwd: &str, here: &Path) -> String {
    let at = if cwd.is_empty() { "." } else { cwd };
    ask(here, "git", &["-C", at, "rev-parse", "--show-toplevel"], "")
        .out
        .trim()
        .to_owned()
}

// PROCESS: CHECKS_DECIDE_THEN_FREEZE.decided_first
// DECIDE FIRST: a check waits for ITS OWN task's decisions' verdict. The task is the one its words, its builder or its page session's
// brief name (`l7r_event_log::own`), asked of the gate as `plan decided <root> <feature> <task>`. The clone's one mark names whichever task started
// last, so it is asked only where none of these names a task. The refusal, or None; an escape is logged here.
fn decide_first(
    event: &Event,
    session: &Session,
    atype: &str,
    prompt: &str,
    here: &Path,
    tree: &Path,
) -> Option<Answer> {
    if let Some(why) = escape::given(&DECIDE_OK, prompt).filter(|w| escape::enough(w)) {
        fire(event, "escaped", &why, "decide-ok", None, session);
        return None;
    }
    let root = git_root(field(&event.input, "cwd"), here);
    if root.is_empty() {
        return None;
    }
    let gate = tree.join("scripts/gates/l7r-gate.sh");
    let said = own::undecided(&event.input, Path::new(&root), |args| {
        own::refusal(&ask_gate(here, &gate, args, ""))
    })?;
    let named = BUNDLE_NAMED
        .find(prompt)
        .ok()
        .flatten()
        .map_or("its prompt", |m| m.as_str());
    // The refusal cites no spec and no file: its reader needs what to do, not where the check is written.
    let line = format!("{atype} on {named}: decide first - {said}");
    fire(
        event,
        "blocked",
        "dispatch",
        "decide-first",
        Some(&line),
        session,
    );
    Some(Answer::Refuse(format!(
        "\nBLOCKED: {line}\n(or DECIDE_OK=\"<reason: 2+ words, 8+ characters>\" in the prompt)\n"
    )))
}

// A check the bundle owes, or what its MANIFEST owes instead: `Some((manifest, owes))` when `atype` is not owed, the MANIFEST's words.
// PROCESS: RECORD_CHECKS_OWED_BY_WORDS.unowed_dispatch_refused
fn not_owed_on(atype: &str, prompt: &str) -> Option<(String, String)> {
    if atype == "record-style" {
        return None;
    }
    for path in MANIFESTS
        .captures_iter(prompt)
        .map_while(Result::ok)
        .map(|c| c[1].to_owned())
    {
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let owed = capture(&OWED_LINE, &text);
        if owed
            .as_deref()
            .is_none_or(|o| !o.split_whitespace().any(|c| c == atype))
        {
            let listed = owed.map_or_else(
                || format!("(none - an old bundle; build it again: {})", bundle_command(atype)),
                |o| format!("{}\nA check is owed only where the words it reads changed (`make record-owed` lists every unit).", o.trim()),
            );
            return Some((path, listed));
        }
    }
    None
}

fn not_owed_refusal(
    event: &Event,
    session: &Session,
    atype: &str,
    mp: &str,
    owes: &str,
) -> Vec<Answer> {
    fire(
        event,
        "blocked",
        &format!("{atype} not owed on {mp}"),
        "not-owed",
        None,
        session,
    );
    vec![Answer::Refuse(format!(
        "\nBLOCKED: `{atype}` is not owed on this bundle.\nIts MANIFEST ({mp}) owes: {owes}\nFor a check the GM asked for, or a backfill: CHECK_NOT_OWED_OK=\"<why: 2+ words, 8+ characters>\"\nin the prompt.\n"
    ))]
}

// What a registry entry's bundle also takes for `atype`: the source reader reads the entry whole.
fn whole_for(atype: &str) -> &'static str {
    if atype == "source-reader" {
        " WHOLE=1"
    } else {
        ""
    }
}

// The command that builds a bundle for `atype`, its unit left for the reader to fill.
fn bundle_command(atype: &str) -> String {
    if MODALS.contains(&atype) {
        format!("make modal-bundle KIND=<the modal class> FOR={atype}")
    } else {
        let whole = whole_for(atype);
        format!("make check-bundle Q=<question number>   (or KEY=<registry key>{whole})")
    }
}

fn command_for(path: &str, atype: &str) -> Option<String> {
    if let Some(key) = capture(&WORK_CITED, path) {
        let whole = whole_for(atype);
        return Some(format!("make check-bundle KEY={key}{whole}"));
    }
    capture(&QUESTION, path).map(|q| {
        let scoped = if atype == "record-style" || atype == "translation-check" {
            format!(" FOR={atype}")
        } else {
            String::new()
        };
        format!("make check-bundle Q={q}{scoped}")
    })
}

// PROCESS: RECORD_CHECKS_OWED_BY_WORDS.bundle_not_repository
fn repository_refusal(
    event: &Event,
    session: &Session,
    atype: &str,
    paths: &[String],
) -> Vec<Answer> {
    let mut cmds: Vec<String> = if MODALS.contains(&atype) {
        vec![bundle_command(atype)]
    } else {
        paths.iter().filter_map(|p| command_for(p, atype)).collect()
    };
    let mut seen = std::collections::HashSet::new();
    cmds.retain(|c| seen.insert(c.clone()));
    if cmds.is_empty() {
        cmds.push(bundle_command(atype));
    }
    fire(
        event,
        "blocked",
        &format!("{atype} dispatched into the repository"),
        "repo-path",
        None,
        session,
    );
    let listed: String = cmds.iter().map(|c| ["    ", c, "\n"].concat()).collect();
    vec![Answer::Refuse(format!(
        "\nBLOCKED: this `{atype}` dispatch points the agent at files IN the repository.\n\nReading one attaches every CLAUDE.md above it. Copy what it reads out first:\n\n{listed}\nthen re-send the dispatch naming the MANIFEST.md it prints (and nothing under /diagram).\nA file the bundle lacks: EXTRA=\"<path> ...\" on the same command. A check that truly cannot be\nbundled: CHECK_BUNDLE_OK=\"<why: 2+ words, 8+ characters>\" in the prompt.\n"
    ))]
}

fn bundle_verdict(event: &Event, session: &Session, atype: &str, prompt: &str) -> Vec<Answer> {
    if let Some(reason) = escape::given(&CHECK_BUNDLE_OK, prompt) {
        if escape::enough(&reason) {
            fire(event, "escaped", &reason, "check-bundle-ok", None, session);
            return Vec::new();
        }
        fire(
            event,
            "blocked",
            &format!("CHECK_BUNDLE_OK=\"{reason}\""),
            "CHECK_BUNDLE_OK-no-reason",
            None,
            session,
        );
        return vec![Answer::Refuse("BLOCKED: CHECK_BUNDLE_OK needs a REASON - two words and eight characters - so the audit says why.\n".to_owned())];
    }
    if prompt.contains("MANIFEST.md") {
        if let Some(reason) = escape::given(&CHECK_NOT_OWED_OK, prompt) {
            if escape::enough(&reason) {
                fire(
                    event,
                    "escaped",
                    &reason,
                    "check-not-owed-ok",
                    None,
                    session,
                );
                return Vec::new();
            }
            fire(
                event,
                "blocked",
                &format!("CHECK_NOT_OWED_OK=\"{reason}\""),
                "CHECK_NOT_OWED_OK-no-reason",
                None,
                session,
            );
            return vec![Answer::Refuse("BLOCKED: CHECK_NOT_OWED_OK needs a REASON - two words and eight characters - so the audit says why.\n".to_owned())];
        }
        if let Some((mp, owes)) = not_owed_on(atype, prompt) {
            return not_owed_refusal(event, session, atype, &mp, &owes);
        }
        fire(
            event,
            "permitted",
            &format!("{atype} reads a bundle"),
            "bundle-named",
            None,
            session,
        );
        return Vec::new();
    }
    let paths: Vec<String> = REPO_PATHS
        .find_iter(prompt)
        .map_while(Result::ok)
        .map(|m| m.as_str().to_owned())
        .collect();
    if paths.is_empty() {
        fire(
            event,
            "permitted",
            &format!("{atype} names no repository file"),
            "no-repo-path",
            None,
            session,
        );
        return Vec::new();
    }
    repository_refusal(event, session, atype, &paths)
}

// The check state's ruling on a dispatch, after the two of this project's own that go before it: a stage's `work-budget` rounds, and a
// footnote whose fix keeps failing its `quote-check`.
// PROCESS: MAP_DECISIONS_MARKED_APART.marked_stay_behind
fn counted(input: &Value, atype: &str, prompt: &str) -> String {
    let t = now();
    let own = match atype {
        "work-budget" => budget::refused(input, prompt),
        "quote-check" => fixloop::refused(input, prompt, t),
        _ => String::new(),
    };
    if !own.is_empty() {
        return own;
    }
    let held = handle::handle("dispatch", input, Some(t));
    if held.is_empty() && atype == "quote-check" {
        fixloop::sent(input, prompt, t);
    }
    held
}

// A record check's two gates, decide first and its bundle, then the check state's own ruling: that one reads every dispatch, counts those
// of the checks it knows, and may refuse one. It comes last because it counts what it lets through, and a check refused here never ran.
fn judge(event: &Event, session: &Session, here: &Path, tree: &Path) -> Vec<Answer> {
    if event.tool() != "Agent" {
        return Vec::new();
    }
    let null = Value::Null;
    let ti = event.input.get("tool_input").unwrap_or(&null);
    let (atype, prompt) = (field(ti, "subagent_type"), field(ti, "prompt"));
    let is_check = CHECKS.contains(&atype);
    if is_check {
        let decided = || decide_first(event, session, atype, prompt, here, tree);
        if let Some(a) = timing::part("decided", decided) {
            return vec![a];
        }
        let ruled = bundle_verdict(event, session, atype, prompt);
        if !ruled.is_empty() {
            return ruled;
        }
    }
    let held = timing::part("state", || counted(&event.input, atype, prompt));
    if !held.is_empty() {
        let text = handle::blocked_text(&held);
        fire(
            event,
            "blocked",
            "dispatch",
            "round-open-or-capped",
            Some(&text),
            session,
        );
        return vec![Answer::Refuse(text)];
    }
    if !handle::is_check_kind(atype) {
        return Vec::new();
    }
    // the cascade counts it only where every guard lets it through
    vec![Answer::OnPass(OnPass {
        apply: passed,
        with: event.input.clone(),
    })]
}

// The dispatch `input` counted, once every guard has let it through.
pub fn passed(input: &Value) {
    handle::handle("passed", input, None);
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let here = std::env::current_dir().unwrap_or_default();
    let tree =
        std::env::var("L7R_GUARD_TREE").map_or_else(|_| here.clone(), l7r_base::kept_tree::files);
    judge(event, session, &here, &tree)
}

#[cfg(test)]
mod tests;
