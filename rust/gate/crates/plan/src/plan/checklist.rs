// The filing checklist in place of the plan review: a measurement task, and a task landing no code, answers four questions under its own
// `### T<n> Filing checklist` heading, and its section then owes no plan review, as a wording-only one owes none
// ([`super::sections::wording_only`]). A review of such a task costs as much as any other and seldom blocks, and what it blocks on is one
// of these questions left unanswered.
//
// What each reader holds: every judgment of the plan (the builder's stop, the tick, the push) reads the form alone ([`answered`]), so a
// checklist with an answer missing owes the review; `make decide` reads the tree too ([`refusal`]); the hand-in and the tick refuse code
// the work changed ([`code_among`], asked for both by `rust/gate/crates/task_tick/src/wording.rs`). No verdict is recorded: the answers
// stand in the plan, and are read as they stand.
//
// `make task-add` takes the first three answers of a measurement task and of a `docs` one ([`as_filed`]), the last the builder's at its
// hand-in. A task that has the Measurement question list is asked none of the four, which that list holds: its checklist is the one line
// [`BY_LIST`] and stands once the list's questions due before the work are answered ([`super::questions::measured`]); the hand-in asks for
// the rest. A measurement whose work changes code carries no checklist: it is reviewed, and answers its list as well.
//
// A checklist as filed is part of the task's unfilled stub ([`super::template`]): nothing is decided yet.
//
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.blocks_judged`

use std::fmt::Write as _;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_gate_comments::comment_form::only::{comments_only, terms};
use karo_gate_core::record::repo::cat_blobs;

use super::questions::measured;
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
// The whole checklist of a task whose Measurement list holds its four items.
const BY_LIST: &str =
    "Its items are questions 1, 4 and 10 of this task's Measurement list: answer them there.";
// The words `make task-add` takes the first items' answers by.
const GIVEN: [&str; 3] = ["FIGURES", "POPULATION", "BEFORE"];

static HEADING: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?m)^#{3,4}\s+[ST]\d+[a-z]?(?:,\s*[ST]\d+[a-z]?)*\s+Filing checklist\b.*$")
});
static SMALL: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^\*\*Small change\.\*\*[ \t]+[^\s<]"));
static NEXT_HEAD: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^#{2,4}\s"));
// Where an answer ends inside its checklist: the next item, or an HTML comment on a line of its own. No heading stands between a section
// and the archive markers a tick leaves on its tail (`<!-- plan-archive: T58 to T58 moved ... -->`), so without this the last answer would
// read a marker's task as what was left. The answer ends there, not the body: an item after a comment is an item still.
static ANSWER_END: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^(?:\d+\.\s|<!--)"));
static LEFT: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)\bnothing (?:is )?left\b|\b[ST]\d+[a-z]?\b"));
// What lands no code, beside the entries of [`terms`]: the specs, the run records, the documents but the settings a tool reads, and any other prose but
// that of `.claude/`, `scripts/` and `docs/instructions/`, which agents run on, and `rust/`'s, which the count behind this exemption took as code. A file of no
// kind here is code, so one not foreseen owes the review.
static NO_CODE: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^(?:specs/|dev/|docs/(?!settings/|instructions/)|(?!\.claude/|\.settings/|docs/settings/|docs/instructions/|rust/|scripts/).*\.md$)",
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
                || !karo_base::escape::enough(said)
                || (*n == ITEMS.len() - 1 && !LEFT.is_match(said).unwrap_or(false))
        })
        .map(|n| format!("item {} ({})", n + 1, ITEMS[n].0.trim_end_matches('.')))
        .collect()
}

// Does `section` carry a filing checklist, every item of it answered, there or in its Measurement list? Its tasks' plan review is not owed.
#[must_use]
pub fn answered(section: &str) -> bool {
    body(section).is_some_and(|b| unanswered(b).is_empty() || measured(section) == Some(true))
}

// Is `path` the project's log of its attempts at a source (`attempts-log` of `.settings/project/names.toml`)? A project may have none.
pub(super) fn attempts_log(path: &str) -> bool {
    karo_project::here().file("attempts-log") == Some(path)
}

// Does a change to `path` land code, so that the filing checklist cannot stand in place of the plan review? The attempts log never does:
// the fetch hook appends a row to it at each page read and no builder writes it, so a measurement that reads web pages would otherwise be
// refused its checklist.
#[must_use]
pub fn lands_code(path: &str) -> bool {
    let term = path.strip_prefix(terms()).unwrap_or_default();
    !attempts_log(path) && !term.ends_with(".json") && !NO_CODE.is_match(path).unwrap_or(false)
}

// The first of `paths` whose change since commit `from` lands code: its place does ([`lands_code`]) and its text changes more than comments,
// by the reading that lets `make builder-checks` compile nothing (`comment_form::only`). The new texts are commit `to`'s, or the work
// tree's. A `.md` that lands code is one agents run on, so any line of it counts. A path whose two texts are the same, or missing, shows no
// change of comments and counts too.
#[must_use]
pub fn code_among<'a>(
    root: &Path,
    from: &str,
    to: Option<&str>,
    paths: &'a [String],
) -> Option<&'a String> {
    let placed: Vec<&String> = paths.iter().filter(|p| lands_code(p)).collect();
    let at = |rev: &str| {
        let objects: Vec<String> = placed.iter().map(|p| format!("{rev}:{p}")).collect();
        cat_blobs(root, &objects)
    };
    let in_tree = |p: &&String| {
        let bytes = std::fs::read(root.join(p)).unwrap_or_default();
        String::from_utf8_lossy(&bytes).into_owned()
    };
    let new = to.map_or_else(|| placed.iter().map(in_tree).collect(), at);
    let texts = at(from).into_iter().zip(new);
    let comments = |path: &str, old: &str, new: &str| {
        // what is no text is read with this mark in place of its bytes
        let text = ![old, new]
            .iter()
            .any(|t| t.contains(char::REPLACEMENT_CHARACTER));
        let page = Path::new(path).extension().is_some_and(|e| e == "md");
        text && !page && old != new && comments_only(path, old, new)
    };
    placed
        .iter()
        .zip(texts)
        .find(|(p, (old, new))| !comments(p, old, new))
        .map(|(p, _)| *p)
}

// Does `section` say, on a line of its own, that its task is a small change? The words after it say what changes and why. The hand-in and
// the tick count the lines (`rust/gate/crates/task_tick/src/wording/small.rs`), since only the finished diff says how small it is.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.small_change_unreviewed`
#[must_use]
pub fn says_small_change(section: &str) -> bool {
    SMALL.is_match(section).unwrap_or(false)
}

// Does `section` stand in a form whose process rule is judged only once its work has landed: a small change, or a filing checklist answered?
pub(super) fn judged_landed(section: &str) -> bool {
    says_small_change(section) || answered(section)
}

// Is `section` one no plan review is owed for: wording alone, a small change, or its filing checklist answered?
pub(super) fn unreviewed(section: &str) -> bool {
    wording_only(section) || judged_landed(section)
}

// What `make decide` says of `shown`'s `section` where no plan review is owed for it, or None.
pub(super) fn said(section: &str, shown: &str) -> Option<String> {
    if wording_only(section) {
        return Some(format!("decide: {shown}'s section is wording only - no plan review is owed and no bundle is built; `make tick` checks its commits against it"));
    }
    if says_small_change(section) {
        return Some(format!("decide: {shown}'s section says small change - no plan review is owed and no bundle is built; the hand-in and `make tick` count its code lines and refuse it from `small-change-lines` on (make tiers), where the review is owed"));
    }
    answered(section).then(|| format!("decide: {shown}'s filing checklist stands in place of the plan review - none is owed and no bundle is built; the hand-in and `make tick` refuse it if the work lands code"))
}

// The unfilled checklist of the tasks `shown`, whose section is `section`.
pub(super) fn template(shown: &str, section: &str) -> String {
    if measured(section).is_some() {
        return format!("### {shown} {HEAD}\n\n{BY_LIST}");
    }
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
        .filter(|n| answers[*n].starts_with('<') || !karo_base::escape::enough(&answers[*n]))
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

// The checklist `make task-add` writes for a task that is given the Measurement list, `{T}` for the id.
#[must_use]
pub fn by_list() -> String {
    format!("\n### {{T}} {HEAD}\n\n{BY_LIST}\n")
}

// Does `section`, its id still `{T}`, carry a filing checklist?
#[must_use]
pub fn carries(section: &str) -> bool {
    body(&section.replace("{T}", "T1")).is_some()
}

// `task`'s checklist in `text` as it was filed, its last item still the form's own words, or [`BY_LIST`] in the items' place; None once the builder answers it.
pub(super) fn filed<'a>(text: &'a str, task: &str) -> Option<&'a str> {
    let heading = format!("### {task} {HEAD}\n\n");
    let rest = &text[text.find(&heading)?..];
    let mut end = heading.len();
    if rest[end..].split('\n').next() == Some(BY_LIST) {
        return Some(&rest[..rest.len().min(end + BY_LIST.len() + 1)]);
    }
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
pub(in crate::plan) fn changed(root: &Path) -> Vec<String> {
    let mut paths = super::small::tracked(root);
    paths.extend(karo_base::untracked::under(root, &[]));
    paths
}

// Is `root` a tree of the builders' pool, whose changes are one task's work? The coordinator's holds several tasks'.
pub(in crate::plan) fn builders(root: &Path) -> bool {
    let Some(common) = karo_text::layout::common_dir(root) else {
        return false;
    };
    karo_text::builder_pool::read(&common)
        .iter()
        .any(|t| t.tree == root)
}

// Why `make decide` refuses `section`, the plan of the tasks `shown` of `spec_dir` in the tree `root`, on its filing checklist, or None:
// one beside code, one with an item unanswered, one naming no open task for what is left; or none written, in a builder's tree that has
// changed something outside `specs/` and no code, where the review would be dispatched in its place, unless the section says small change
// (S2009).
pub(super) fn refusal(root: &Path, spec_dir: &Path, section: &str, shown: &str) -> Option<String> {
    if wording_only(section) {
        return None;
    }
    let paths = changed(root);
    let code = code_among(root, "HEAD", None, &paths);
    let Some(body) = body(section) else {
        let work = paths
            .iter()
            .any(|p| !attempts_log(p) && !p.starts_with("specs/"));
        let owed = work && code.is_none() && !says_small_change(section);
        return (owed && builders(root)).then(|| {
            format!(
                "{shown}'s work lands no code, so a filing checklist takes the place of its plan review (code still to come: build it first). Add it to the section, each item answered, then make decide again:\n\n{}\n",
                template(shown, section)
            )
        });
    };
    if let Some(path) = code {
        return Some(beside_code(shown, path));
    }
    let gaps = unanswered(body);
    // its Measurement list holds the items, and its own answers are asked for beside this
    if !gaps.is_empty() && measured(section).is_some() {
        return None;
    }
    if !gaps.is_empty() {
        return Some(format!(
            "{shown}'s filing checklist leaves {} unanswered - write it as:\n\n{}\n",
            gaps.join(", "),
            template(shown, section)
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
