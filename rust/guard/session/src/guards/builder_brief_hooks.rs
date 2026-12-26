// PROCESS: `BUILDER_BRIEF_FROM_TOOLING`
//
// `builder-brief-hooks`: a builder is dispatched with the block that `make builder-brief` prints. That command
// (`rust/gate/crates/task_brief/src/builder_brief.rs`) sizes the brief, takes the pool tree and prints the standing block, whose first
// line is the marker (`l7r_lane_facts::builder_brief`). Sizing rules that a session has only to remember get broken, and an oversized brief
// runs its builder out of context, so this guard asks that the marker be there and true.
//
// A builder's dispatch is an `Agent` call of a type in `BUILDERS` whose prompt does one of these:
// - It names a pool tree: a path that a registry holds (`l7r_text::builder_pool`), never a name of the right shape.
// - It carries a marker line.
// - It holds a line opening `STOP POINT` (`l7r_lane_facts::builder_brief::stop_point`). A builder briefed by hand to work in the session's own
//   tree names no pool tree, and that line gives it away.
// A dispatch of any other type is never judged as a builder's. Nor is the claims round's, whose prompt opens `Run the claims round`
// (`context_cap_hooks/split.rs` reads it the same way): it names the builder's tree in order to read it.
//
// Refused, each with the command or the step that puts it right:
// - No `BUILDER-BRIEF` line of its own. A sentence that mentions the marker is no marker.
// - A marker whose kind is not in `KINDS`, or whose jobs are past the setting `brief-jobs`: it was edited by hand.
// - A marker whose tree the pool does not hold for its task. A bundle is one builder in one tree, its marker naming every task, and the
//   tree must be held for each.
// - A sound marker on another type of `BUILDERS` than the builder's own agent (`builder_brief::AGENT`), since those load the `CLAUDE.md`
//   files that a builder does without.
// - A line that asks the builder to build on, check out, merge or cherry-pick another task's commit or task branch (`build_on`). A
//   builder told so moves its tree's HEAD onto work that is not its own, which the hand-in must then tell apart from the builder's
//   (`rust/gate/crates/land_hand_in/src/hand_in/since_base.rs`). It need not do so: the hand-in carries `staging`'s tip forward itself,
//   and a tree is handed out with the task's own finished commits applied.
// - A note outside the block that asks its builder for a coverage run (`coverage.rs`). The landing tier measures coverage, and a
//   builder that does so spends its run on it. A batch gate's coverage repair is excepted, and a notes line
//   `COVERAGE_ASK_OK: <reason>` escapes, recorded.
// - A marker whose tree a live builder of the lane's runner works in (`runner_works`): two builders in one tree write over each other.
// - A `KIND=measurement` brief with a line that orders a source edit (`EDITS`). The rule is narrow on purpose: a line opening `Job <n>`,
//   `Part <n>` or `Step <n>` that holds one of six words. It misses an edit ordered in a sentence without that opening ("then fix what
//   you find"), in a numbered list (`(2) ...`) or in other words ("change", "add a test"), and it wrongly catches a line that uses one
//   of its words of the thing measured. The numbered form is left out because, tried on a week's briefs, it refused only measurements
//   that ordered no edit.
//
// Not caught:
// - A marker typed by hand with a true tree and task. The sizing refusals are the command's.
// - A brief that holds more jobs than its `JOBS=` says.
// - A builder with no pool tree, marker or `STOP POINT` line in its prompt. `coordinator_hooks/unbriefed.rs` holds it at its first edit
//   of the coordinator's tree.
// - A new mechanism briefed as one `fix`. The command refuses that from the task's line, which this guard does not read.
// - An edit ordered in a brief kept in a file that the prompt points to: `EDITS` reads the prompt alone.
//
// A `SendMessage` whose `message` carries a marker line gives a new brief to a builder that has reported. The knob `builder-reuse` of
// `make tiers` allows that only at `warm`, where the marker is held as a dispatch's is. At `fresh`, the default, it is refused, and the
// refusal says to dispatch the block anew. The knob is read from the call's `cwd`, the coordinating session's tree; a `cwd` in no git
// directory reads `fresh`. A message with no marker line passes: it is a question to a builder, or the resume of one, which
// `context_cap_hooks` judges.
//
// The escape is a line `BUILDER_BRIEF_OK: <reason of two words or more>` (or `="..."`) in the prompt or the `message`, looked for before
// any refusal and recorded. It is a line of its own so that a brief quoting it in a sentence has not taken it.

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::{Captures, Regex};
use serde_json::Value;

use l7r_base::escape::enough;
use l7r_base::state::field;
use l7r_hooks::protocol::{Answer, Event, Guard};
use l7r_lane_facts::knobs;
use l7r_lane_facts::knobs::Reuse;
use l7r_lane_facts::{builder_brief, builder_brief::Marker, builder_brief::KINDS};
use l7r_lane_facts::{launched, launched::Launch};
use l7r_os::log;
use l7r_os::session::Session;
use l7r_text::builder_pool::{self, Tree};
use l7r_text::layout;

pub const GUARD: Guard = Guard {
    name: "builder-brief-hooks",
    events: &["PreToolUse"],
    matcher: "Agent|SendMessage",
    decide,
};

// The types a builder is dispatched as: the ad-hoc ones that can edit and run (an empty name is `general-purpose`), and the builder's
// own defined agent. `Explore` and `Plan` cannot edit, and any other defined agent's file says what it is.
const BUILDERS: [&str; 4] = ["", "general-purpose", "claude", builder_brief::AGENT];

const TOKEN: &str = "BUILDER_BRIEF_OK";

fn re(pattern: &str) -> Regex {
    l7r_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// The escape on a line of its own, its reason captured.
static ESCAPE: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^[ \t]*BUILDER_BRIEF_OK[ \t]*[=:][ \t]*(.*)$"));
// A line of a measurement brief that orders a source edit, by the narrow rule of the opening comment.
static EDITS: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?im)^[ \t]*(?:job|part|step)[ \t]*\d+\b[^\n]*\b(?:fix|fixes|implement|patch|build it|red-first)\b[^\n]*",
    )
});

// A named commit: the word, a sha, a task id or a task branch.
static NAMED: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)\b(?:commits?|[0-9a-f]{7,40}|[ST]\d+|task/[\w.-]+)\b"));
// `build on` (or `on top of`, `atop`, `stack on`) asked of the builder. It is an order at the head of a line or a clause or after `and`,
// `then`, `first` or `please`, or it is said of `you`, `your tree`, `this`, `it` or `the builder`. The object runs to the clause's end,
// 40 characters at most. A phrase that only names another task is no order: `tags to build on`, `T363 (...) builds on T11's code`,
// `T397, building on b5`.
static BUILD_ON: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)(?:(?:^|[:.;!(]|\b(?:and|then|first|please))[ \t]*(?:-[ \t]+)?(?:build|building|stack)|\b(?:you|your[ \t]+tree|this|it|the[ \t]+builder)[ \t]+(?:(?:should|must|will|can|need[ \t]+to|has[ \t]+to|have[ \t]+to)[ \t]+)?(?:build|builds|stack|stacks))[ \t]+(?:on(?:[ \t]+top[ \t]+of)?|atop)\b(?P<obj>[^.;\n]{0,40})",
    )
});
// An object that points back (`build on it`, `the base this builds on.`), so that what is built on is the commit the line names.
static BACK: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)^[ \t]*(?:(?:it|them|that|those|these|their|its)\b|[,)]|$)"));
// Where a `git` command, or a tree's HEAD moved, stands as an order to the builder: at the head of a line or a clause, after a joining
// word, after an imperative (`run`, whose match is kept, or `bring it in with`), or said of `you`, `your tree` or `the builder`. The words
// are a GUESS. A command told of someone else (`T63 ran git merge ...`) or forbidden (`never git merge ...`) stands in none of these.
const ORDER: &str = r#"(?:(?:^|[:.;!(,]|&&|\b(?:and|then|first|please|now|next|also|just|so|instead)\b)[ \t]*(?:[-*][ \t]+|\d+[.)][ \t]+)?(?P<run>(?:(?:run|do|use|try)|(?:start|begin|bring|take|get|fetch|pull|carry)\b[^.;:\n]{0,40}?\b(?:with|by|via|using))[ \t]+(?:a[ \t]+)?)?|\b(?:you|your[ \t]+tree|the[ \t]+builder)[ \t]+(?:(?:should|must|will|can|may|need[ \t]+to|has[ \t]+to|have[ \t]+to|are[ \t]+to|is[ \t]+to)[ \t]+)?(?:run[ \t]+)?)[`"']*"#;
// A check-out, switch, reset, merge, cherry-pick or rebase of a named commit or task branch: a `git` command where `ORDER` stands, or the
// bare verb placed as `BUILD_ON`'s first form is.
static PULLED: LazyLock<Regex> = LazyLock::new(|| {
    re(&[
        r"(?i)(?:",
        ORDER,
        r"git[ \t]+(?:-C[ \t]+[^ \t]+[ \t]+)?(?:checkout|switch|reset|merge|cherry-pick|rebase)|(?:^|[:.;!(]|\b(?:and|then|first|please))[ \t]*(?:-[ \t]+)?(?:check[ \t]*out|merge|cherry-pick|rebase[ \t]+onto|switch[ \t]+to))\b(?P<obj>[^.;\n]{0,60})",
    ]
    .concat())
});
// A tree's HEAD moved or reset, where `ORDER` stands. `HEAD` is read in capitals only, because a plan too has a "head".
static HEAD: LazyLock<Regex> = LazyLock::new(|| {
    re(&[
        "(?i:",
        ORDER,
        r"(?:move|reset)[ \t]+(?:your[ \t]+|the[ \t]+|its[ \t]+)?(?:tree'?s[ \t]+)?)HEAD\b",
    ]
    .concat())
});
// What follows a command that a line reports, though it stands as an order does: `of`, which makes a noun of it (`git merge of <sha>`),
// or its outcome (`git merge <sha> into staging was aborted`).
static TOLD: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)^[ \t]+(?:of\b|(?:(?!(?:which|that|it|as)\b)[^ \t,]+[ \t]+){1,2}(?:(?:in|into|onto)[ \t]+(?:the[ \t]+)?[^ \t,]+[ \t]+)?(?:stopped|aborted|failed|refused|conflicted|succeeded|ended|left|was|were|had|did|made|gave|moved|took)\b)",
    )
});
// The words before a command that is one of several a clause says were run: `T63 ran git fetch and git merge <sha>`.
static RAN: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\b(?:ran|tried)\b[^.;:,\n]*$"));
// The line `make builder-brief` writes for an integrate repair (`builder_brief/repair_lines.rs` of the crate `task_brief`).
static INTEGRATE: LazyLock<Regex> =
    LazyLock::new(|| re(r"^REPAIR r\d+ \(batch [^,\s]+, integrate: "));

// The first brief line that asks its builder to build on another task's commit, which would move its tree's HEAD. It is a `BUILD_ON`
// whose object names a commit, or points back to one the line names; a `PULLED` whose object names one; or a `HEAD`. The last two are
// passed over where the line only reports them (`TOLD`, `RAN`). The tooling's own lines ask for no such move, though they may name
// commits, so they are passed over: `builder-tree:`, `builder-brief:` and an integrate repair's (`INTEGRATE`).
fn build_on(text: &str) -> Option<&str> {
    let named = |s: &str| NAMED.is_match(s).unwrap_or(false);
    let asks = |line: &str| {
        let on = BUILD_ON.captures_iter(line).map_while(Result::ok).any(|c| {
            let obj = c.name("obj").map_or("", |m| m.as_str());
            named(obj) || (BACK.is_match(obj).unwrap_or(false) && named(line))
        });
        let ran = |c: &Captures| {
            let before = c.get(0).map_or("", |m| &line[..m.start()]);
            RAN.is_match(before).unwrap_or(false)
        };
        let pulled = PULLED.captures_iter(line).map_while(Result::ok).any(|c| {
            let obj = c.name("obj").map_or("", |m| m.as_str());
            let told = c.name("run").is_none() && TOLD.is_match(obj).unwrap_or(false);
            named(obj) && !told && !ran(&c)
        });
        let mut heads = HEAD.captures_iter(line).map_while(Result::ok);
        on || pulled || heads.any(|c| !ran(&c))
    };
    text.lines().find(|line| {
        let head = line.trim_start();
        !head.starts_with("builder-tree:")
            && !head.starts_with("builder-brief:")
            && !INTEGRATE.is_match(head).unwrap_or(false)
            && asks(line)
    })
}

// What the guard says of one call.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Said {
    // No builder's dispatch, or one whose marker holds.
    Pass,
    // Escaped, with its reason.
    Escaped(String),
    // The escape's line with no reason.
    NoReason,
    // A builder with no marker: the task and feature its named tree is held for, where one is.
    NoMarker(String, String),
    // A builder's brief written by hand, with a STOP POINT line, no marker and no pool tree named, so that it builds in the session's
    // own tree.
    Unbriefed,
    // A marker of no known kind.
    Kind(Marker),
    // A marker of more jobs than a brief holds.
    Jobs(Marker, usize),
    // A marker whose tree the pool does not hold for its task: who holds it, or `not a pool tree` where no registry lists it.
    Tree(Marker, String),
    // A measurement brief that orders a source edit: the line.
    Edits(Marker, String),
    // A brief line that asks its builder to build on another task's commit: the line.
    BuildOn(Marker, String),
    // A brief sent by `SendMessage` to a builder that has reported, while the knob `builder-reuse` is `fresh`.
    Fresh(Marker),
    // A marked builder dispatched as another type than the builder's own agent: that type (empty for none).
    Type(Marker, String),
    // A note outside the block that asks its builder for a coverage run: the line.
    CoverageAsk(Marker, String),
    // That note let through on a `COVERAGE_ASK_OK` line, with its reason.
    CoverageOk(String),
    // A marker whose tree a live builder of the lane's runner works in: that builder's launch.
    Runner(Marker, Launch),
}

// Whether `prompt` names `tree`. The path must end there, so that a longer name beginning with it does not count.
fn names(prompt: &str, tree: &Path) -> bool {
    let path = tree.to_string_lossy();
    let more = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    !path.is_empty()
        && prompt
            .match_indices(path.as_ref())
            .any(|(at, _)| !prompt[at + path.len()..].starts_with(more))
}

// The reason on the prompt's escape line, quotes dropped; none where no line of its own holds the token.
pub(crate) fn escape(prompt: &str) -> Option<String> {
    let found = ESCAPE.captures(prompt).ok().flatten()?;
    let why = found.get(1).map_or("", |g| g.as_str());
    Some(why.trim().trim_matches(['"', '\'']).trim().to_owned())
}

// Who holds the marker's tree, where the pool does not hold it for the marker's task; none where it does.
fn not_held(m: &Marker, pool: &[Tree]) -> Option<String> {
    let Some(tree) = pool.iter().find(|t| t.tree == m.tree) else {
        return Some("not a pool tree".to_owned());
    };
    // a bundle's marker names its tasks joined by commas, and the tree must be held for every one
    let all = m.task.split(',').all(|t| tree.tasks.iter().any(|h| h == t));
    let holds = all && (tree.feature.is_empty() || tree.feature == m.feature);
    (!holds).then(|| format!("held by {}", tree.holder()))
}

pub(crate) fn verdict(input: &Value, pool: &[Tree]) -> Said {
    let null = Value::Null;
    let ti = input.get("tool_input").unwrap_or(&null);
    let prompt = field(ti, "prompt");
    // PROCESS: BUILDER_BRIEF_FROM_TOOLING.builders_only
    if !matches!(field(input, "tool_name"), "Agent" | "Task")
        || !BUILDERS.contains(&field(ti, "subagent_type"))
        || prompt.trim_start().starts_with("Run the claims round")
    {
        return Said::Pass;
    }
    let marker = builder_brief::parse(prompt);
    let named: Vec<&Tree> = pool.iter().filter(|t| names(prompt, &t.tree)).collect();
    if marker.is_none() && named.is_empty() && !builder_brief::stop_point(prompt) {
        return Said::Pass;
    }
    match escape(prompt) {
        // the refusal's own `<reason ...>` pasted back decides nothing
        Some(why) if enough(&why) && !why.starts_with('<') => return Said::Escaped(why),
        Some(_) => return Said::NoReason,
        None => {}
    }
    // PROCESS: BUILDER_BRIEF_FROM_TOOLING.block_required
    let Some(m) = marker else {
        if named.is_empty() {
            return Said::Unbriefed;
        }
        // the tree a task holds, before a neighbor's free one the brief also names
        let held = named.iter().find(|t| !t.free()).unwrap_or(&named[0]);
        return Said::NoMarker(held.tasks.join(","), held.feature.clone());
    };
    judge(m, prompt, pool)
}

// The verdict on an `Agent` call, or on a workflow's `agent()` call, which `workflow_hooks` puts through here too: [`verdict`], and then
// a marker it passes is refused where the call's type is another of `BUILDERS` than the builder's own agent (`builder_brief::AGENT`),
// which loads no root `CLAUDE.md`.
pub(crate) fn dispatched(input: &Value, pool: &[Tree]) -> Said {
    let said = verdict(input, pool);
    let kind = input
        .get("tool_input")
        .map_or("", |t| field(t, "subagent_type"));
    // an escaped coverage note is held to the type as a pass is
    if !matches!(said, Said::Pass | Said::CoverageOk(_)) || kind == builder_brief::AGENT {
        return said;
    }
    let prompt = input.get("tool_input").map_or("", |t| field(t, "prompt"));
    match builder_brief::parse(prompt) {
        // a marker of a builder's type passed `verdict` only with its kind, jobs and tree borne out, or in a claims round's prompt
        // PROCESS: BUILDER_BRIEF_FROM_TOOLING.builder_agent
        Some(m) if BUILDERS.contains(&kind) => Said::Type(m, kind.to_owned()),
        _ => said,
    }
}

// The verdict on a `SendMessage` under the builder reuse `reuse`. A message with no marker line passes. With one, the escape is looked
// for first; then `fresh` refuses it, and `warm` holds the marker as a dispatch's is held.
pub(crate) fn resumed(input: &Value, pool: &[Tree], reuse: Reuse) -> Said {
    let null = Value::Null;
    let ti = input.get("tool_input").unwrap_or(&null);
    let message = field(ti, "message");
    if field(input, "tool_name") != "SendMessage" {
        return Said::Pass;
    }
    let Some(m) = builder_brief::parse(message) else {
        return Said::Pass;
    };
    match escape(message) {
        Some(why) if enough(&why) && !why.starts_with('<') => return Said::Escaped(why),
        Some(_) => return Said::NoReason,
        None => {}
    }
    match reuse {
        // PROCESS: BUILDER_BRIEF_FROM_TOOLING.reuse_by_knob
        Reuse::Fresh => Said::Fresh(m),
        Reuse::Warm => judge(m, message, pool),
    }
}

// The runner's launch into `tree` whose builder still lives under `proc`, from the launch record in the tree's common git directory;
// none where the tree is in no repository, or no such builder lives.
fn runner_works(tree: &Path, proc: &Path) -> Option<Launch> {
    let common = layout::common_dir(tree)?;
    launched::working(&launched::path(&common), proc, tree)
}

// The verdict on a marker: its kind, its jobs, its tree in the pool and no live builder of the runner there; then what `text` asks of the
// builder: to build on another commit, to run coverage or, of a measurement, to edit source.
fn judge(m: Marker, text: &str, pool: &[Tree]) -> Said {
    // PROCESS: BUILDER_BRIEF_FROM_TOOLING.marker_borne_out
    if !KINDS.contains(&m.kind.as_str()) {
        return Said::Kind(m);
    }
    let most = l7r_lane_facts::knobs::jobs_max_at(&m.tree);
    if m.jobs > most {
        return Said::Jobs(m, most);
    }
    if let Some(holder) = not_held(&m, pool) {
        return Said::Tree(m, holder);
    }
    // PROCESS: BUILDER_BRIEF_FROM_TOOLING.one_builder_a_tree
    if let Some(l) = runner_works(&m.tree, Path::new("/proc")) {
        return Said::Runner(m, l);
    }
    // PROCESS: BUILDER_BRIEF_FROM_TOOLING.no_build_on
    if let Some(line) = build_on(text) {
        return Said::BuildOn(m, line.trim().chars().take(120).collect());
    }
    // the coverage note's escape opens the coverage rule alone, so the rule below is still asked
    let passed = match coverage::asked(text) {
        coverage::Asked::No => Said::Pass,
        coverage::Asked::Escaped(why) => Said::CoverageOk(why),
        coverage::Asked::Line(line) => return Said::CoverageAsk(m, line),
    };
    // PROCESS: BUILDER_BRIEF_FROM_TOOLING.measurement_edits_nothing
    let edit = EDITS.find(text).ok().flatten();
    match edit {
        Some(line) if m.kind == "measurement" => {
            Said::Edits(m, line.as_str().trim().chars().take(120).collect())
        }
        _ => passed,
    }
}

fn or<'a>(word: &'a str, placeholder: &'a str) -> &'a str {
    if word.is_empty() {
        placeholder
    } else {
        word
    }
}

const OUT: &str = "Not a builder, or the block cannot fit this case? A prompt line: BUILDER_BRIEF_OK: <reason: 2+ words, 8+ characters>";
const ALL: &str = "fix|measurement|build-half|closing-half";

// The command that makes the brief.
fn made(task: &str, feature: &str, kind: &str) -> String {
    format!(
        "make builder-brief T={} F={} KIND={kind}",
        or(task, "<task>"),
        or(feature, "<feature>")
    )
}

// The refusal a verdict earns, and the rule it is logged under; none for a pass or an escape.
pub(crate) fn refusal(said: &Said) -> Option<(String, &'static str)> {
    Some(match said {
        Said::Pass | Said::Escaped(_) | Said::CoverageOk(_) => return None,
        Said::NoReason => (
            format!("BLOCKED (builder-brief): {TOKEN} with no reason. Give one on its line: {TOKEN}: <why this dispatch needs no builder's block: 2+ words, 8+ characters>"),
            "BUILDER_BRIEF_OK-no-reason",
        ),
        Said::NoMarker(task, feature) => (
            format!("BLOCKED (builder-brief): this dispatch works in a pool tree and its prompt has no BUILDER-BRIEF line.\n\nRun: {} [JOBS=<n>] [MEASURES=<n>] [CRATE=\"<crates>\"]\nand paste what it prints at the head of the brief.\n{OUT}", made(task, feature, ALL)),
            "no-marker",
        ),
        Said::Unbriefed => (
            format!("BLOCKED (builder-brief): this dispatch has a STOP POINT line and no BUILDER-BRIEF line: a builder briefed by hand, to build\nin the coordinator's tree with no pool tree and no sizing.\n\nRun: {} [JOBS=<n>] [MEASURES=<n>] [CRATE=\"<crates>\"]\nand paste what it prints at the head of the brief: it takes the task's tree from the pool.\n{OUT}", made("", "", ALL)),
            "stop-point-no-marker",
        ),
        Said::Kind(m) => (
            format!("BLOCKED (builder-brief): KIND={} is no builder's kind.\n\nRun: {}\nand paste what it prints in place of the marker's block.\n{OUT}", m.kind, made(&m.task, &m.feature, ALL)),
            "unknown-kind",
        ),
        // PROCESS: BUILDER_BRIEF_FROM_TOOLING.sized_first
        Said::Jobs(m, most) => (
            format!("BLOCKED (builder-brief): JOBS={} - a brief holds at most {most} jobs.\n\nSplit it, a brief each: {} JOBS=<1-{most}>\n{OUT}", m.jobs, made(&m.task, &m.feature, &m.kind)),
            "too-many-jobs",
        ),
        Said::Tree(m, holder) => (
            format!("BLOCKED (builder-brief): the marker's tree {} is not held by {} {} in the pool ({holder}).\n\nRun: {}\nIt takes the task's tree from the pool and prints the block with it (make builder-trees lists who holds each).\n{OUT}", m.tree.display(), m.feature, m.task, made(&m.task, &m.feature, &m.kind)),
            "tree-not-held",
        ),
        Said::Runner(m, l) => (
            format!("BLOCKED (builder-brief): builder {} (pid {}, launched {}) works in {}: a second builder there\nwrites over its edits.\n\nWait: its report, or its end with none, wakes the session. Its output: {}\n{OUT}", l.marker, l.pid, l.utc, m.tree.display(), l.agent_log),
            "runner-works-tree",
        ),
        Said::Edits(m, line) => (
            format!("BLOCKED (builder-brief): a KIND=measurement brief orders a source edit: `{line}`. A measurement changes no source; its report is the next builder's brief.\n\nSend the measurement alone, then: {}\n{OUT}", made(&m.task, &m.feature, "fix")),
            "measurement-edits",
        ),
        Said::BuildOn(m, line) => (
            format!("BLOCKED (builder-brief): a line of {} {}'s brief asks its builder to build on another task's commit:\n  {line}\nA builder never moves its tree's HEAD: make builder-done carries staging's tip forward itself.\n\nDrop the line. Work that must land first: {} BLOCKS=\"<feature> T<n>\"\n{OUT}", m.feature, m.task, made(&m.task, &m.feature, &m.kind)),
            "build-on-commit",
        ),
        Said::Fresh(m) => (
            format!("BLOCKED (builder-brief): this SendMessage sends {} {}'s brief to a builder that has reported, and builder-reuse is\nfresh (make tiers): each task goes to a new builder.\n\nDispatch the block as a new Agent call's prompt ({} printed it).\nNot a brief for that builder? A message line: {TOKEN}: <reason: 2+ words, 8+ characters>", m.feature, m.task, made(&m.task, &m.feature, &m.kind)),
            "fresh-reuse",
        ),
        Said::Type(m, kind) => (
            format!("BLOCKED (builder-brief): {} {}'s builder is sent {}, so it loads the root CLAUDE.md\n(only the `builder` agent omits it).\n\nSend the same prompt with subagent_type \"builder\" and no model.\n{OUT}", m.feature, m.task, if kind.is_empty() { "with no subagent_type".to_owned() } else { format!("as subagent_type \"{kind}\"") }),
            "not-builder-agent",
        ),
        Said::CoverageAsk(m, line) => (coverage::told(m, line), "coverage-ask"),
    })
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    // a SendMessage's text is its `message`, an Agent call's its `prompt`
    let send = field(&event.input, "tool_name") == "SendMessage";
    let prompt = event
        .input
        .get("tool_input")
        .map_or("", |t| field(t, if send { "message" } else { "prompt" }));
    if send && !prompt.contains(builder_brief::MARKER) {
        return Vec::new();
    }
    // Reading the registries costs time on every dispatch, so a prompt is answered without it where it holds none of these: a directory
    // a pool tree can stand under, a marker, a `STOP POINT`.
    let tree_dir = [layout::CLONES, layout::WORKTREES]
        .iter()
        .any(|d| prompt.contains(&format!("{d}/")));
    if !tree_dir && !prompt.contains(builder_brief::MARKER) && !prompt.contains(builder_brief::STOP)
    {
        return Vec::new();
    }
    // every registry: the main checkout's own first, then that of each clone under `.clones/`
    let pool = builder_pool::pools(&session.main().join(layout::CLONES));
    let said = if send {
        // the knob is read from the session's own tree
        let reuse = knobs::builder_reuse_at(Path::new(field(&event.input, "cwd")));
        resumed(&event.input, &pool, reuse)
    } else {
        dispatched(&event.input, &pool)
    };
    if let Said::Escaped(why) = &said {
        log::fire(
            "builder-brief",
            "escaped",
            why,
            "builder-brief-ok",
            &event.input,
            session,
        );
    }
    if let Said::CoverageOk(why) = &said {
        log::fire(
            "builder-brief",
            "escaped",
            why,
            "coverage-ask-ok",
            &event.input,
            session,
        );
    }
    let Some((text, rule)) = refusal(&said) else {
        return Vec::new();
    };
    let shown: String = prompt.chars().take(200).collect();
    log::fire(
        "builder-brief",
        "blocked",
        &shown,
        rule,
        &event.input,
        session,
    );
    vec![Answer::Refuse(text)]
}

mod coverage;

#[cfg(test)]
mod tests;
