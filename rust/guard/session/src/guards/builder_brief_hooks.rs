// PROCESS: `BUILDER_BRIEF_FROM_TOOLING`
//
// `builder-brief-hooks` (feature 451 T334; the GM, 2026-11-26: "is this also part of our checklist-based process for kicking off
// and managing builders? Or do we not have such a checklist? ... I just want to make sure that we're putting the instructions in the
// right place"): A BUILDER IS DISPATCHED WITH THE BLOCK THE TOOLING MADE. The rules for sizing a builder's brief lived in
// `scripts/container/builder-brief.md`, a file the coordinating session was to load and remember; on 2026-11-26 it broke them five
// times with nothing refusing (T285, T298, T316, T308: several jobs, or a measurement and a build, in one brief, each reaching the
// 300k cap; T315: "one job" that was seven crates and eight levers, ended at 308k). `make builder-brief`
// (`rust/gate/crates/task_brief/src/builder_brief.rs`) now sizes the brief, takes the pool tree and prints the standing block, whose first
// line is the marker (`l7r_lane::builder_brief`); this guard holds a dispatch to it.
//
// A BUILDER DISPATCH: an `Agent` call of an ad-hoc type that can build (`BUILDERS`: none named, `general-purpose`, `claude`) whose
// prompt names a pool tree - a path some clone's registry holds (`l7r_base::builder_pool`), never a name's shape - or carries a marker
// line, or holds a line opening `STOP POINT` (`l7r_lane::builder_brief::stop_point`; 451 T353: a builder briefed by hand into the
// session clone names no pool tree - over 2026-11-20..27, 23 dispatches carried the line and named none, every one an Edit/Write
// into the clone, and none of the 107 that wrote nothing carried it; the 334 in-clone builders before the line existed, 2026-11-25,
// carried neither and would not be seen). A defined agent (a check) is never one, and neither is the claims round's own dispatch (its prompt opens `Run the claims
// round`, as `context_cap_hooks/split.rs` reads it), which names the builder's tree to read it.
//
// Refused, each printing the command that makes the brief:
// - no `BUILDER-BRIEF` line of its own (a sentence that mentions the marker is no marker);
// - a marker whose kind is not one of the four, or whose jobs are past three (a marker edited by hand);
// - a marker whose tree the pool does not hold for its task - for every task of a bundle (`T=a,b`: one builder, one tree, the
//   marker naming both);
// - a marker borne out on a dispatch of another type than the builder's own agent (`builder_brief::AGENT`, 470 T107): sent as
//   `general-purpose`, `claude` or no type a builder loads both CLAUDE.md files (27,859 bytes), and only a note of the block asked
//   for the type (a workflow's `agent()` call is not held to it: a defined type is its `GUARDED` rule's there);
// - a brief line that asks its builder to build on, check out, merge or cherry-pick another task's commit or task branch
//   (`build_on`, 468 T242; every kind; 477 T386: a line that only names one - "tags to build on", "T363 builds on T11's code" -
//   was refused four times on 2026-12-10/12 and is not now): on 2026-12-05 the
//   session told 468 T241's builder to "build on" 468 T240's commits, it moved b1's HEAD to 26b0d2c702, and its hand-in met T240's
//   changes as its own (3 files in conflict, resolved by hand). The hand-in carries `staging`'s tip forward itself, and a handout
//   applies the task's own done commits; the hand-in now also takes the delta from such a moved HEAD (`land`'s `since_base.rs`);
// - a note under the block - a line after its `REPORT to` line - that asks its builder for a coverage run (477 T71, `coverage.rs`;
//   every kind but a batch gate's coverage repair): the GM ruled on 2026-11-26 that a builder runs none, and on 2026-12-07 the
//   session asked it under four closing halves' blocks; `COVERAGE_ASK_OK: <reason>` on a notes line escapes, recorded;
// - a marker whose tree the lane's runner's builder works (477 T611, `runner_works`): its launch record
//   (`l7r_lane::lane_wake::launched`) names the tree and that builder still lives - on 2026-12-16 a hand-dispatched builder of 485
//   T126 found the runner's `claude -p` builder's edits appearing in b2 mid-run;
// - a `KIND=measurement` brief with a line that orders a source edit. This one is NARROW (`EDITS`): a line opening `Job <n>`,
//   `Part <n>` or `Step <n>` that holds `fix`, `fixes`, `implement`, `patch`, `build it` or `red-first`. It does NOT catch an edit
//   ordered in a sentence with no such opening ("then fix what you find"), in a numbered list (`(2) ...`), or in other words
//   ("change", "add a test"); it would wrongly catch a measurement job whose line uses one of those words of the thing measured.
//   Don't add the numbered form (470 T10, a week of 906 briefs from the command, `docs/records/measurements/2026-12-01/470-t10-brief-
//   sizing-week/`): over the 31 measurement briefs it would have refused 4, none of which ordered an edit ("the build it waited
//   for", "the fix-up builder"), and caught nothing.
// GUARD_EDIT_OK: feature 470 T10 - comments only, the week's measured decision to keep the EDITS rule and its gap recorded
//
// NOT caught at all: a marker typed by hand with a true tree and task (the sizing refusals are the command's); a brief whose jobs
// outnumber the `JOBS=` its caller stated; a builder briefed with no pool tree named, no marker and no STOP POINT line (held instead
// at its first Edit or Write of the coordinator's tree, `coordinator_hooks/unbriefed.rs`, 470 T13); a mechanism briefed as one
// `fix` (the command refuses it from the task's line, which this guard does not read); a brief kept in a FILE the prompt points
// to (`Your full brief is at <file>`, every dispatch from 2026-12-01T20:08Z): `EDITS` reads the prompt alone, so it sees none of
// the file's job lines (470 T10: it caught 0 of the week's 31 measurement briefs written inline, so nothing it did is lost).
// GUARD_EDIT_OK: feature 470 T10 - comments only, the gap a brief in a file opens recorded
//
// A BRIEF SENT TO A BUILDER THAT HAS REPORTED (470 T15, from 462 T616): a `SendMessage` whose `message` carries a marker line is a
// builder kept warm, which the knob `builder-reuse` of `make tiers` allows at `warm` alone (462 T588; `l7r_lane::tiers`). At `fresh`,
// the default, it is refused, naming a fresh dispatch of the block; at `warm` its marker is held as a dispatch's is (kind, jobs,
// the pool's tree, a measurement's edit). Before this the knob was held by `scripts/container/builder-brief.md` alone, as this
// guard read `Agent` calls only. The knob is read from the call's `cwd` - the coordinating session's tree - as `make builder-brief`
// reads it from its tree; a `cwd` in no git directory reads `fresh`. A message with no marker line passes (a question to a builder,
// or 451 T13's resume, which `context_cap_hooks` judges).
//
// The escape, checked before any refusal: a prompt line `BUILDER_BRIEF_OK: <reason of two words or more>` (or `="..."`), recorded.
// A line of its own, as `SESSION_MODEL` is: a brief that quotes the escape in a sentence has not taken it. A `SendMessage` takes it
// on a line of its `message`.

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::Value;

use l7r_base::builder_pool::{self, Tree};
use l7r_base::escape::enough;
use l7r_base::layout;
use l7r_base::log;
use l7r_base::session::Session;
use l7r_base::state::field;
use l7r_hooks::protocol::{Answer, Event, Guard};
use l7r_lane::builder_brief::{self, Marker, JOBS_MAX, KINDS};
use l7r_lane::lane_wake::launched::{self, Launch};
use l7r_lane::tiers::{self, Reuse};

// The guard.
pub const GUARD: Guard = Guard {
    name: "builder-brief-hooks",
    events: &["PreToolUse"],
    matcher: "Agent|SendMessage",
    decide,
};

// The types a builder is dispatched as: the ad-hoc ones that can edit and run, and the builder's own defined agent
// (`builder_brief::AGENT`, 470 T103). `Explore` and `Plan` cannot edit, and any other defined agent's file says what it is.
const BUILDERS: [&str; 4] = ["", "general-purpose", "claude", builder_brief::AGENT];

// The escape's token.
const TOKEN: &str = "BUILDER_BRIEF_OK";

fn re(pattern: &str) -> Regex {
    l7r_base::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// The escape on a line of its own, its reason captured.
static ESCAPE: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^[ \t]*BUILDER_BRIEF_OK[ \t]*[=:][ \t]*(.*)$"));
// A line of a measurement brief that orders a source edit (the module's NARROW rule).
static EDITS: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?im)^[ \t]*(?:job|part|step)[ \t]*\d+\b[^\n]*\b(?:fix|fixes|implement|patch|build it|red-first)\b[^\n]*",
    )
});

// A named commit: the word, a sha, a task id or a task branch.
static NAMED: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)\b(?:commits?|[0-9a-f]{7,40}|T\d+|task/[\w.-]+)\b"));
// `build on` (`on top of`, `atop`, `stack on`) ASKED of the builder (477 T386): an order - at a line's or a clause's head, after
// `and`, `then`, `first` or `please` - or said of `you`, `your tree`, `this`, `it` or `the builder`; its object up to the clause's end.
// Not a phrase that only names another task: `tags to build on`, `T363 (...) builds on T11's code`, `T397, building on b5`.
static BUILD_ON: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)(?:(?:^|[:.;!(]|\b(?:and|then|first|please))[ \t]*(?:-[ \t]+)?(?:build|building|stack)|\b(?:you|your[ \t]+tree|this|it|the[ \t]+builder)[ \t]+(?:(?:should|must|will|can|need[ \t]+to|has[ \t]+to|have[ \t]+to)[ \t]+)?(?:build|builds|stack|stacks))[ \t]+(?:on(?:[ \t]+top[ \t]+of)?|atop)\b(?P<obj>[^.;\n]{0,40})",
    )
});
// An object that points back (`build on it`, `the base this builds on.`): the line's named commit is what it builds on.
static BACK: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)^[ \t]*(?:(?:it|them|that|those|these|their|its)\b|[,)]|$)"));
// A check-out, merge, cherry-pick or rebase of a named commit or task branch asked of the builder: a `git` command, or an order as
// `BUILD_ON`'s; or its HEAD moved or reset (`HEAD` in capitals: a plan's "head" is no tree's).
static PULLED: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)(?:\bgit[ \t]+(?:checkout|switch|reset|merge|cherry-pick|rebase)\b|(?:^|[:.;!(]|\b(?:and|then|first|please))[ \t]*(?:-[ \t]+)?(?:check[ \t]*out|merge|cherry-pick|rebase[ \t]+onto|switch[ \t]+to))(?P<obj>[^.;\n]{0,60})",
    )
});
static HEAD: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?i:\b(?:move|reset)[ \t]+(?:your[ \t]+|the[ \t]+|its[ \t]+)?(?:tree'?s[ \t]+)?)HEAD\b")
});
// An integrate repair's own line, as `make builder-brief` writes it (the task crate's `builder_brief/repair_lines.rs`; 477 T598).
static INTEGRATE: LazyLock<Regex> =
    LazyLock::new(|| re(r"^REPAIR r\d+ \(batch [^,\s]+, integrate: "));

// The first brief line that asks its builder to build on another task's commit - to move its tree's HEAD (468 T242): `BUILD_ON`
// with a commit named in its object, or pointed back to one the line names; `PULLED` with one in its object; or `HEAD`. The
// tooling's own lines (`builder-tree:`, `builder-brief:`, a handout building on a done commit) are none, and so is an integrate
// repair's (`INTEGRATE`, 477 T598: its `Read first` names the aborted `git merge of origin/main <sha>`, which main r560's brief
// was refused for).
fn build_on(text: &str) -> Option<&str> {
    let named = |s: &str| NAMED.is_match(s).unwrap_or(false);
    let asks = |line: &str| {
        let on = BUILD_ON.captures_iter(line).map_while(Result::ok).any(|c| {
            let obj = c.name("obj").map_or("", |m| m.as_str());
            named(obj) || (BACK.is_match(obj).unwrap_or(false) && named(line))
        });
        on || PULLED
            .captures_iter(line)
            .map_while(Result::ok)
            .any(|c| named(c.name("obj").map_or("", |m| m.as_str())))
            || HEAD.is_match(line).unwrap_or(false)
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
    // A builder's brief written by hand - a STOP POINT line, no marker, no pool tree named - so it builds in the clone (451 T353).
    Unbriefed,
    // A marker of no known kind.
    Kind(Marker),
    // A marker of more jobs than a brief holds.
    Jobs(Marker),
    // A marker whose tree the pool does not hold for its task: who holds it (`not a pool tree` where none does).
    Tree(Marker, String),
    // A measurement brief that orders a source edit: the line.
    Edits(Marker, String),
    // A brief line that asks its builder to build on another task's commit (468 T242): the line.
    BuildOn(Marker, String),
    // A brief sent by `SendMessage` to a builder that has reported while the knob `builder-reuse` is `fresh` (470 T15).
    Fresh(Marker),
    // A marked builder dispatched as another type than the builder's own agent (470 T107): that type (empty for none).
    Type(Marker, String),
    // A note after the block's REPORT line that asks its builder for a coverage run (477 T71): the line.
    CoverageAsk(Marker, String),
    // That note let through on a `COVERAGE_ASK_OK` line, with its reason.
    CoverageOk(String),
    // A marker whose tree the lane's runner's live builder works (477 T611): that builder's launch.
    Runner(Marker, Launch),
}

// Does `prompt` name `tree` - its path, ended there?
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

// Who holds the marker's tree where it is not the marker's task: none where the pool holds it for that task.
fn not_held(m: &Marker, pool: &[Tree]) -> Option<String> {
    let Some(tree) = pool.iter().find(|t| t.tree == m.tree) else {
        return Some("not a pool tree".to_owned());
    };
    // a bundle's marker names its tasks joined by commas: the tree is held for every one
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

// An `Agent` call's verdict (470 T107): [`verdict`], and a marker it passes refused unless its type is the builder's own agent
// (`builder_brief::AGENT`), which loads no CLAUDE.md. A workflow's `agent()` call is held to it too (470 T116), its `builder` type
// let through the `GUARDED` rule.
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
        // verdict passed a marker only for a builder's type, its kind, jobs and tree borne out
        // PROCESS: BUILDER_BRIEF_FROM_TOOLING.builder_agent
        Some(m) if BUILDERS.contains(&kind) => Said::Type(m, kind.to_owned()),
        _ => said,
    }
}

// The verdict on a `SendMessage` (470 T15) under the builder reuse `reuse`: a message with no marker line passes; with one, the
// escape first, then `fresh` refused and `warm` held to the marker as a dispatch is.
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

// The runner's launch into `tree` whose builder still lives under `proc`, read from the launch record of the tree's git common
// directory; none where the tree stands in none, or no such builder does.
fn runner_works(tree: &Path, proc: &Path) -> Option<Launch> {
    let common = layout::common_dir(tree)?;
    launched::working(&launched::path(&common), proc, tree)
}

// A marker held to its kind, its jobs, the pool's tree and, for a measurement, `text`'s edit lines.
fn judge(m: Marker, text: &str, pool: &[Tree]) -> Said {
    // PROCESS: BUILDER_BRIEF_FROM_TOOLING.marker_borne_out
    if !KINDS.contains(&m.kind.as_str()) {
        return Said::Kind(m);
    }
    if m.jobs > JOBS_MAX {
        return Said::Jobs(m);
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
    match coverage::asked(text) {
        coverage::Asked::No => {}
        coverage::Asked::Escaped(why) => return Said::CoverageOk(why),
        coverage::Asked::Line(line) => return Said::CoverageAsk(m, line),
    }
    // PROCESS: BUILDER_BRIEF_FROM_TOOLING.measurement_edits_nothing
    let edit = EDITS.find(text).ok().flatten();
    match edit {
        Some(line) if m.kind == "measurement" => {
            Said::Edits(m, line.as_str().trim().chars().take(120).collect())
        }
        _ => Said::Pass,
    }
}

// `word`, or `placeholder` where it is empty.
fn or<'a>(word: &'a str, placeholder: &'a str) -> &'a str {
    if word.is_empty() {
        placeholder
    } else {
        word
    }
}

const OUT: &str = "Not a builder, or the block cannot fit this case? A prompt line: BUILDER_BRIEF_OK: <reason, two words or more>";
const ALL: &str = "fix|measurement|build-half|closing-half";

// The command that makes the brief.
fn made(task: &str, feature: &str, kind: &str) -> String {
    format!(
        "make builder-brief T={} F={} KIND={kind}",
        or(task, "<task>"),
        or(feature, "<feature>")
    )
}

// The refusal a verdict earns and the rule it is logged under; none for a pass or an escape.
pub(crate) fn refusal(said: &Said) -> Option<(String, &'static str)> {
    Some(match said {
        Said::Pass | Said::Escaped(_) | Said::CoverageOk(_) => return None,
        Said::NoReason => (
            format!("BLOCKED (builder-brief): {TOKEN} with no reason. Give one on its line: {TOKEN}: <why this dispatch needs no builder's block, two words or more>"),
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
        Said::Jobs(m) => (
            format!("BLOCKED (builder-brief): JOBS={} - a brief holds at most {JOBS_MAX} jobs.\n\nSplit it, a brief each: {} JOBS=<1-{JOBS_MAX}>\n{OUT}", m.jobs, made(&m.task, &m.feature, &m.kind)),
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
            format!("BLOCKED (builder-brief): this SendMessage sends {} {}'s brief to a builder that has reported, and builder-reuse is\nfresh (make tiers): each task goes to a new builder.\n\nDispatch the block as a new Agent call's prompt ({} printed it).\nNot a brief for that builder? A message line: {TOKEN}: <reason, two words or more>", m.feature, m.task, made(&m.task, &m.feature, &m.kind)),
            "fresh-reuse",
        ),
        Said::Type(m, kind) => (
            format!("BLOCKED (builder-brief): {} {}'s builder is sent {}, so it loads the root CLAUDE.md\n(only the `builder` agent omits it).\n\nSend the same prompt with subagent_type \"builder\" and no model.\n{OUT}", m.feature, m.task, if kind.is_empty() { "with no subagent_type".to_owned() } else { format!("as subagent_type \"{kind}\"") }),
            "not-builder-agent",
        ),
        Said::CoverageAsk(m, line) => (
            format!("BLOCKED (builder-brief): a note under {} {}'s block asks its builder for a coverage run:\n  {line}\nA builder runs no coverage (the GM: \"Our goal is to maximize task throughput.\");\nthe landing tier measures it and its failures go to the batch's fix-up.\n\nDrop the line from the notes. Batch-gate coverage repair: {} REPAIR=<r<n>> (as make builder-next prints it).\nAsked all the same? A notes line: COVERAGE_ASK_OK: <reason, two words or more>", m.feature, m.task, made(&m.task, &m.feature, "fix")),
            "coverage-ask",
        ),
    })
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    // a SendMessage's text is its message (470 T15), an Agent call's its prompt
    let send = field(&event.input, "tool_name") == "SendMessage";
    let prompt = event
        .input
        .get("tool_input")
        .map_or("", |t| field(t, if send { "message" } else { "prompt" }));
    if send && !prompt.contains(builder_brief::MARKER) {
        return Vec::new();
    }
    // no read of any registry for a dispatch that names no pool tree's directory and no marker: a pool tree stands under the
    // resolver's `.clones/` today and `.worktrees/` in the develop branch layout (463 T015, FR-008: a prompt naming only
    // `.worktrees/` passed unread before it)
    let tree_dir = [layout::CLONES, layout::WORKTREES]
        .iter()
        .any(|d| prompt.contains(&format!("{d}/")));
    if !tree_dir && !prompt.contains(builder_brief::MARKER) && !prompt.contains(builder_brief::STOP)
    {
        return Vec::new();
    }
    // every registry from the resolver's main checkout: the checkout's own (the new layout's) first, then each clone's (463 T004)
    let pool = builder_pool::pools(&session.main().join(layout::CLONES));
    let said = if send {
        // the knob read from the session's own tree, as `make builder-brief` reads it from its tree
        let reuse = tiers::builder_reuse_at(Path::new(field(&event.input, "cwd")));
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
