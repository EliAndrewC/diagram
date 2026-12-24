// A feature's finished records cut into parts: `plan-done.md` and `tasks-done.md` moved, whole task by whole task, into parts
// of at most [`MD_BOUND`] bytes under `archive/`, with a machine index (`archive/index.json`: each part, and each task's parts)
// and a note for a reader (`archive/INDEX.md`, "Load this file when:").
//
// WHY: a large feature's records grow to megabytes, and a session that opens or greps one whole spends its context on it, as a
// tool that wants one task's section spends its time.
//
// THE CUT: runs of whole tasks in the record's own order ([`cut`] says why not the ids'), packed under a byte bound. A fixed
// range of ids would bound nothing, since a task's text may be a few hundred bytes or tens of thousands. Each part is named for
// its sequence and its lowest and highest id for a reader's eye; a tool finds a task's parts by the index alone, never by the
// name, because the ranges overlap.
//
// THE LAYOUT IS EITHER: a feature with no `archive/` is read from its flat files; one with it is read as every part in order
// and then the flat file, the tail a tick wrote since the last fold. [`fold`] moves a flat file into new parts: where
// `archive/` stands (the tick runs it after its archive step), where a flat record stands past [`TRIGGER`] bytes, so that no
// record waits for someone to run a command, or where `make archive-split` forces it. A fold cuts the two records only: the
// plan review's cut is `make archive-split`'s, and the report's is [`report`]'s.

use std::fmt::Write as _;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::{json, Value};

use l7r_base::plan_text::leading_tasks;

// The parts' directory, in the feature directory.
pub const DIR: &str = "archive";
// The machine index, feature-relative.
pub const INDEX: &str = "archive/index.json";
// The reader's note, feature-relative.
pub const NOTE: &str = "archive/INDEX.md";
// The archived plan sections.
pub const PLAN_DONE: &str = "plan-done.md";
// The archived (ticked) tasks.
pub const TASKS_DONE: &str = "tasks-done.md";
// The records cut into parts.
pub const RECORDS: [&str; 2] = [PLAN_DONE, TASKS_DONE];
// The plan review record: its closed tasks' entries cut into JSON parts under `archive/plan-review/` by the plan crate's split,
// its live entries left flat in the file's own format, so that its writers, its merge driver and the gate read one file of one
// form.
pub const REVIEW: &str = "plan-review.json";
// A plan review JSON part's most bytes ([`REVIEW`], cut by the plan crate's split), except that a single group larger than it
// stands in a part alone. 64 KiB is a guess: about 16,000 tokens at 4 bytes a token, under the Read tool's cap for one call.
// PROCESS: PLAN_READ_BY_SECTION.review_cut
pub const BOUND: usize = 65_536;

// A Markdown part's most bytes, its header line counted: the md-size bar (`l7r-gate check md-size`'s `CAP`), which
// `docs/settings/md-rolling.jsonl` holds every part and flat record to (`rolls` true).
// PROCESS: MARKDOWN_SIZE_CAPPED.bar_refused
pub const MD_BOUND: usize = 20_000;

// The bytes a Markdown part keeps for its header line, so its body is packed under [`MD_BOUND`] less this. The line is about
// 120 bytes and the feature's name.
// PROCESS: GUESS
const HEAD_ROOM: usize = 512;

// A flat record's most bytes before a tick folds it unasked: the md-size bar, [`MD_BOUND`]. A tick appends, then folds, so a
// flat record stands within the bar after every tick.
pub const TRIGGER: usize = MD_BOUND;

// A heading a plan part may be cut at: a task's section opens at a level-2 or level-3 heading.
static CUT: LazyLock<Regex> = LazyLock::new(|| build(r"^#{2,3} (.*)"));
// A task's block in tasks-done.md opens at a column-0 box.
static BOX: LazyLock<Regex> = LazyLock::new(|| build(r"^- \[[ xX]\] ([ST]\d+[a-z]?)?"));

fn build(pattern: &str) -> Regex {
    l7r_base::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// A reader of a feature directory's file by its feature-relative path: the working tree's ([`files`]), or a revision's (`git show`).
pub type Read<'a> = &'a dyn Fn(&str) -> Option<String>;

// The working tree's reader of feature directory `d`.
pub fn files(d: &Path) -> impl Fn(&str) -> Option<String> + '_ {
    move |rel| std::fs::read_to_string(d.join(rel)).ok()
}

// The index (an empty object where none stands or it does not parse).
fn index(read: Read) -> Value {
    read(INDEX)
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_else(|| json!({}))
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

// `record`'s `parts`, in order, then its flat file, each text ending in a line break.
fn joined(read: Read, parts: &[String], record: &str) -> String {
    let mut out = String::new();
    // a part's own header line is no record text: left in, it would join the section before it (the last of the part before)
    let body = |t: String| match t.split_once("\n\n") {
        Some((head, rest)) if head.starts_with("# ") && !head.contains('\n') => rest.to_owned(),
        _ => t,
    };
    for text in parts
        .iter()
        .filter_map(|p| read(&format!("{DIR}/{p}")).map(body))
        .chain(read(record))
    {
        out += &text;
        if !out.is_empty() && !out.ends_with('\n') {
            out.push('\n');
        }
    }
    out
}

// Every text of `record` (its parts, then its flat file): for a reader that must see all of it. A by-task reader takes [`task_text`].
#[must_use]
pub fn text(read: Read, record: &str) -> String {
    joined(read, &strings(&index(read)["parts"][record]), record)
}

// The feature-relative paths of `record`'s parts, in order, as the index names them: what [`text`] reads before the flat file,
// so that a reader of a revision can fetch them in one git call.
#[must_use]
pub fn part_paths(read: Read, record: &str) -> Vec<String> {
    strings(&index(read)["parts"][record])
        .iter()
        .map(|p| format!("{DIR}/{p}"))
        .collect()
}

// Every archived plan section of feature directory `d` ([`text`] of the working tree's plan-done.md).
#[must_use]
pub fn plan_done(d: &Path) -> String {
    text(&files(d), PLAN_DONE)
}

// The text of the parts holding `task`'s own headings or block, then the flat file: what a reader of one task opens.
// PROCESS: PLAN_READ_BY_SECTION.part_by_index
#[must_use]
pub fn task_text(read: Read, record: &str, task: &str) -> String {
    joined(read, &strings(&index(read)["tasks"][record][task]), record)
}

// `task`'s plan review entries as one record of the flat file's shape: the parts the index names for it, then the flat (live)
// record, a later text's entry over an earlier's and the rounds in that order. It is for a reader of a closed task's verdict,
// such as that of an archived task with a `Built here:` line, or a late ledger row; the gate and the writers read the flat
// record alone.
// PROCESS: PLAN_READ_BY_SECTION.part_by_index
#[must_use]
pub fn review(read: Read, task: &str) -> Value {
    let mut out = json!({"blocks": {}, "tasks": {}, "block_reviews": []});
    let parts = strings(&index(read)["tasks"][REVIEW][task]);
    for text in parts
        .iter()
        .filter_map(|p| read(&format!("{DIR}/{p}")))
        .chain(read(REVIEW))
    {
        let Ok(Value::Object(v)) = serde_json::from_str::<Value>(&text) else {
            continue;
        };
        for (key, value) in v {
            match (key.as_str(), value) {
                ("blocks" | "tasks", Value::Object(m)) => {
                    if let Some(o) = out[key.as_str()].as_object_mut() {
                        o.extend(m);
                    }
                }
                ("block_reviews", Value::Array(rows)) => {
                    if let Some(a) = out["block_reviews"].as_array_mut() {
                        a.extend(rows);
                    }
                }
                ("part", _) => {}
                (_, value) => out[key.as_str()] = value,
            }
        }
    }
    out
}

// The task ids the parts of `record` hold, per the index (the flat file's are the caller's to read).
#[must_use]
pub fn ids(read: Read, record: &str) -> Vec<String> {
    index(read)["tasks"][record]
        .as_object()
        .map(|m| m.keys().cloned().collect())
        .unwrap_or_default()
}

// Every file of the archive, feature-relative: the index, the note and each part (for a step that cleans or names them); none where
// no index stands.
#[must_use]
pub fn paths(read: Read) -> Vec<String> {
    let index = index(read);
    if index.as_object().is_none_or(serde_json::Map::is_empty) {
        return Vec::new();
    }
    let mut out = vec![INDEX.to_owned(), NOTE.to_owned()];
    for record in RECORDS.into_iter().chain([REVIEW]) {
        out.extend(
            strings(&index["parts"][record])
                .into_iter()
                .map(|p| format!("{DIR}/{p}")),
        );
    }
    out
}

// A task's sort key: its number, then its letter.
fn order(id: &str) -> (u128, String) {
    let digits: String = id
        .chars()
        .skip(1)
        .take_while(char::is_ascii_digit)
        .collect();
    (
        digits.parse().unwrap_or(u128::MAX),
        id[1 + digits.len()..].to_owned(),
    )
}

// The ids a line opens a piece for: a plan heading's own tasks, a box's task; None for any other line (and for a heading or box that
// owns none, which stays inside the piece before it).
fn owned(record: &str, line: &str) -> Option<Vec<String>> {
    let re = if record == PLAN_DONE { &CUT } else { &BOX };
    let c = re.captures(line).ok().flatten()?;
    let words = c.get(1).map_or("", |m| m.as_str().trim_end());
    let ids: Vec<String> = if record == PLAN_DONE {
        leading_tasks(words)
            .into_iter()
            .map(str::to_owned)
            .collect()
    } else {
        vec![words.to_owned()]
    };
    (!ids.is_empty() && !ids[0].is_empty()).then_some(ids)
}

// What stands before the first piece (the header's title and blank lines dropped: an archive marker, say), and (the leading task,
// the ids the piece owns, its text) for each piece of a flat record, in the file's order.
pub(super) fn pieces(record: &str, text: &str) -> (String, Vec<(String, Vec<String>, String)>) {
    let mut out: Vec<(String, Vec<String>, String)> = Vec::new();
    let mut head = String::new();
    for line in text.split_inclusive('\n') {
        match (owned(record, line), out.last_mut()) {
            (Some(ids), _) => out.push((ids[0].clone(), ids, line.to_owned())),
            (None, Some(last)) => last.2.push_str(line),
            (None, None) if !(line.starts_with("# ") || line.trim().is_empty()) => {
                head.push_str(line);
            }
            (None, None) => {}
        }
    }
    (head, out)
}

// A part: its lowest id, its highest, the ids its pieces own, its text.
pub type Part = (String, String, Vec<String>, String);

// The parts `record`'s flat `text` is cut into, in the record's own order: its pieces taken in RUNS - a piece whose task the
// run before it owns (a bundle's member's part B after the bundle, a task's Approach after its section) joins that run - and
// whole runs packed under [`MD_BOUND`] (less [`HEAD_ROOM`]), a run larger than it cut at line breaks into parts of its own
// ([`lines_within`]), each named for every task of the run. What stood before the first piece opens the first part, before any
// heading, so it joins no task's section. Each part is named for the lowest and the highest id it holds.
//
// The order is the record's and not the ids' because a task's section is its headings joined in the order they stand
// (`plan_text::task_sections`), and a bundle's member has headings in its bundle's run and in a run of its own: sorted by id,
// they would be read back in another order.
// PROCESS: PLAN_READ_BY_SECTION.records_cut
fn cut(record: &str, text: &str) -> Vec<Part> {
    let (head, pieces) = pieces(record, text);
    let mut runs: Vec<(Vec<String>, String)> = Vec::new();
    for (lead, ids, body) in pieces {
        match runs.last_mut() {
            Some(run) if run.0.contains(&lead) => {
                run.0.extend(ids);
                run.1 += &body;
            }
            _ => runs.push((ids, body)),
        }
    }
    // what stood before the first piece opens the first run, so it counts against the first part's bound
    if let Some(first) = runs.first_mut() {
        first.1.insert_str(0, &head);
    }
    let budget = MD_BOUND - HEAD_ROOM;
    let mut parts: Vec<Part> = Vec::new();
    // whether the last part takes another run: not one holding a run cut at line breaks, so that a part of a task larger
    // than the bound holds that task's text alone. Otherwise the merge driver, cutting out the pieces of a task ticked
    // twice, could meet a continuation with no heading beside another task's text
    let mut open = false;
    for (ids, body) in runs {
        if body.len() > budget {
            for chunk in lines_within(&body, budget) {
                parts.push((String::new(), String::new(), ids.clone(), chunk));
            }
            open = false;
            continue;
        }
        match parts.last_mut() {
            Some(p) if open && p.3.len() + body.len() <= budget => {
                p.2.extend(ids);
                p.3 += &body;
            }
            _ => parts.push((String::new(), String::new(), ids, body)),
        }
        open = true;
    }
    for p in &mut parts {
        let mut sorted: Vec<&String> = p.2.iter().collect();
        sorted.sort_by_key(|id| order(id));
        p.0.clone_from(sorted[0]);
        p.1.clone_from(sorted[sorted.len() - 1]);
    }
    parts
}

// `body` cut at line breaks into pieces of at most `budget` bytes, in order; a single line longer than that stands alone,
// though the longest seen in a record was about half the bound. Each piece ends at a line break where `body` does, so the
// readers' join reproduces it.
fn lines_within(body: &str, budget: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in body.split_inclusive('\n') {
        match out.last_mut() {
            Some(last) if last.len() + line.len() <= budget => last.push_str(line),
            _ => out.push(line.to_owned()),
        }
    }
    out
}

// Fold feature directory `d`'s flat records into new parts where `force`, where `archive/` stands or where one is past
// [`TRIGGER`]; the parts written, feature-relative. The parts, the index and the note are written before the flat file is
// removed: a failure between leaves a task in both places, which a reader of the whole sees twice, never in neither.
//
// # Errors
// A file that cannot be written or removed.
// PROCESS: PLAN_READ_BY_SECTION.cut_when
pub fn fold(d: &Path, force: bool) -> Result<Vec<String>, String> {
    // the standalone tasks' home keeps no flat record: a finished task is its own file
    if super::lookup::is_home_dir(d) {
        return Ok(Vec::new());
    }
    if !(force || d.join(DIR).is_dir() || over(d)) {
        return Ok(Vec::new());
    }
    let mut index = index(&files(d));
    let feature = d
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let mut written = Vec::new();
    for record in RECORDS {
        let flat = d.join(record);
        let Ok(text) = std::fs::read_to_string(&flat) else {
            continue;
        };
        written.extend(place(d, &mut index, &feature, record, cut(record, &text))?);
        size_row::remove(&flat)?;
    }
    Ok(written)
}

// Whether a flat record of feature directory `d` stands past [`TRIGGER`] bytes: a first split started by size.
fn over(d: &Path) -> bool {
    RECORDS
        .into_iter()
        .any(|r| std::fs::metadata(d.join(r)).is_ok_and(|m| m.len() > TRIGGER as u64))
}

// Write `cut`'s parts of `record` after its existing ones, each named `<stem>/NNN-<lowest>-<highest>.<ext>`, then the index and the
// note: the parts written, feature-relative. A Markdown part opens with one header line; a JSON part carries its own (`part`).
// PROCESS: PLAN_READ_BY_SECTION.part_numbers
fn place(
    d: &Path,
    index: &mut Value,
    feature: &str,
    record: &str,
    cut: Vec<Part>,
) -> Result<Vec<String>, String> {
    let (stem, ext) = record.rsplit_once('.').unwrap_or((record, "md"));
    let dir = d.join(DIR).join(stem);
    io(&dir, std::fs::create_dir_all(&dir))?;
    let mut parts = strings(&index["parts"][record]);
    // numbered after the highest number the index or the disk holds, not after the count of parts: a merge's renumbering
    // and an eject's take-out leave gaps, so a count could give a number that is taken
    let on_disk: Vec<String> = std::fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    let mut n = parts
        .iter()
        .chain(&on_disk)
        .map(|p| merge::seq(p))
        .max()
        .unwrap_or(0);
    let mut written = Vec::new();
    for (first, last, ids, body) in cut {
        n += 1;
        let name = format!("{stem}/{n:03}-{first}-{last}.{ext}");
        let path = d.join(DIR).join(&name);
        let header = if ext == "md" {
            format!("# {feature} - {record}, part {n} ({first} to {last}), cut by `make archive-split` (451 T537); what is where: {NOTE}\n\n")
        } else {
            String::new()
        };
        io(&path, std::fs::write(&path, header + &body))?;
        for id in ids {
            let slot = &mut index["tasks"][record][&id];
            if !strings(slot).contains(&name) {
                let mut named = strings(slot);
                named.push(name.clone());
                *slot = json!(named);
            }
        }
        parts.push(name.clone());
        written.push(format!("{DIR}/{name}"));
    }
    index["parts"][record] = json!(parts);
    index["bound"] = json!(MD_BOUND);
    write_index(d, feature, index)?;
    Ok(written)
}

// The index and the note of feature directory `d` written from `index`.
fn write_index(d: &Path, feature: &str, index: &Value) -> Result<(), String> {
    let at = d.join(INDEX);
    let pretty = serde_json::to_string_pretty(index).unwrap_or_default() + "\n";
    io(&at, std::fs::write(&at, pretty))?;
    let note = d.join(NOTE);
    io(&note, std::fs::write(&note, note_text(d, feature, index)))
}

// Task `id` taken out of part `name` of `record` (as the index names it, `tasks-done/001-T2-T2.md`) of feature directory `d`,
// its text already gone from the part's file, as an eject does when it unticks a task its tick archived. The part is dropped
// from `id`'s list in the index, and a part left holding no task's piece is removed: its file, its place in the parts and in
// every task's list (a task left with none dropped too). The index and the note are written again. Gives whether the part was
// removed.
//
// # Errors
// A file that cannot be removed or written.
pub fn take_out(d: &Path, record: &str, name: &str, id: &str) -> Result<bool, String> {
    let mut index = index(&files(d));
    let path = d.join(DIR).join(name);
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let gone = !text.lines().any(|l| owned(record, l).is_some());
    let left =
        |v: &Value| -> Vec<String> { strings(v).into_iter().filter(|p| p != name).collect() };
    if gone {
        size_row::remove(&path)?;
        index["parts"][record] = json!(left(&index["parts"][record]));
    }
    if let Some(tasks) = index["tasks"][record].as_object_mut() {
        for (task, list) in tasks.iter_mut() {
            if gone || task == id {
                *list = json!(left(list));
            }
        }
        tasks.retain(|_, list| !strings(list).is_empty());
    }
    let feature = d
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    write_index(d, &feature, &index)?;
    Ok(gone)
}

// Add the plan review's closed entries as parts of [`REVIEW`]: each part (its lowest id, its highest, the ids it holds, its
// JSON text) written after any existing ones, with the index and the note. The caller rewrites the flat record after them, so a
// failure between leaves an entry in both places, never in neither. The parts written, feature-relative.
//
// # Errors
// A file that cannot be written.
pub fn add_review(d: &Path, cut: Vec<Part>) -> Result<Vec<String>, String> {
    let mut index = index(&files(d));
    let feature = d
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    place(d, &mut index, &feature, REVIEW, cut)
}

// An I/O result with its path named in the error.
pub(super) fn io<T>(p: &Path, r: std::io::Result<T>) -> Result<T, String> {
    r.map_err(|e| format!("{}: {e}", p.display()))
}

// The records the archive steps write in a feature directory, feature-relative: the flat tails and the parts' directory.
pub const WRITTEN: [&str; 3] = [PLAN_DONE, TASKS_DONE, DIR];

// Stage in git what the archive steps wrote in feature directory `d`: each of [`WRITTEN`] that stands or is tracked, so new
// parts, a new index and a first flat tail are added and a folded-away tail's removal is staged. Nothing where `d` is in no
// repository (git cannot list it).
//
// It is done here, by the writer, because a filing of tracked changes does not take a new part. Staging at the writer covers
// every caller (the tick, `make plan-archive`, `make archive-split`) and every filing route; teaching one filer the archive's
// paths would cover that filer alone.
//
// # Errors
// A `git add` that fails (a held index lock).
pub fn stage(d: &Path) -> Result<(), String> {
    stage_paths(d, &WRITTEN)
}

// [`stage`] of the feature-relative `paths` alone: the files a tick moved, which no filing of tracked changes would take whole.
//
// # Errors
// As [`stage`].
pub fn stage_paths(d: &Path, paths: &[&str]) -> Result<(), String> {
    let mut list = vec!["ls-files", "--"];
    list.extend(paths);
    let Some(tracked) = git(d, &list).ok().filter(|o| o.status.success()) else {
        return Ok(());
    };
    let tracked = String::from_utf8_lossy(&tracked.stdout).into_owned();
    let mut add = vec!["add", "-A", "--"];
    add.extend(paths.iter().copied().filter(|w| {
        d.join(w).exists()
            || tracked
                .lines()
                .any(|l| l == *w || l.starts_with(&format!("{w}/")))
    }));
    if add.len() == 3 {
        return Ok(());
    }
    let done = io(d, git(d, &add))?;
    if done.status.success() {
        return Ok(());
    }
    Err(format!(
        "git add in {}: {}",
        d.display(),
        String::from_utf8_lossy(&done.stderr).trim()
    ))
}

pub(super) fn git(d: &Path, args: &[&str]) -> std::io::Result<std::process::Output> {
    // `spawn::output` tries again a git that fails to start, as one may on a loaded machine
    l7r_base::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(d)
            .args(args),
    )
}

// The reader's note of feature directory `d` ([`note_with`]), its parts' sizes read from the working tree.
fn note_text(d: &Path, feature: &str, index: &Value) -> String {
    note_with(
        &|p| std::fs::metadata(d.join(DIR).join(p)).map_or(0, |m| m.len()),
        feature,
        index,
    )
}

// The reader's note: what is where, how to find one task, and what not to do. Each part's bytes are given by `size` (from its
// name in the index, `tasks-done/001-T2-T2.md`), so that a merge with no working tree (`land`'s fast track) can write the note
// from a tree's blobs.
// PROCESS: PLAN_READ_BY_SECTION.note_for_reader
#[must_use]
pub fn note_with(size: &dyn Fn(&str) -> u64, feature: &str, index: &Value) -> String {
    let number = feature.split('-').next().unwrap_or(feature);
    let mut out = format!(
        "# {feature} - its finished records, in parts\n\n\
Load this file when: you need a finished (ticked) task of feature {number} - its archived plan section, or its task line and verify\n\
note - or you are about to open, read or grep this feature's plan-done.md or tasks-done.md, which stand here in parts.\n\n\
WHY: these records grew to megabytes (451's plan-done.md 3.6 MB, its tasks-done.md 0.6 MB); a session that read or grepped one whole\n\
spent its context on it (the GM 2026-11-27; 451 T536, T537). `make archive-split` cut them, in their own order, into parts of about\n\
{MD_BOUND} bytes at most (a task larger than that cut into parts of its own, each named for it); a part's name is its sequence and its lowest and highest id, and the ranges overlap, so find a task by index.json.\n\n\
## How to find one task\n\n\
- Its plan section: `make plan-section F={number} T=T<n>` - it opens only the part that holds the task.\n\
- Its part by hand: `index.json` here maps each task to its part(s) (`tasks` -> the record -> `T<n>`); read that part alone.\n\
- A task archived since the last fold is in the flat plan-done.md or tasks-done.md beside this directory (the tail; a tick folds it\n  in).\n\n\
## Do not\n\n\
- Read every part, `cat archive/*`, or Read a part when one task's section is all you need (`make plan-section`).\n\
- Grep this directory or the feature directory broadly: a common word matches thousands of lines. Grep with `-l` or `-c` first,\n  then read the one part it names.\n\
- Read the feature's plan-review.json whole, or its parts here: `make archive-split` keeps its live entries flat (451's stood at\n  5.0 MB) and moves a closed task's verdicts and rounds to `plan-review/` parts, `index.json` naming each task's (462 T545).\n  `make plan-section` and `make plan-delta` read it for you.\n\n\
## The parts\n\n\
One row a record, not a part: `index.json` lists every part (477 T214).\n\n\
| record | parts | bytes | first | last |\n|---|---|---|---|---|\n"
    );
    // one row a record, not one a part: a feature may have thousands of parts, and a row for each would carry the note past
    // the md-size bar
    for record in RECORDS.into_iter().chain([REVIEW]) {
        let parts = strings(&index["parts"][record]);
        let (Some(first), Some(last)) = (parts.first(), parts.last()) else {
            continue;
        };
        let bytes: u64 = parts.iter().map(|p| size(p)).sum();
        _ = writeln!(
            out,
            "| {record} | {} | {bytes} | `{first}` | `{last}` |",
            parts.len()
        );
    }
    out
}

pub mod backfill_parts;
pub mod less;
pub mod merge;
pub mod plan_parts;
pub mod report;
pub mod request;
pub mod series;
pub mod size_row;
pub mod tasks_parts;

#[cfg(test)]
mod tests;
