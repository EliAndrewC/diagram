// WHERE A RULING STANDS: the round arbiter's rulings and the rows that answer them, an accepted finding and a known drift, each a JSON row in
// the file of what it is about, never in one that a feature's tasks share.
//
// - A row about one task that has a file of its own stands in that file, open or closed, under [`HEADING`] at its end, in a fenced block, one
//   row a line. It is closed and moved with its task. Which task a row is about: [`task_of`]. A row that would take that file past the size
//   bar of a Markdown file ([`MD_BOUND`]) stands in `rulings/<task>.jsonl` instead, as a task may be ruled on dozens of times.
// - Any other stands in `rulings/<subject>.jsonl` ([`FOLDER`]) of the feature's directory, or of the standalone tasks' home. A task that is a
//   line of a shared `tasks.md` has no file of its own, so its rulings are such a file.
//
// THE `arbiter.jsonl` OF BEFORE ([`OLD`]) IS READ AND NEVER WRITTEN: a closed feature's stays. The open
// features' rows were moved to these places on 2026-12-26 (S1535).
//
// A TASK'S TEXT ENDS WHERE ITS RULINGS BEGIN ([`above`]): the plan's readers and a plan review's digest never see one, so a ruling owes no new
// review. TWO TREES THAT CHANGED ONE TASK'S FILE meet in two parts ([`merged`]), since a plan section ends right where the rulings begin.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_beside_its_task

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use l7r_text::py_text::is_feature_task;
use memchr::memmem::Finder;
use serde_json::Value;

use super::archive::MD_BOUND;
use super::lookup::{self, is_standalone, is_task_id, place_of, same_number, At, Feature, Folder};
use super::{py_name, task_view};

pub const HEADING: &str = "## Rulings";
pub const FOLDER: &str = "rulings";
pub const OLD: &str = "arbiter.jsonl";
const OPENING: &str = "```jsonl";
const FENCE: &str = "```";
// The longest name a subject's file takes of it.
// PROCESS: GUESS
const NAMED: usize = 100;
// A writer holds the lock for one read and one write, so a wait this long is a hung holder.
// PROCESS: GUESS
const WAIT: f64 = 30.0;

// [`HEADING`]'s search, made once.
static FIND: LazyLock<Finder<'static>> = LazyLock::new(|| Finder::new(HEADING));

// Where [`HEADING`]'s line opens in `text`, the last where there are several.
fn opens(text: &str) -> Option<usize> {
    let is_line = |at: &usize| {
        let line = text[at + HEADING.len()..].split('\n').next();
        (*at == 0 || text.as_bytes()[at - 1] == b'\n')
            && line.is_some_and(|rest| rest.trim_end().is_empty())
    };
    // forward, as `memmem` searches back a byte at a time; a ranking asks it of some 21,000 texts (S1790)
    let found = FIND.find_iter(text.as_bytes()).filter(is_line);
    found.last()
}

// A task's text without its rulings, nor the blank line above them.
#[must_use]
pub fn above(text: &str) -> &str {
    opens(text).map_or(text, |at| {
        let kept = text[..at].trim_end_matches('\n').len();
        &text[..at.min(kept + usize::from(kept > 0))]
    })
}

// The rows of a task's file, a line each.
fn rows(text: &str) -> Vec<&str> {
    let section = opens(text).map_or("", |at| &text[at..]);
    section.lines().filter(|l| l.starts_with('{')).collect()
}

fn is_task(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or_default();
    name.strip_suffix(".md").is_some_and(is_task_id)
}

// Whether the file at `path`, from the root, is one a ruling may stand in.
#[must_use]
pub fn is_place(path: &str) -> bool {
    let Some(home) = lookup::holder_of(path) else {
        return false;
    };
    let within = path.strip_prefix(&home).and_then(|p| p.strip_prefix('/'));
    let subject = |p: &str| {
        p.strip_prefix(FOLDER)
            .is_some_and(|p| p.starts_with('/') && p.ends_with(".jsonl"))
    };
    is_task(path) || within.is_some_and(|p| p == OLD || subject(p))
}

// Every row of the file at `path`, from the root, whose whole text is `text`; "" where it is no place of a ruling.
#[must_use]
pub fn in_file(path: &str, text: &str) -> String {
    if is_place(path) {
        rows_of(path, text)
    } else {
        String::new()
    }
}

// The rows of the place `path`, whose whole text is `text`.
fn rows_of(path: &str, text: &str) -> String {
    if is_task(path) {
        rows(text).iter().flat_map(|r| [*r, "\n"]).collect()
    } else {
        text.to_owned()
    }
}

// Every file of the feature `home` that holds a ruling as `at` has it, from the root, with its rows: the old file first.
fn held(at: At, home: &Feature) -> Vec<(String, String)> {
    let named = |dir: String, form: &str| {
        let mut names = at.files_of(&dir).unwrap_or_default();
        names.retain(|n| n.ends_with(form));
        (dir, names)
    };
    let mut dirs = vec![
        (home.path.clone(), vec![OLD.to_owned()]),
        named(format!("{}/{FOLDER}", home.path), ".jsonl"),
    ];
    let alone = lookup::is_home(&home.name);
    let tasks = at.task_dirs((!alone).then_some(home));
    dirs.extend(tasks.into_iter().map(|(dir, _)| named(dir, ".md")));
    let mut out = Vec::new();
    for (dir, names) in dirs.iter().filter(|(_, names)| !names.is_empty()) {
        let mut texts = at.texts(dir, names);
        for name in names {
            let text = texts.remove(name).flatten().unwrap_or_default();
            let path = format!("{dir}/{name}");
            let rows = rows_of(&path, &text);
            if !rows.trim().is_empty() {
                out.push((path, rows));
            }
        }
    }
    out
}

fn field(row: &Value, key: &str) -> String {
    let said = row.get(key).and_then(Value::as_str);
    said.unwrap_or_default().to_owned()
}

fn parsed(row: &str) -> Value {
    serde_json::from_str(row).unwrap_or(Value::Null)
}

fn joined(held: Vec<(String, String)>) -> String {
    let (mut old, mut own) = (String::new(), Vec::new());
    for (path, rows) in held {
        if path.ends_with(OLD) {
            old = rows;
        } else {
            let timed = |r: &str| (field(&parsed(r), "utc"), format!("{r}\n"));
            own.extend(rows.lines().map(timed));
        }
    }
    if !old.is_empty() && !old.ends_with('\n') {
        old.push('\n');
    }
    own.sort_by(|a, b| a.0.cmp(&b.0));
    own.into_iter().fold(old, |text, (_, row)| text + &row)
}

fn home_of(d: &Path) -> (PathBuf, Feature) {
    let (root, path) = place_of(d);
    // the folder is read by nothing here: the path says where it stands
    let (name, folder) = (py_name(d), Folder::Open);
    (root, Feature { name, path, folder })
}

// Every directory a ruling, or a task that cites one, may stand in under `root`: the features', in number order, then the standalone
// tasks' home, which no listing of the features holds. The home is last, so that a feature's answer comes before it.
#[must_use]
pub fn homes(root: &Path) -> Vec<PathBuf> {
    let mut out = super::feature_dirs(&root.join(lookup::SPECS));
    out.extend(lookup::dir_named(root, l7r_text::names::STANDALONE).filter(|d| d.is_dir()));
    out
}

// Every row of the feature directory `d`, or of the standalone tasks' home, a line each: the old file's as they stand, then the others by
// their time, so that a reader who takes a trigger's last row takes its newest.
#[must_use]
pub fn text(d: &Path) -> String {
    let (root, home) = home_of(d);
    joined(held(At::Tree(&root), &home))
}

// [`text`] of the feature `name` (a whole name, a number, or the standalone tasks' home's) as revision `rev` of the repository `tree` holds
// it; "" where it holds no one such feature.
#[must_use]
pub fn text_at(tree: &Path, rev: &str, name: &str) -> String {
    let at = At::Rev(tree, rev);
    lookup::feature(at, name).map_or_else(|_| String::new(), |home| joined(held(at, &home)))
}

// The newest row of feature directory `d` whose `trigger` is `trigger`: its file from the root, and the row as it stands there.
fn row_of(d: &Path, trigger: &str) -> Option<(String, String)> {
    let (root, home) = home_of(d);
    held(At::Tree(&root), &home)
        .iter()
        .rev()
        .find_map(|(path, rows)| {
            let mut newest = rows.lines().rev();
            let row = newest.find(|r| field(&parsed(r), "trigger") == trigger)?;
            Some((path.clone(), row.to_owned()))
        })
}

// The file of feature directory `d` that holds the ruling on `trigger`, from the root, and that row's line in it from 1.
#[must_use]
pub fn found(d: &Path, trigger: &str) -> Option<(String, usize)> {
    let (path, row) = row_of(d, trigger)?;
    let whole = std::fs::read_to_string(place_of(d).0.join(&path)).ok()?;
    let line = whole.lines().position(|l| l == row)? + 1;
    Some((path, line))
}

// The one task of feature `key` (its number, or none of the standalone tasks) that `words` name by its id, none where they name several. An
// id after another feature's number (`485 T48`, `F485.T48`) is another task.
fn task_in<'w>(words: &'w str, key: Option<&str>) -> Option<&'w str> {
    let mut before = "";
    let mut ids = BTreeSet::new();
    for word in words.split(|c: char| !c.is_ascii_alphanumeric()) {
        let number = before.strip_prefix('F').unwrap_or(before);
        let numbered = number.len() == 3 && number.bytes().all(|b| b.is_ascii_digit());
        if is_standalone(word) || is_feature_task(word) {
            let own = key.map_or_else(
                || is_standalone(word),
                |k| is_feature_task(word) && (!numbered || same_number(number, k)),
            );
            ids.insert((own, word));
        }
        if !word.is_empty() {
            before = word;
        }
    }
    let mut ids = ids.into_iter();
    ids.next()
        .filter(|(own, _)| *own && ids.next().is_none())
        .map(|(_, id)| id)
}

// A trigger without what tells one asking of it from the next: `round:x@3` is about `round:x`.
fn subject_of(trigger: &str) -> &str {
    let subject = trigger.split_once('@').map_or(trigger, |(s, _)| s);
    subject.strip_prefix("ask:").unwrap_or(subject)
}

// The file of the one task of `d` that `row` is about, none where that is none, several, or one with no file of its own: the task it names
// in `task`, else in its trigger, else in its unit, else in the question it was asked or the finding.
fn task_of(d: &Path, row: &Value) -> Option<PathBuf> {
    let name = py_name(d);
    let key =
        (!lookup::is_home(&name)).then(|| name.split('-').next().unwrap_or_default().to_owned());
    let (said, trigger) = (|k: &str| field(row, k), field(row, "trigger"));
    let asked = [
        said("task"),
        subject_of(&trigger).to_owned(),
        said("unit"),
        said("asked"),
        said("finding"),
    ];
    let task = asked
        .iter()
        .find_map(|words| task_in(words, key.as_deref()))?;
    task_view::file_of(d, task).map(|(path, _)| path)
}

// The name a subject's file has.
fn file_name(subject: &str) -> String {
    let kept = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-');
    let words: Vec<&str> = subject
        .split(|c| !kept(c))
        .filter(|w| !w.is_empty())
        .collect();
    let mut name = words.join("-");
    name.truncate(NAMED);
    let name = name.trim_matches(['.', '-']);
    format!("{}.jsonl", if name.is_empty() { "unnamed" } else { name })
}

// The file of feature directory `d` that `row` is written in. A fix's row (`fix_of`) stands with the ruling it answers, and where that
// one stands in the old file, where it would be written now.
#[must_use]
pub fn place(d: &Path, row: &Value) -> PathBuf {
    let fix_of = field(row, "fix_of");
    if !fix_of.is_empty() {
        return match row_of(d, &fix_of) {
            Some((path, _)) if !path.ends_with(OLD) => place_of(d).0.join(path),
            Some((_, ruling)) => place(d, &parsed(&ruling)),
            None => place(d, &serde_json::json!({ "trigger": fix_of })),
        };
    }
    task_of(d, row).unwrap_or_else(|| {
        let named = ["trigger", "task", "finding"].map(|k| field(row, k));
        let subject = named.iter().find(|s| !s.is_empty()).cloned();
        d.join(FOLDER)
            .join(file_name(subject_of(&subject.unwrap_or_default())))
    })
}

// Writes `row`, whose one line is `line`, in its [`place`], or in its task's file of [`FOLDER`] where that one has no room, and gives the file.
//
// # Errors
// The lock not got, or the file not read or not written; the file is then as it was.
pub fn append(d: &Path, row: &Value, line: &str) -> Result<PathBuf, String> {
    let to = place(d, row);
    let said = |why: String| format!("{}: {why}", to.display());
    let io = |e: std::io::Error| said(e.to_string());
    let lock = match l7r_text::layout::common_dir(d) {
        Some(common) => l7r_os::tool::flock_within(&common.join("l7r-rulings.lock"), WAIT)
            .map_err(io)?
            .map(Some)
            .ok_or_else(|| said(format!("the rulings' lock was held for {WAIT} s")))?,
        None => None,
    };
    let done = written(d, &to, line).map_err(io);
    if let Some(lock) = &lock {
        l7r_os::tool::flock_released(lock);
    }
    done
}

// `line` put in the file `to` of feature directory `d`, under [`append`]'s lock, and the file it went in.
fn written(d: &Path, to: &Path, line: &str) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(to.parent().unwrap_or(to))?;
    let was = match std::fs::read_to_string(to) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        read => read?,
    };
    let now = if is_task(&to.to_string_lossy()) {
        with_row(&was, line)
    } else {
        format!("{was}{line}\n")
    };
    if is_task(&to.to_string_lossy()) && now.len() > MD_BOUND {
        let task = to.file_stem().unwrap_or_default().to_string_lossy();
        return written(d, &d.join(FOLDER).join(file_name(&task)), line);
    }
    std::fs::write(to, now)?;
    Ok(to.to_path_buf())
}

fn section(rows: &[&str]) -> String {
    let rows: String = rows.iter().flat_map(|r| [*r, "\n"]).collect();
    format!("{HEADING}\n\n{OPENING}\n{rows}{FENCE}\n")
}

// The task's file `text` with `row` the last of its rulings.
fn with_row(text: &str, row: &str) -> String {
    let Some(at) = opens(text) else {
        return format!("{}\n\n{}", text.trim_end_matches('\n'), section(&[row]));
    };
    match text[at..].rfind(&format!("\n{FENCE}\n")) {
        Some(end) => {
            let end = at + end + 1;
            format!("{}{row}\n{}", &text[..end], &text[end..])
        }
        // rows with no block around them, as a hand may leave them
        None => format!("{}\n{row}\n", text.trim_end_matches('\n')),
    }
}

// The task's file `text` with the rulings of `from`, another text of the same file, in place of its own; `text` where `from` has none.
#[must_use]
pub fn carried(text: &str, from: &str) -> String {
    let rows = rows(from);
    if rows.is_empty() {
        return text.to_owned();
    }
    let top = above(text).trim_end_matches('\n');
    format!("{top}\n\n{}", section(&rows))
}

// The file at `path`, whose text is `text`, without the rows that `gone` names; a task's section left with none goes with them.
#[must_use]
pub fn without(path: &str, text: &str, gone: &dyn Fn(&str) -> bool) -> String {
    let from = if is_task(path) { opens(text) } else { Some(0) };
    let Some(from) = from else {
        return text.to_owned();
    };
    let lines = text[from..].split_inclusive('\n');
    let kept: String = lines.filter(|l| !gone(l.trim_end_matches('\n'))).collect();
    if is_task(path) && rows(&kept).is_empty() {
        return above(text).to_owned();
    }
    format!("{}{kept}", &text[..from])
}

// Whether a task's rulings section holds words beside its rows, which no merge by row keeps.
fn worded(text: &str) -> bool {
    let section = opens(text).map_or("", |at| &text[at..]);
    let ours = ["", HEADING, OPENING, FENCE];
    let mut lines = section.lines().map(str::trim_end);
    lines.any(|l| !ours.contains(&l) && !l.starts_with('{'))
}

// The task's file at `path` merged from its `[base, ours, theirs]` texts: what stands above the rulings by `text`, the rulings by row, a row
// one side added kept and one it took out gone. None where `path` is no task's or no side has a ruling: its own rule then merges it. An
// error is why `text` stops, or a section that holds more than rows.
#[must_use]
pub fn merged(
    path: &str,
    sides: [&str; 3],
    text: &dyn Fn([&str; 3]) -> Result<String, String>,
) -> Option<Result<String, String>> {
    if !is_place(path) || !is_task(path) || sides.iter().all(|s| opens(s).is_none()) {
        return None;
    }
    if sides.iter().any(|s| worded(s)) {
        return Some(Err(format!("its `{HEADING}` holds words beside the rows")));
    }
    let tops = sides.map(above);
    let bare = tops.map(|t| t.trim_end_matches('\n'));
    let top = if bare[1] == bare[2] || bare[2] == bare[0] {
        Ok(tops[1].to_owned())
    } else if bare[1] == bare[0] {
        Ok(tops[2].to_owned())
    } else {
        text(tops)
    };
    let [was, o, t] = sides.map(rows);
    let mut all: Vec<&str> = Vec::new();
    for row in o.iter().chain(&t) {
        let taken = was.contains(row) && !(o.contains(row) && t.contains(row));
        if !taken && !all.contains(row) {
            all.push(row);
        }
    }
    Some(top.map(|top| {
        let top = top.trim_end_matches('\n');
        if all.is_empty() {
            format!("{top}\n")
        } else {
            format!("{top}\n\n{}", section(&all))
        }
    }))
}

#[cfg(test)]
mod tests;
