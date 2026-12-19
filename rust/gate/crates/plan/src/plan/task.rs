// The active task, a check's wait for its decisions, the plan's archive and the push (feature 449 T066, from `plan_gate.py`).

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

use super::history::History;
use super::lint;
use super::sections::{leading_tasks, ordered_sections, re, task_sections, TASK_ID};
use super::status::{judge_held, owed, owed_for, push_scope, section_clear, task_current, RECORD};
use super::today;

// A file's text, or ""; a plan.md read whole, its rolled-over parts too (477 T238, `once::read`).
fn read(path: &Path) -> String {
    super::once::text(path)
}

fn review_of(dir: &Path) -> Value {
    serde_json::from_str(&read(&dir.join(RECORD))).unwrap_or(serde_json::json!({}))
}

// (the active feature's directory, its active task): this tree's started-task mark (`features::marks::of_tree`, 451 T254: its own
// newest, never another worktree's) when it names this feature and its box is open, else the first open task of
// `.tooling/feature.json`'s feature.
pub(super) fn active_task(root: &Path) -> (Option<PathBuf>, String) {
    let parsed: Value =
        serde_json::from_str(&read(&l7r_base::tooling_home::pointer(root))).unwrap_or(Value::Null);
    let named = parsed["feature_directory"]
        .as_str()
        .unwrap_or("")
        .trim_end_matches('/');
    let dir = root.join(named);
    if named.is_empty() || !dir.join("tasks.md").is_file() {
        return (None, String::new());
    }
    let mark: Value = l7r_records::features::marks::of_tree(root).unwrap_or(Value::Null);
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
    let first = re(r"(?m)^- \[ \] (T\d+[a-z]?)\b")
        .captures(&tasks)
        .ok()
        .flatten()
        .map_or(String::new(), |c| c[1].to_owned());
    (Some(dir), first)
}

// Why a check may not be dispatched yet (feature 375 FR-003(a)): the active task's decisions carry no current CLEAR verdict.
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
    owed(&dir).map_or(String::new(), |(rule, reason)| format!("{name} {task}: the plan has no section for this task and its plan-stage review is not current and CLEAR ({rule}) - decide first (feature 375 FR-003a): {reason}"))
}

// Why a builder of `task` may not stop yet (feature 451 T84; `l7r-gate plan decided <root> <feature> <task>`, the builder-stop guard's
// question), or "": its section carries no current CLEAR verdict - the three ways [`decision_refusal`] reads one, the blocks judged for
// that task alone ([`owed_for`]) - or a found-and-left deferral in it names no filed open task (the decide lint's deferral findings,
// read again at the stop, so a section decided under `DEFER_FORM_OK` is held until its deferral is filed). A feature or task with no
// section passes: nothing here says it owes one.
pub(super) fn task_refusal(root: &Path, feature: &str, task: &str) -> String {
    let Some(dir) = resolve(feature, root) else {
        return String::new();
    };
    // a task whose procedure replaces the plan review is decided by its close-out record alone (485 T04, plan D5): no section, no
    // verdict and no deferral of a section asked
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
        whys.push(format!("a found-and-left deferral names no filed open task - file it (`make task-add F={number} TITLE=\"...\"`) and name it, or fix it here:\n{}", lint::decide_refusal(&dir, &text, &section, &deferrals, None).trim_end()));
    }
    if whys.is_empty() {
        return String::new();
    }
    format!("{name} {task}: {}", whys.join("; and "))
}

// The task sections `make plan-archive` may move (D62): every task their heading names ticked, and their verdict CLEAR.
// The feature's ticked tasks: a task archived in tasks-done.md is ticked (feature 449 T142), so its section may move once its review
// turns CLEAR after the task did.
fn ticked(dir: &Path) -> BTreeSet<String> {
    let tasks = l7r_records::features::tasks::all_text(dir).unwrap_or_default();
    re(r"(?m)^- \[[xX]\] (T\d+[a-z]?)\b")
        .captures_iter(&tasks)
        .map_while(Result::ok)
        .map(|c| c[1].to_owned())
        .collect()
}

// The ids a section's heading opens with (`plan_text::leading_tasks`), never every id its words name. WHY (462 T555): 451 T18's heading,
// `### T18 (FR-011: T="T1,T2" read as one task ...)`, named T1 and T2 as its example, which no tick ever ticks, so its finished
// section stood in a closed feature's plan.md (observed 2026-11-27, method: `make plan-archive F=451` on a copy, then each remaining
// section's heading read against its ids).
// A heading that opens with no id (feature 375's `### Wave 1 (T01)`) keeps every id it names.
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

// The sections that may move: every section whose tasks are all ticked, its verdict unasked (464 T141). THE TICK IS THE GATE, as it
// is for the task's line, which moves to tasks-done.md unasked: at review-tier `builder` a tick is refused an unreviewed section, and
// at `develop-to-main` a builder writes no section and asks no plan review, its stub never CLEAR - so until 464 T141 asking a current
// verdict here kept every such stub in plan.md: 461's held 110 task sections with 5 tasks open (323 KB), 464's 124 with 10 (240 KB),
// on 2026-11-30, and each plan-section, decide, plan-delta and review bundle read them all. 462 T555 had dropped the ask for a closed
// feature alone (`make archive-split`).
fn archivable(dir: &Path) -> Vec<String> {
    let text = read(&dir.join("plan.md"));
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
        // a section is skipped only where it lies WHOLLY inside one already taken (451 T487): T475's heading named the ticked 451 T451,
        // whose "section" was that heading block alone; taken first, it hid T475's whole section, which starts at the same byte, and the
        // archive left `### T475 Approach` behind to refuse a landing's later ticks (2026-11-27)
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

// Move the archivable sections out of plan.md into plan-done.md (D62), byte for byte, leaving one generated line where each run of
// them stood; the task ids moved. Piece by piece, and only what moved; and again until nothing is left (features 449, 444 T20).
pub(super) fn archive(dir: &Path, when: Option<&str>) -> Vec<String> {
    let sections = archivable(dir);
    let done = ticked(dir);
    // a bundle's block (451 T141: `### T158, T197, ... part B`) is in every listed task's section, so it moves only once every task it
    // lists is ticked: 449's batch landing, 2026-11-22, archived T197's section with the shared part B 35 open tasks still owed, and
    // each of their ticks refused for want of it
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
    // each file a section may stand in, plan.md and its rolled-over parts (477 T238), edited where the section stands: the
    // sections were found in the whole plan, and a part's are taken from the part
    for file in l7r_records::features::archive::plan_parts::files(dir) {
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        let (out, here) = take(&text, &sections, &open_bundle, &day);
        if !here.is_empty() {
            let _ = std::fs::write(&file, out);
            moved.extend(here);
        }
    }
    if moved.is_empty() {
        return Vec::new();
    }
    let _ = l7r_records::features::archive::plan_parts::tidy(dir);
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

// The first task id of the run of archive markers `out` ends with (blank lines aside), the run cut from `out` so the new marker
// takes it into one line - or None, `out` untouched, where it ends with none. WHY (484 T60): each archive left a marker of 92
// bytes beside the last, so a plan.md held at its md-size row grew past it where a tick moved a section filed after them (477's,
// 25,200 bytes against its 25,108 row, `make static` red on 2026-12-09); one line for the run keeps a moved section from growing
// the file. FR-044's one line naming them stands: the run's first id to its last, as one archive's run of sections is written.
fn run_before(out: &mut String) -> Option<String> {
    let mark =
        re(r"^<!-- plan-archive: (T\d+[a-z]?) to T\d+[a-z]? moved to plan-done\.md, .* -->$");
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
    let done = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["show", &format!("{reference}:{path}")])
        .output()
        .ok()?;
    done.status.success().then_some(done.stdout)
}

// Every `specs/NNN-*` directory the range touches (the closing check's push form reads it in process too, feature 449 T127).
#[must_use]
pub fn touched_features(root: &Path, range: &str) -> Vec<String> {
    let names = super::git_line(root, &["diff", "--name-only", range]);
    let mut out: BTreeSet<String> = BTreeSet::new();
    for name in names.lines() {
        let mut parts = name.split('/');
        if let (Some("specs"), Some(dir), Some(_)) = (parts.next(), parts.next(), parts.next()) {
            out.insert(format!("specs/{dir}"));
        }
    }
    out.into_iter().collect()
}

// The commit a push's `range` is read from (477 T317): `a...b`'s merge base, `a..b`'s `a`, a lone ref itself (the hand-in's base, its
// delta the working tree against it); None where it names no commit.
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

// A ticked task is a column-zero line, in either case: an indented research box is part of its task.
fn has_ticked(tasks: &str) -> bool {
    tasks
        .lines()
        .any(|l| l.starts_with("- [x] ") || l.starts_with("- [X] "))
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

// [`push_owed`] with the blocks each feature's judgment listed, which the record of a push's honored escape carries (451 T262).
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.push_held`
pub(super) fn push_held(
    root: &Path,
    range: &str,
    reference: &str,
) -> Vec<(String, &'static str, String, Vec<String>)> {
    let mut out = Vec::new();
    let base = range_base(root, range);
    for feature in touched_features(root, range) {
        if show(root, reference, &format!("{feature}/tasks.md")).is_none() {
            continue;
        }
        // ...or a ticked task archived in tasks-done.md (feature 449 T142): a feature whose ticked tasks all moved still owes its review
        // either layout at the reference: the flat files, or their parts under archive/ (451 T537)
        let at = |rel: &str| {
            show(root, reference, &format!("{feature}/{rel}"))
                .map(|b| String::from_utf8_lossy(&b).into_owned())
        };
        let archived =
            l7r_records::features::archive::text(&at, l7r_records::features::archive::TASKS_DONE);
        // the open tasks at the reference read whole, a rolled-over tasks.md's parts too (477 T330)
        let open = l7r_records::features::archive::tasks_parts::full_with(&at);
        let tasks = l7r_records::features::tasks::joined(&open, &archived);
        if !has_ticked(&tasks) {
            continue;
        }
        let review = show(root, reference, &format!("{feature}/{RECORD}"))
            .map(|r| String::from_utf8_lossy(&r).into_owned());
        // the whole plan at the reference, its rolled-over parts too (477 T238); None where it has no plan.md
        let plan = show(root, reference, &format!("{feature}/plan.md"))
            .map(|_| l7r_records::features::archive::plan_parts::full_with(&at).into_bytes());
        let done =
            l7r_records::features::archive::text(&at, l7r_records::features::archive::PLAN_DONE);
        let history = History::new(&root.join(&feature).join("plan.md"), reference);
        // the push answers for what it lands and what it changes, never an open task's section (feature 451 T84) nor a block it
        // leaves as it was (477 T317, `push_scope`): the tasks and the plan at the range's base read beside the reference's
        let then = base.as_deref().map(|b| {
            let at = |rel: &str| {
                show(root, b, &format!("{feature}/{rel}"))
                    .map(|t| String::from_utf8_lossy(&t).into_owned())
            };
            let tasks = l7r_records::features::tasks::joined(
                &l7r_records::features::archive::tasks_parts::full_with(&at),
                &l7r_records::features::archive::text(
                    &at,
                    l7r_records::features::archive::TASKS_DONE,
                ),
            );
            (
                tasks,
                l7r_records::features::archive::plan_parts::full_with(&at),
            )
        });
        let text = String::from_utf8_lossy(plan.as_deref().unwrap_or_default());
        let number = feature.trim_start_matches("specs/");
        let number = number.split('-').next().unwrap_or_default();
        let mut scope = push_scope(
            &tasks,
            &text,
            &done,
            then.as_ref().map(|(t, p)| (t.as_str(), p.as_str())),
            number,
        );
        // a task whose procedure replaces the plan review is pushed on its close-out record (485 T04, plan D5)
        scope.procedures = super::procedure::replacing(root, &tasks, number);
        // a task the task map at the reference moves out (`make task-move`, 489 T27, plan D4) took its section to its successor,
        // whose own review answers for it: no block of it is this feature's push's
        let map = show(root, reference, l7r_records::features::moved::MAP).unwrap_or_default();
        let moves =
            l7r_records::features::moved::parse(&String::from_utf8_lossy(&map)).unwrap_or_default();
        scope
            .tasks
            .retain(|t| l7r_records::features::moved::moved_in(&moves, number, t).is_none());
        if let Some((rule, reason, blocks)) = judge_held(
            plan.as_deref(),
            review.as_deref(),
            Some(&history),
            &done,
            Some(&scope),
        ) {
            out.push((feature, rule, reason, blocks));
        }
    }
    out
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
    let specs = root.join("specs");
    if specs.join(feature).is_dir() {
        return Some(specs.join(feature));
    }
    let prefix = format!("{feature}-");
    let hits: Vec<PathBuf> = std::fs::read_dir(&specs)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with(&prefix) && e.path().is_dir())
        .map(|e| e.path())
        .collect();
    if hits.len() == 1 {
        hits.into_iter().next()
    } else {
        None
    }
}

#[cfg(test)]
mod tests;
