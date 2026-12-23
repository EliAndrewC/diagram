// A feature's finished records cut into parts (451 T537): `plan-done.md` and `tasks-done.md` moved, whole task by whole task, into
// parts of at most [`MD_BOUND`] bytes under `archive/`, with a machine index (`archive/index.json`: each part, and each task's parts) and a
// note for a reader (`archive/INDEX.md`, "Load this file when:").
//
// WHY (the GM 2026-11-27, 462's request.md: future sessions "naively just opening these very large files and then blowing through
// their own context windows"): 451's plan-done.md stood at 3.6 MB and tasks-done.md at 0.6 MB; a Read, a grep or a tool reading one
// task's section read the whole file (`make plan-delta` plan-done.md eleven times a call, `make decide` and `make task-add`
// tasks-done.md five times; T536's record, `docs/records/measurements/2026-11-27/t536-record-readers/results.md`).
//
// THE CUT (decided here, 451 T537): runs of whole tasks in the record's own order ([`cut`] says why not the ids'), packed under a
// byte bound. A byte bound,
// not a fixed id range: ten-id ranges of 451's plan-done.md ran 152 KB at the largest against a 60 KB median, so a range part could
// still overrun a reader; the largest single task is 33 KB, so every task fits a part. Each part is named for its sequence and its
// lowest and highest id for a reader's eye; a tool finds a task's parts by the index alone, never by the name (the ranges overlap).
//
// THE LAYOUT IS EITHER: a feature with no `archive/` reads its flat files as before; one with it reads every part in order and then the
// flat file, which is the tail a tick wrote since the last fold. [`fold`] moves a flat file into new parts: where `archive/` stands (the
// tick runs it after its archive step), where a flat record stands past [`TRIGGER`] bytes (473 T01, 462 T546: 449's plan-done.md
// waited at 1.9 MB for a `make archive-split` nobody ran), or forced by `make archive-split`. The trigger landed a push after these
// readers, not with them, so no split by size meets a mirror's older guard binary that reads the flat files alone (the advisor's
// ruling on the build half, 2026-11-27). A size-started fold cuts the two records only; the plan review's and the report's cuts stay
// `make archive-split`'s.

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
// The plan review record: its closed tasks' entries cut into JSON parts under `archive/plan-review/` by the plan crate's split (462
// T545), its live entries left flat in the file's own format, so its writers, its merge driver and the gate read it as before.
pub const REVIEW: &str = "plan-review.json";
// A plan review JSON part's most bytes ([`REVIEW`], the plan crate's split), but a single group larger than it, which stands in a
// part alone. 64 KiB (a GUESS knob, 451 T537): about 16,000 tokens at 4 bytes a token, under the Read tool's cap for one call. The
// Markdown parts were cut to it too until 477 T201 held them to [`MD_BOUND`].
// PROCESS: `PLAN_READ_BY_SECTION`
pub const BOUND: usize = 65_536;

// A Markdown part's most bytes, its header line counted (477 T201; 484 spec US4 scenario 3): the md-size bar (`l7r-gate check
// md-size`'s `CAP`, the GM's "Something like 20 KB?" read as 20,000 bytes), which `docs/settings/md-rolling.jsonl` holds every
// part and flat record to (`rolls` true). WHY: at 64 KiB a part, and 1 MiB a flat record before [`TRIGGER`] folded it, a record
// stood far past the bar (468's tasks-done.md 606,422 bytes, its plan-done.md 668,458, 2026-12-08).
// PROCESS: GUESS
pub const MD_BOUND: usize = 20_000;

// The bytes a Markdown part keeps for its header line (a GUESS knob, 477 T201): the line is about 120 bytes and the feature's
// name, so its body is packed under [`MD_BOUND`] less this.
// PROCESS: GUESS
const HEAD_ROOM: usize = 512;

// A flat record's most bytes before a tick folds it unasked (473 T01, 462 T546): the md-size bar, [`MD_BOUND`] (477 T201; 1 MiB
// before it, which left 36 flat records past the bar on 2026-12-08, 468's tasks-done.md at 606,422 bytes). A tick appends, then
// folds, so a flat record stands within the bar after every tick.
pub const TRIGGER: usize = MD_BOUND;

// A heading a plan part may be cut at: a task's section opens at a level-2 or level-3 heading.
static CUT: LazyLock<Regex> = LazyLock::new(|| build(r"^#{2,3} (.*)"));
// A task's block in tasks-done.md opens at a column-0 box.
static BOX: LazyLock<Regex> = LazyLock::new(|| build(r"^- \[[ xX]\] (T\d+[a-z]?)?"));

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

// The feature-relative paths of `record`'s parts, in order, as the index names them: what [`text`] reads before the flat file, so a
// reader of a revision can fetch them in one git call (472 T08).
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
#[must_use]
pub fn task_text(read: Read, record: &str, task: &str) -> String {
    joined(read, &strings(&index(read)["tasks"][record][task]), record)
}

// `task`'s plan review entries as one record of the flat file's shape: the parts the index names for it, then the flat (live) record,
// a later text's entry over an earlier's and the rounds in that order (462 T545). For a reader of a closed task's verdict - a host
// archived with its `Built here:` line, a late ledger row; the gate and the writers read the flat record alone.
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
fn pieces(record: &str, text: &str) -> (String, Vec<(String, Vec<String>, String)>) {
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

// The parts `record`'s flat `text` is cut into, in the record's own order: its pieces taken in RUNS - a piece whose task the run
// before it owns (a bundle's member's part B after the bundle, a task's Approach after its section) joins that run - and whole runs
// packed under [`MD_BOUND`] (less [`HEAD_ROOM`]), a run larger than it cut at line breaks into parts of its own ([`lines_within`]),
// each named for every task of the run. What stood before the first piece opens the first part, before any heading, so it joins no task's section. WHY the record's order and not the ids': a task's section is its headings joined in the
// order they stand (`plan_text::task_sections`), and a bundle's member's headings stand in its bundle's run and in its own, so a
// sort by id moved 451 T352's bundle heading after its part B headings and `make plan-section T=T352` printed them in another order
// (measured on a copy of 451's records, 2026-11-27). Each part is named for the lowest and the highest id it holds.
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
    // whether the last part takes another run: not one holding a run cut at line breaks (477 T201), so a part of a task larger than
    // the bound holds that task's text alone, and the merge driver's cut of a twice-ticked task's pieces (465 T05) never meets a
    // continuation with no heading beside another task's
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

// `body` cut at line breaks into pieces of at most `budget` bytes, in order; a single line longer than it stands alone (the record's
// longest line, 11,222 bytes on 2026-12-08, is within [`MD_BOUND`]). Each piece ends at a line break where `body` does, so the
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

// Fold feature directory `d`'s flat records into new parts where `force` or where `archive/` stands; the parts written, feature-relative. The parts, the index and the note are written before the flat file is removed:
// a failure between leaves a task in both places, which a reader of the whole sees twice, never in neither.
//
// # Errors
// A file that cannot be written or removed.
pub fn fold(d: &Path, force: bool) -> Result<Vec<String>, String> {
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

// Whether a flat record of feature directory `d` stands past [`TRIGGER`] bytes: a first split started by size (473 T01).
fn over(d: &Path) -> bool {
    RECORDS
        .into_iter()
        .any(|r| std::fs::metadata(d.join(r)).is_ok_and(|m| m.len() > TRIGGER as u64))
}

// Write `cut`'s parts of `record` after its existing ones, each named `<stem>/NNN-<lowest>-<highest>.<ext>`, then the index and the
// note: the parts written, feature-relative. A Markdown part opens with one header line; a JSON part carries its own (`part`).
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
    // GUARD_EDIT_OK: 477 T383 fixing the tick's numbering, which reused a taken part number; no guard weakened
    // numbered after the highest number the index or the disk holds (477 T383): a merge's renumbering and an eject's take-out leave
    // gaps, so the count of parts fell below it and ten of 477's plan-done numbers stood twice by 2026-12-12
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

// GUARD_EDIT_OK: 477 T354 - adding an operation, an eject's untick takes back the part a tick wrote; no guard weakened
// Task `id` taken out of part `name` of `record` (as the index names it, `tasks-done/001-T2-T2.md`) of feature directory `d`, its
// text already gone from the part's file: the part dropped from `id`'s list in the index, and a part left holding no task's piece
// removed - its file, its place in the parts and in every task's list (a task left with none dropped too) - the index and the note
// written again (477 T354: an eject unticks a task its tick archived). Whether the part was removed.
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

// Add the plan review's closed entries as parts of [`REVIEW`] (462 T545): each part (its lowest id, its highest, the ids it holds, its
// JSON text) written after any existing ones, with the index and the note; the caller rewrites the flat record after them, so a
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
fn io<T>(p: &Path, r: std::io::Result<T>) -> Result<T, String> {
    r.map_err(|e| format!("{}: {e}", p.display()))
}

// The records the archive steps write in a feature directory, feature-relative: the flat tails and the parts' directory.
pub const WRITTEN: [&str; 3] = [PLAN_DONE, TASKS_DONE, DIR];

// Stage in git what the archive steps wrote in feature directory `d` (464 T81): each of [`WRITTEN`] that stands or is tracked, so
// new parts, a new index and a first flat tail are added and a folded-away tail's removal is staged. Nothing where `d` is in no
// repository (git cannot list it).
//
// WHY HERE, not in `make file-staged`: the tick wrote 34 new parts on 2026-11-29/30 that a filing of tracked changes never took
// until named by hand; staging at the writer covers every caller (the tick, `make plan-archive`, `make archive-split`) and every
// filing route, where teaching one filer the archive's paths covers that filer alone.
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

fn git(d: &Path, args: &[&str]) -> std::io::Result<std::process::Output> {
    // its start retried (462 T647)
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

// The reader's note: what is where, how to find one task, and what not to do - each part's bytes by `size` (its name in the
// index, `tasks-done/001-T2-T2.md`), so a merge with no working tree (`land`'s fast track, 477 T362) writes it from a tree's blobs.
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
    // GUARD_EDIT_OK: 477 T214 a row a record, not a part - a row a part ran the note past the md-size bar as 477 T201's 20,000-byte
    // parts tripled a feature's count (461's note 12,714 bytes on 2026-12-08; 2,000 parts a record 219,451 bytes)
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
pub mod merge;
pub mod plan_parts;
pub mod report;
pub mod request;
pub mod series;
pub mod size_row;
pub mod tasks_parts;

#[cfg(test)]
mod tests;
