// The active task, a check's wait for its decisions, the plan's archive and the push.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use karo_records::features::lookup;
use serde_json::Value;

use super::history::History;
use super::lint;
use super::sections::{leading_tasks, ordered_sections, re, task_sections, TASK_ID};
use super::status::{
    judge_held, owed, owed_for, push_scope, rewritten_scope, section_clear, task_current, Held,
    Scope,
};
use super::today;

// A file's text, or ""; a plan.md read whole, its rolled-over parts too.
fn read(path: &Path) -> String {
    super::once::text(path)
}

fn review_of(dir: &Path) -> Value {
    super::once::record(dir).as_ref().clone()
}

// (the active feature's directory, its active task): this tree's started-task mark (`features::marks::of_tree`: its own newest, never
// another worktree's) when it names this feature and its box is open, else the first open task of `.tooling/feature.json`'s feature.
pub(super) fn active_task(root: &Path) -> (Option<PathBuf>, String) {
    let parsed: Value =
        serde_json::from_str(&read(&karo_os::tooling_home::pointer(root))).unwrap_or(Value::Null);
    let named = parsed["feature_directory"].as_str().unwrap_or("");
    let dir = root.join(lookup::pointed(root, named));
    if named.is_empty() || !karo_records::features::spec_dir::has_tasks(&dir) {
        return (None, String::new());
    }
    let mark: Value = karo_records::features::marks::of_tree(root).unwrap_or(Value::Null);
    let tasks = read(&dir.join("tasks.md"));
    let name = dir.file_name().unwrap_or_default().to_string_lossy();
    if let Some(task) = mark["task"]
        .as_str()
        .filter(|t| !t.is_empty() && mark["feature"] == *name)
    {
        if re(&format!(r"(?m)^- \[ \] {}\b", fancy_regex::escape(task)))
            .is_match(&tasks)
            .unwrap_or(false)
        {
            let task = task.to_owned();
            return (Some(dir), task);
        }
    }
    let first = re(r"(?m)^- \[ \] ([ST]\d+[a-z]?)\b")
        .captures(&tasks)
        .ok()
        .flatten()
        .map_or(String::new(), |c| c[1].to_owned());
    (Some(dir), first)
}

// PROCESS: CHECKS_DECIDE_THEN_FREEZE.decided_first
// Why a check may not be dispatched yet: the active task's decisions carry no current CLEAR verdict.
pub(super) fn decision_refusal(root: &Path) -> String {
    let (dir, task) = active_task(root);
    let Some(dir) = dir.filter(|_| !task.is_empty()) else {
        return String::new();
    };
    let plan = dir.join("plan.md");
    let text = read(&plan);
    let review = review_of(&dir);
    let name = dir.file_name().unwrap_or_default().to_string_lossy();
    let history = History::new(&plan, "HEAD");
    if let Some(section) = task_sections(&text).get(&task) {
        if super::checklist::unreviewed(section)
            || task_current(&review, &text, &task, Some(&history))
            || (owed_for(&dir, &[&task]).is_none()
                && section_clear(&review, section, Some(&history)))
        {
            return String::new();
        }
        let number = name.split('-').next().unwrap_or("");
        return format!("{name} {task}: its plan section carries no current CLEAR verdict - run `make decide F={number} T={task}` and dispatch the MODE 4 review it prints yourself, then fix what it finds");
    }
    owed(&dir).map_or(String::new(), |(rule, reason)| format!("{name} {task}: the plan has no section for this task and its plan-stage review is not current and CLEAR ({rule}): {reason}"))
}

// PROCESS: BUILDER_STOPS_READY_TO_LAND.not_ready_held
// Why a builder of `task` may not stop yet (`karo-gate plan decided <root> <feature> <task>`, the builder-stop guard's question), or "": its
// section carries no current CLEAR verdict - the three ways [`decision_refusal`] reads one, the blocks judged for that task alone
// ([`owed_for`]) - or a found-and-left deferral in it names no filed open task (the decide lint's deferral findings, read again at the
// stop, so a section decided under `DEFER_FORM_OK` is held until its deferral is filed). A feature or task with no section passes: nothing
// here says it owes one.
pub(super) fn task_refusal(root: &Path, feature: &str, task: &str) -> String {
    let Some(dir) = resolve(feature, root) else {
        return String::new();
    };
    // PROCESS: BUILDER_STOPS_READY_TO_LAND.review_replaced
    // a task whose procedure replaces the plan review is decided by its close-out record alone: no section, no verdict and no deferral of a
    // section asked
    if super::procedure::replaces_review(&dir, task) {
        let name = dir.file_name().unwrap_or_default().to_string_lossy();
        return super::procedure::held(&dir, task)
            .map_or_else(String::new, |why| format!("{name} {task}: {why}"));
    }
    let plan = dir.join("plan.md");
    let text = read(&plan);
    let Some(section) = task_sections(&text).remove(task) else {
        return String::new();
    };
    let name = dir.file_name().unwrap_or_default().to_string_lossy();
    let number = name.split('-').next().unwrap_or("");
    let review = review_of(&dir);
    let history = History::new(&plan, "HEAD");
    let mut whys = Vec::new();
    // PROCESS: BUILDER_STOPS_READY_TO_LAND.review_replaced
    if !(super::checklist::unreviewed(&section)
        || task_current(&review, &text, task, Some(&history))
        || (owed_for(&dir, &[task]).is_none() && section_clear(&review, &section, Some(&history))))
    {
        whys.push(format!("its plan section carries no current CLEAR verdict - run `make decide F={number} T={task}` and dispatch the MODE 4 review it prints yourself, then fix what it finds"));
    }
    let deferrals: Vec<_> = lint::decide_findings(&dir, &section, &[])
        .into_iter()
        .filter(lint::Finding::deferral)
        .collect();
    if !deferrals.is_empty() {
        whys.push(format!("a found-and-left deferral names no filed open task - file it (`make task-add F={number} KIND=<kind>/<domain> TITLE=\"...\"`) and name it, or fix it here:\n{}", lint::decide_refusal(&dir, &text, &section, &deferrals, None).trim_end()));
    }
    if whys.is_empty() {
        return String::new();
    }
    format!("{name} {task}: {}", whys.join("; and "))
}

// The feature's ticked tasks. A task archived in tasks-done.md is ticked too, so its section may still move after it.
fn ticked(dir: &Path) -> BTreeSet<String> {
    let tasks = karo_records::features::tasks::all_text(dir).unwrap_or_default();
    re(r"(?m)^- \[[xX]\] ([ST]\d+[a-z]?)\b")
        .captures_iter(&tasks)
        .map_while(Result::ok)
        .map(|c| c[1].to_owned())
        .collect()
}

// The ids a section's heading opens with (`plan_text::leading_tasks`), never every id its words name: a heading can name other tasks as an
// example or as the finding that filed it, and a section that waited for their ticks too could stay in plan.md for good. A heading that
// opens with no id (`### Wave 1 (T01)`) keeps every id it names.
pub(super) fn heading_ids(heading: &str) -> Vec<String> {
    let lead = leading_tasks(heading.trim_start_matches('#').trim());
    if lead.is_empty() {
        return TASK_ID
            .find_iter(heading)
            .map_while(Result::ok)
            .map(|m| m.as_str().to_owned())
            .collect();
    }
    lead.into_iter().map(str::to_owned).collect()
}

// The sections that may move: every section whose tasks are all ticked, its verdict unasked. THE TICK IS THE GATE, as it is for the task's
// line, which moves to tasks-done.md unasked: at review-tier `builder` a tick is refused an unreviewed section, and past it a builder asks
// no plan review, so a verdict asked here would keep every finished section in plan.md, for each plan-section, decide, plan-delta and
// review bundle to read.
//
// Found in the plan's own files, where [`take`] looks for them: in the whole plan the last of them is followed by the open tasks' files, and
// so ends in a line end its file does not hold.
fn archivable(dir: &Path) -> Vec<String> {
    let head = karo_base::held::read(&dir.join("plan.md")).unwrap_or_default();
    let text = super::once::own_plan(dir, &head);
    let done = ticked(dir);
    let mut sections: Vec<String> = Vec::new();
    for (_, sec) in ordered_sections(&text) {
        if !sections.contains(&sec) {
            sections.push(sec);
        }
    }
    let mut out = Vec::new();
    let mut taken: Vec<(usize, usize)> = Vec::new();
    for sec in sections {
        let at = text.find(&sec);
        let heading = sec.lines().next().unwrap_or("");
        let ids = heading_ids(heading);
        // a section is skipped only where it lies WHOLLY inside one already taken. A heading can name a ticked task that has no section of
        // its own, whose "section" is then that heading's block alone; taken first, it must not hide the whole section that starts at the
        // same byte, or the archive leaves the rest of it behind
        let end = at.map(|a| a + sec.len());
        if ids.is_empty()
            || ids.iter().any(|i| !done.contains(i))
            || at
                .zip(end)
                .is_some_and(|(a, z)| taken.iter().any(|(lo, hi)| *lo <= a && z <= *hi))
        {
            continue;
        }
        if let Some(a) = at {
            taken.push((a, a + sec.len()));
        }
        out.push(sec);
    }
    out
}

const MARKER: &str = "\0archived\0";

// `text` (one file of the plan) with the archivable `sections` it holds taken out, one generated line where each run of them stood,
// and the pieces taken, each with its heading's task ids, in order.
fn take(
    text: &str,
    sections: &[String],
    open_bundle: &dyn Fn(&String) -> bool,
    day: &str,
) -> (String, Vec<(String, Vec<String>)>) {
    let mut text = text.to_owned();
    let split = re(r"(?m)^(?=#{2,4} )");
    let mut moved: Vec<(String, Vec<String>)> = Vec::new();
    for sec in sections {
        let ids = heading_ids(sec.lines().next().unwrap_or(""));
        let pieces = pieces_of(&split, sec);
        let pieces: Vec<String> = if text.contains(sec.as_str()) && !pieces.iter().any(open_bundle)
        {
            vec![sec.clone()]
        } else {
            pieces.into_iter().filter(|p| !open_bundle(p)).collect()
        };
        for piece in pieces {
            if text.contains(&piece) {
                text = text.replacen(&piece, MARKER, 1);
                moved.push((piece, ids.clone()));
            }
        }
    }
    if moved.is_empty() {
        return (text, moved);
    }
    let mut pos = 0;
    let mut out = String::new();
    let mut rest = text.as_str();
    while let Some(at) = rest.find(MARKER) {
        out.push_str(&rest[..at]);
        let after = &rest[at..];
        let count = after
            .len()
            .saturating_sub(after.trim_start_matches(MARKER).len())
            / MARKER.len();
        let ids: Vec<&String> = moved[pos..pos + count]
            .iter()
            .flat_map(|(_, i)| i)
            .collect();
        pos += count;
        let first = run_before(&mut out).unwrap_or_else(|| ids[0].clone());
        let _ = writeln!(
            out,
            "<!-- plan-archive: {first} to {} moved to plan-done.md, {day} (feature 375 FR-044) -->",
            ids[ids.len() - 1]
        );
        rest = &rest[at + count * MARKER.len()..];
    }
    out.push_str(rest);
    (out, moved)
}

// Move the archivable sections out of plan.md into plan-done.md, byte for byte, leaving one generated line where each run of them stood;
// the task ids moved. Piece by piece, and only what moved; and again until nothing is left.
pub(super) fn archive(dir: &Path, when: Option<&str>) -> Vec<String> {
    let sections = archivable(dir);
    let done = ticked(dir);
    // a bundle's block (`### T158, T197, ... part B`) is in every listed task's section, so it moves only once every task it lists is
    // ticked: moved with the first, it would be missing for the open ones, whose ticks still ask for it
    let open_bundle = |piece: &String| {
        leading_tasks(
            piece
                .lines()
                .next()
                .unwrap_or("")
                .trim_start_matches('#')
                .trim(),
        )
        .iter()
        .any(|t| !done.contains(*t))
    };
    let day = when.map_or_else(today, str::to_owned);
    let mut moved: Vec<(String, Vec<String>)> = Vec::new();
    // each file a section may stand in, plan.md and its rolled-over parts, edited where the section stands: the sections were found in the
    // whole plan, and a part's are taken from the part
    for file in karo_records::features::archive::plan_parts::files(dir) {
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        let (out, here) = take(&text, &sections, &open_bundle, &day);
        // a file that cannot be written keeps its sections: counted as moved, they would be found again at each pass, with no end
        if !here.is_empty() && std::fs::write(&file, out).is_ok() {
            moved.extend(here);
        }
    }
    if moved.is_empty() {
        return Vec::new();
    }
    let _ = karo_records::features::archive::plan_parts::tidy(dir);
    let done = dir.join("plan-done.md");
    let head = if done.is_file() {
        String::new()
    } else {
        format!("# {} - the plan's finished sections (feature 375 FR-044; no review reads this file)\n\n", dir.file_name().unwrap_or_default().to_string_lossy())
    };
    let appended = format!(
        "{head}<!-- plan-archive: archived {day} -->\n{}",
        moved.iter().map(|(p, _)| p.as_str()).collect::<String>()
    );
    let _ = std::fs::write(&done, read(&done) + &appended);
    let mut ids: Vec<String> = Vec::new();
    for id in moved.into_iter().flat_map(|(_, i)| i) {
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    ids.extend(archive(dir, when));
    ids
}

// The first task id of the run of archive markers `out` ends with (blank lines aside), the run cut from `out` so the new marker takes it
// into one line - or None, `out` untouched, where it ends with none. WHY: a marker of its own for each archive would grow a plan.md that
// stands at its size limit, though a section was moved out of it. The one line names the run's first id to its last, as one archive's run
// of sections is written.
fn run_before(out: &mut String) -> Option<String> {
    let mark =
        re(r"^<!-- plan-archive: ([ST]\d+[a-z]?) to [ST]\d+[a-z]? moved to plan-done\.md, .* -->$");
    let mut cut = None;
    let mut first = None;
    let mut end = out.len();
    while end > 0 {
        let start = out[..end - 1].rfind('\n').map_or(0, |n| n + 1);
        let line = out[start..end].trim_end();
        if !line.is_empty() {
            let Ok(Some(c)) = mark.captures(line) else {
                break;
            };
            first = Some(c[1].to_owned());
            cut = Some(start);
        }
        end = start;
    }
    out.truncate(cut?);
    first
}

fn pieces_of(split: &fancy_regex::Regex, sec: &str) -> Vec<String> {
    let mut starts: Vec<usize> = split
        .find_iter(sec)
        .map_while(Result::ok)
        .map(|m| m.start())
        .collect();
    starts.push(sec.len());
    let mut out = Vec::new();
    let mut last = 0;
    for at in starts {
        if !sec[last..at].trim().is_empty() {
            out.push(sec[last..at].to_owned());
        }
        last = at;
    }
    out
}

fn show(root: &Path, reference: &str, path: &str) -> Option<Vec<u8>> {
    let done = karo_os::spawn::output(
        Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["show", &format!("{reference}:{path}")]),
    )
    .ok()?;
    done.status.success().then_some(done.stdout)
}

// Every feature directory the range touches, in either layout of `specs/`, as its path from the root.
#[must_use]
pub fn touched_features(root: &Path, range: &str) -> Vec<String> {
    let names = super::git_line(root, &["diff", "--name-only", range]);
    let mut out: BTreeSet<String> = BTreeSet::new();
    for name in names.lines() {
        let read = lookup::read(name).filter(|r| !r.file.is_empty());
        if let Some(r) = read.filter(|r| matches!(r.unit, lookup::Unit::Feature(_))) {
            out.insert(r.home.to_owned());
        }
    }
    out.into_iter().collect()
}

// The commit a push's `range` is read from: `a...b`'s merge base, `a..b`'s `a`, a lone ref itself (the hand-in's base, its delta the
// working tree against it); None where it names no commit.
pub(super) fn range_base(root: &Path, range: &str) -> Option<String> {
    let side = |s: &str| if s.is_empty() { "HEAD" } else { s }.to_owned();
    let base = if let Some((a, b)) = range.split_once("...") {
        super::git_line(root, &["merge-base", &side(a), &side(b)])
    } else {
        side(range.split_once("..").map_or(range, |(a, _)| a))
    };
    let sha = super::git_line(
        root,
        &["rev-parse", "--verify", "-q", &format!("{base}^{{commit}}")],
    );
    (!base.is_empty() && !sha.is_empty()).then_some(sha)
}

// Whether `tasks` holds a task ticked as built. A ticked task is a column-zero line, in either case: an indented research box is
// part of its task. A withdrawn one decided nothing and landed nothing, so a feature whose every tick is a withdrawal is a plan still
// being drafted: read as ticked, it would hold every batch for a task nobody built.
fn has_ticked(tasks: &str) -> bool {
    tasks.lines().any(|l| {
        (l.starts_with("- [x] ") || l.starts_with("- [X] "))
            && !karo_records::features::withdrawn_box(l)
    })
}

// (feature dir, rule, reason) for each touched feature with a ticked task and no current CLEAR review, at `reference`.
pub(super) fn push_owed(
    root: &Path,
    range: &str,
    reference: &str,
) -> Vec<(String, &'static str, String)> {
    push_held(root, range, reference)
        .into_iter()
        .map(|(feature, rule, reason, _)| (feature, rule, reason))
        .collect()
}

// [`push_owed`] with the blocks each feature's judgment listed, which the record of a push's honored escape carries.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.push_held`
pub(super) fn push_held(
    root: &Path,
    range: &str,
    reference: &str,
) -> Vec<(String, &'static str, String, Vec<String>)> {
    let base = range_base(root, range);
    touched_features(root, range)
        .into_iter()
        .filter_map(|feature| {
            let (rule, reason, blocks) = held_row(root, base.as_deref(), reference, &feature)?;
            Some((feature, rule, reason, blocks))
        })
        .collect()
}

// What a push from `base` to `reference` is held on for the one `feature` it touches; None where it has no ticked task, or where the push
// asks it no review ([`pushed::asks`]).
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.push_held`
fn held_row(root: &Path, base: Option<&str>, reference: &str, feature: &str) -> Option<Held> {
    // the standalone tasks' home has no list and no plan: each of its tasks is a file, its section in it
    let home = lookup::is_home_dir(Path::new(feature));
    if !home {
        pushed::listed(root, reference, feature).then_some(())?;
    }
    let now = pushed::Side::at(root, reference, feature);
    // `now.tasks` holds the archived tasks too: a feature whose ticked tasks all moved to tasks-done.md still owes its review
    if !has_ticked(&now.tasks) {
        return None;
    }
    let then = base.map(|b| pushed::Side::at(root, b, feature));
    if then.as_ref().is_some_and(|then| !pushed::asks(&now, then)) {
        return None;
    }
    let now = if home {
        now.landing(then.as_ref())
    } else {
        now
    };
    let number = if home {
        karo_text::names::STANDALONE
    } else {
        let name = lookup::read(feature).map_or("", |r| r.unit.name());
        name.split('-').next().unwrap_or_default()
    };
    // the push answers for what it lands and what it changes, never an open task's section nor a block it leaves as it was
    // ([`push_scope`]): the tasks and the plan at the range's base read beside the reference's
    let was = then.as_ref().map(|t| (t.tasks.as_str(), t.plan.as_str()));
    let mut scope = push_scope(&now.tasks, &now.plan, &now.done, was, number);
    // a task whose procedure replaces the plan review is pushed on its close-out record
    scope.procedures = super::procedure::replacing(root, &now.tasks, number);
    // a task the task map at the reference moves out (`make task-move`) took its section to its successor, whose own review answers for it:
    // no block of it is this feature's push's
    let map = show(root, reference, karo_records::features::moved::MAP).unwrap_or_default();
    let moves =
        karo_records::features::moved::parse(&String::from_utf8_lossy(&map)).unwrap_or_default();
    scope
        .tasks
        .retain(|t| karo_records::features::moved::moved_in(&moves, number, t).is_none());
    // the whole plan at the reference, its rolled-over parts too; None where it has no plan.md
    let plan = (home || show(root, reference, &format!("{feature}/plan.md")).is_some())
        .then_some(now.plan.as_bytes());
    let history = History::new(&root.join(feature).join("plan.md"), reference);
    let held = judge_held(
        plan,
        now.review.as_deref(),
        Some(&history),
        &now.done,
        Some(&scope),
    );
    let moved = then
        .as_ref()
        .and_then(|then| rewritten_held(&now, then, &scope, &history));
    both(held, moved)
}

// What a push is held on for the sections of already ticked tasks that it rewrites as it archives them ([`pushed::Side::rewritten`]): each is
// judged as a live section is. WHY: the archive is read as settled, its tasks having answered at their ticks, so a new text would pass
// unread. A task that `scope`'s procedures close on a record of their own owes none.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.push_scope`
fn rewritten_held(
    now: &pushed::Side,
    then: &pushed::Side,
    scope: &Scope,
    history: &History,
) -> Option<Held> {
    let (mut tasks, text, rest) = now.rewritten(then)?;
    tasks.retain(|t| !scope.procedures.tasks.contains_key(t));
    let names: Vec<&str> = tasks.iter().map(String::as_str).collect();
    let how = format!("the archived section of {} is not the one that was reviewed: put the reviewed text back there, or put the section back in plan.md, have it reviewed by `make plan-delta` and archive it as reviewed", names.join(", "));
    let scope = rewritten_scope(scope, tasks);
    let review = now.review.as_deref();
    let (rule, reason, keys) = judge_held(
        Some(text.as_bytes()),
        review,
        Some(history),
        &rest,
        Some(&scope),
    )?;
    Some((rule, format!("{reason}; {how}"), keys))
}

// Two holds of one push as one, which lists the blocks of both; a plan with no review recorded lists none and says all there is to say.
fn both(held: Option<Held>, moved: Option<Held>) -> Option<Held> {
    match (held, moved) {
        (Some((rule, reason, mut keys)), Some((_, more, others))) if !keys.is_empty() => {
            keys.extend(others);
            Some((rule, format!("{reason}; and {more}"), keys))
        }
        (held, moved) => held.or(moved),
    }
}

// The path from `root` of the feature directory named `name`, wherever it stands; its path directly under `specs/` where it stands nowhere,
// for a message that names where it goes.
#[must_use]
pub fn feature_home(root: &Path, name: &str) -> String {
    karo_records::features::spec_dir::rel(root, name)
}

// The path from its tree's root of feature directory `d`, in either layout; nothing is read.
pub(super) fn home_of(d: &Path) -> String {
    lookup::place_of(d).1
}

// A spec directory from a path, a number (`243`) or a directory name; None when not exactly one.
pub(super) fn resolve(feature: &str, root: &Path) -> Option<PathBuf> {
    let given = Path::new(feature);
    if given.is_dir() {
        return Some(given.to_owned());
    }
    if feature.contains('/') {
        return None;
    }
    // by its directory's name, else its number, open or closed
    lookup::dir_named(root, feature).or_else(|| {
        let found = lookup::feature(lookup::At::Tree(root), feature).ok()?;
        Some(root.join(found.path))
    })
}

mod pushed;
pub(super) use pushed::headings_at_head;
pub use pushed::{newly_held, standalone_held, unreviewed};

#[cfg(test)]
mod tests;
