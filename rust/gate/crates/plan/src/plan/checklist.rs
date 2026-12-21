// THE FILING CHECKLIST IN PLACE OF THE PLAN REVIEW (489 T89; the GM 2026-12-18, `specs/489-lane-builder-followups-2/request.md`,
// "the audit's answers"): a measurement task, and a task landing no code, answers four questions under its own
// `### T<n> Filing checklist` heading, and its section then owes no plan review, as a wording-only one owes none
// ([`super::sections::wording_only`]). WHY: 489 T82 priced 73 such passes at 9.5 M tokens and 1.68 h for 4 BLOCKED, every one
// answered in text alone, and both blocked measurements had left one of these questions unanswered
// (`docs/records/measurements/2026-12-18/489-t82-task-reviews/results.md`).
//
// What each reader holds: every judgment of the plan (the builder's stop, the tick, the push) reads the form alone ([`answered`]),
// so a checklist with an answer missing owes the review; `make decide` reads the tree too ([`refusal`]); the hand-in and the tick
// refuse code the work changed ([`lands_code`], asked by the task gate's `wording.rs`). No verdict is recorded: the answers stand
// in the plan, and are read as they stand.
//
// ASKED AT FILING: `make task-add` takes the first three answers of a measurement task and of a `docs` one ([`as_filed`]), the last the
// builder's at its hand-in. A checklist as filed is part of the task's unfilled stub ([`super::template`]): nothing is decided yet.
//
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.blocks_judged`

use std::fmt::Write as _;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_records::attempts::LOG;

use super::sections::{re, wording_only};

// Each question, as its item opens it, and what its answer holds.
const ITEMS: [(&str, &str); 4] = [
    (
        "Every figure the line names.",
        "each figure and part the task's line asks for, and where the work gives it",
    ),
    (
        "The population and the share sampled.",
        "how many there are, how many were read and how they were chosen; no figures: what was read",
    ),
    (
        "What it must run before.",
        "the tasks that wait for it, and what it waited for; or that nothing waits",
    ),
    (
        "What is left and where filed.",
        "`Nothing left.`, or each part left and its open task, `filed as T<m>`",
    ),
];

// The rest of the checklist's heading, after the task's id.
const HEAD: &str = "Filing checklist (in place of the plan review)";
// The words `make task-add` takes the first items' answers by.
const GIVEN: [&str; 3] = ["FIGURES", "POPULATION", "BEFORE"];

static HEADING: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^#{3,4}\s+T\d+[a-z]?(?:,\s*T\d+[a-z]?)*\s+Filing checklist\b.*$"));
static NEXT_HEAD: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^#{2,4}\s"));
// Where an answer ends inside its checklist: the next item, or an HTML comment on a line of its own. WHY (500 T34): no heading stands
// between a section and the archive markers a tick leaves on its tail (`<!-- plan-archive: T58 to T58 moved ... -->`), so 495 T55's last
// answer read T58 as what was left (2026-12-21). The answer ends there, not the body: an item after a comment is an item still.
static ANSWER_END: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^(?:\d+\.\s|<!--)"));
static LEFT: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\bnothing (?:is )?left\b|\bT\d+[a-z]?\b"));
// What lands no code: the specs, the run records, a glossary entry, the documents but the settings a tool reads, and any other prose
// but `.claude/`'s and `scripts/`'s, which agents run on, and `rust/`'s (489 T82's count, which priced this, took both as code). A file of no kind here is code, so one not foreseen owes the review.
static NO_CODE: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^(?:specs/|dev/|docs/(?!settings/)|l7r/diagram/interactive/assets/glossary/[^/]+\.json$|(?!\.claude/|docs/settings/|rust/|scripts/).*\.md$)",
    )
});

// The body of `section`'s filing checklist, or None where it has none.
fn body(section: &str) -> Option<&str> {
    let rest = &section[HEADING.find(section).ok().flatten()?.end()..];
    let next = NEXT_HEAD.find(rest).ok().flatten();
    Some(next.map_or(rest, |n| &rest[..n.start()]))
}

// Item `n`'s answer in a checklist's `body`, "" where the item is missing.
fn answer(body: &str, n: usize) -> &str {
    let opening = format!("\n{}. **{}**", n + 1, ITEMS[n].0);
    let Some((_, rest)) = body.split_once(&opening) else {
        return "";
    };
    let next = ANSWER_END.find(rest).ok().flatten();
    next.map_or(rest, |m| &rest[..m.start()]).trim()
}

// The numbers of the items `body` leaves unanswered: missing, the template's own `<prompt>`, under the two words and eight
// characters an escape's reason owes, or - the last - saying neither that nothing is left nor a task.
fn unanswered(body: &str) -> Vec<String> {
    (0..ITEMS.len())
        .filter(|n| {
            let said = answer(body, *n);
            said.starts_with('<')
                || !l7r_base::escape::enough(said)
                || (*n == ITEMS.len() - 1 && !LEFT.is_match(said).unwrap_or(false))
        })
        .map(|n| format!("item {} ({})", n + 1, ITEMS[n].0.trim_end_matches('.')))
        .collect()
}

// Does `section` carry a filing checklist, every item of it answered? Its tasks' plan review is not owed.
#[must_use]
pub fn answered(section: &str) -> bool {
    body(section).is_some_and(|b| unanswered(b).is_empty())
}

// Does a change to `path` land code, so that the filing checklist cannot stand in place of the plan review? The attempts log never
// does: the fetch hook appends a row to it at each page read, and no builder writes it (497 T49: 497 T42, a measurement that read web
// pages, was refused its checklist for 26 such rows).
#[must_use]
pub fn lands_code(path: &str) -> bool {
    path != LOG && !NO_CODE.is_match(path).unwrap_or(false)
}

// Is `section` one no plan review is owed for: wording alone, or its filing checklist answered?
pub(super) fn unreviewed(section: &str) -> bool {
    wording_only(section) || answered(section)
}

// What `make decide` says of `shown`'s `section` where no plan review is owed for it, or None.
pub(super) fn said(section: &str, shown: &str) -> Option<String> {
    if wording_only(section) {
        return Some(format!("decide: {shown}'s section is wording only - no plan review is owed and no bundle is built; `make tick` checks its commits against it"));
    }
    answered(section).then(|| format!("decide: {shown}'s filing checklist stands in place of the plan review - none is owed and no bundle is built; the hand-in and `make tick` refuse it if the work lands code"))
}

// The unfilled checklist of the tasks `shown`.
fn template(shown: &str) -> String {
    let items: Vec<String> = (0..ITEMS.len()).map(prompt).collect();
    format!("### {shown} {HEAD}\n\n{}", items.join("\n"))
}

// Item `n`'s opening, its answer to follow.
fn asks(n: usize) -> String {
    format!("{}. **{}** ", n + 1, ITEMS[n].0)
}

// Item `n` unanswered, as the form prints it.
fn prompt(n: usize) -> String {
    format!("{}<{}>", asks(n), ITEMS[n].1)
}

// The checklist `make task-add` writes after a task's section, `{T}` for the id: the first items with `answers`, the last for the
// builder to answer.
//
// # Errors
// Each answer missing or too short to be one, as the words that give it.
pub fn as_filed(answers: &[String; 3]) -> Result<String, String> {
    let missing: Vec<String> = (0..GIVEN.len())
        .filter(|n| answers[*n].starts_with('<') || !l7r_base::escape::enough(&answers[*n]))
        .map(|n| format!("{}=\"<{}>\"", GIVEN[n], ITEMS[n].1))
        .collect();
    if !missing.is_empty() {
        return Err(missing.join(" "));
    }
    let said: String = (0..GIVEN.len()).fold(String::new(), |mut folded, n| {
        let _ = writeln!(folded, "{}{}", asks(n), answers[n]);
        folded
    });
    let last = prompt(GIVEN.len());
    Ok(format!("\n### {{T}} {HEAD}\n\n{said}{last}\n"))
}

// Does `section`, its id still `{T}`, carry a filing checklist?
#[must_use]
pub fn carries(section: &str) -> bool {
    body(&section.replace("{T}", "T1")).is_some()
}

// `task`'s checklist in `text` as it was filed, its last item still the form's own words; None once the builder answers it.
pub(super) fn filed<'a>(text: &'a str, task: &str) -> Option<&'a str> {
    let heading = format!("### {task} {HEAD}\n\n");
    let rest = &text[text.find(&heading)?..];
    let mut end = heading.len();
    for n in 0..ITEMS.len() {
        let line = rest[end..].split('\n').next()?;
        let last = n + 1 == ITEMS.len();
        if !line.starts_with(&asks(n)) || (last && line != prompt(n)) {
            return None;
        }
        end = rest.len().min(end + line.len() + 1);
    }
    Some(&rest[..end])
}

// `plan` without `task`'s checklist as filed and the blank line after it.
pub(super) fn without_filed(plan: &str, task: &str) -> String {
    let Some(block) = filed(plan, task) else {
        return plan.to_owned();
    };
    let whole = format!("{block}\n");
    let gone = if plan.contains(&whole) { &whole } else { block };
    plan.replacen(gone, "", 1)
}

// The paths the tree `root` changes against its HEAD, tracked and untracked: a builder's whole work, which it never commits.
fn changed(root: &Path) -> Vec<String> {
    let asks: [&[&str]; 2] = [
        &["diff", "--name-only", "HEAD"],
        &["ls-files", "--others", "--exclude-standard"],
    ];
    asks.iter()
        .filter_map(|args| {
            let out = std::process::Command::new("git")
                .arg("-C")
                .arg(root)
                .args(*args)
                .output()
                .ok()?;
            Some(String::from_utf8_lossy(&out.stdout).into_owned())
        })
        .flat_map(|text| text.lines().map(str::to_owned).collect::<Vec<_>>())
        .collect()
}

// Is `root` a tree of the builders' pool, whose changes are one task's work? The coordinator's holds several tasks'.
pub(super) fn builders(root: &Path) -> bool {
    let Some(common) = l7r_base::layout::common_dir(root) else {
        return false;
    };
    l7r_base::builder_pool::read(&common)
        .iter()
        .any(|t| t.tree == root)
}

// Why `make decide` refuses `section`, the plan of the tasks `shown` of `spec_dir` in the tree `root`, on its filing checklist, or
// None: one beside code, one with an item unanswered, one naming no open task for what is left; or, in a builder's tree whose work is
// done and lands no code, none written, where the review would be dispatched in its place.
pub(super) fn refusal(root: &Path, spec_dir: &Path, section: &str, shown: &str) -> Option<String> {
    if wording_only(section) {
        return None;
    }
    let paths = changed(root);
    let code = paths.iter().find(|p| lands_code(p));
    let Some(body) = body(section) else {
        let work = paths.iter().any(|p| p != LOG && !p.starts_with("specs/"));
        return (work && code.is_none() && builders(root)).then(|| {
            format!(
                "{shown}'s work lands no code, so a filing checklist takes the place of its plan review (code still to come: build it first). Add it to the section, each item answered, then make decide again:\n\n{}\n",
                template(shown)
            )
        });
    };
    if let Some(path) = code {
        return Some(beside_code(shown, path));
    }
    let gaps = unanswered(body);
    if !gaps.is_empty() {
        return Some(format!(
            "{shown}'s filing checklist leaves {} unanswered - write it as:\n\n{}\n",
            gaps.join(", "),
            template(shown)
        ));
    }
    let left = answer(body, ITEMS.len() - 1);
    super::lint::none_open(spec_dir, left).map(|ids| format!("{shown}'s filing checklist files what is left as {ids}, no open task - file it (make task-add) and name its id, or write `Nothing left.`"))
}

// The refusal of a checklist whose work changed `path`, code: the review's way back.
#[must_use]
pub fn beside_code(shown: &str, path: &str) -> String {
    format!("{shown}'s filing checklist is for work that lands no code, but {path} changed - delete the `Filing checklist` block, then make decide and the plan review it prints")
}
