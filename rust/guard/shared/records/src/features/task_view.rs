// A FEATURE'S TASK FILES AS LISTS WOULD HOLD THEM: each `tasks/F498.T06.md` as a box line, and its text as the section of a `plan.md`. The readers of a feature's whole tasks (`tasks::open_text`, `done_text`, `TextsAt`) and of its whole plan
// (`plan_parts::full`) add these after the lists' own: an open task's line in a `tasks.md` is
// read by nothing (`tasks::listed_in`), nor is its section in a `plan.md` ([`apart`]).
//
// FOR READING ALONE: nothing here writes a line or a section back. A writer changes the file itself ([`Listed::path`]), as [`close`] does,
// or makes a new one ([`open_new`]).
//
// A MALFORMED FILE IS A LINE TOO, tagged `[malformed]` with what is wrong, so no list drops it.
// PROCESS: TASK_IS_ITS_OWN_FILE.line_not_read
// PROCESS: TASK_IS_ITS_OWN_FILE.malformed_reported

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use karo_os::plan_text::leading_tasks;

use super::archive::plan_parts::PLAN;
use super::lookup::{self, is_home_dir, place_of, task_file, At, Feature, Folder};
use super::py_name;
use super::spec_dir::places;
use super::task_file::{listed, listed_at, split, with_field, written, Listed, TaskFile, TYPE};
use super::tasks::{id_key, joined, listed_in, OPEN};
use super::work_type;

// The tag of a line whose file cannot be read as a task.
pub const MALFORMED: &str = "[malformed]";
// How the tag opens that says what a task's file touches. Every line of a well-formed file has it, `none` where the file names
// nothing, so the overlap rule reads it in place of the prose.
pub const TOUCHES: &str = "[touches: ";
// What a file that names no path touches, as its line's tag says it.
pub const NOTHING: &str = "none";
// How the tag opens that says what the task waits on outside its own feature.
pub const WAITS_ON: &str = "[waits-on: ";

// The fields a line has as a line of their own under its box.
const UNDER: [&str; 2] = ["research", VERIFY];
// The field a tick writes: what was verified.
pub const VERIFY: &str = "verify";
// The field a tick writes of a task built inside another's section: that task's id.
pub const BUILT_INSIDE: &str = "built-inside";
// The field a withdrawal writes: its day and why.
pub const WITHDRAWN: &str = "withdrawn";
// The field `make task-move` writes: the task's id before it, `F498.T06`. Its line has it as a tag.
pub const MOVED_FROM: &str = "moved-from";
// What opens a folded finding's line under a box: `make task-add FOLD_INTO=` (the plan crate's `folded`). A task's file has these lines
// at the opening of its text ([`notes_of`]).
pub const FOLDED: &str = "      folded in: ";

// The task files of the feature directory `d`, or every standalone task's where `d` is their home; none where it has no `tasks/`, or it
// cannot be listed.
#[must_use]
pub fn of_dir(d: &Path) -> Vec<Listed> {
    once_of(d).as_ref().clone()
}

// [`of_dir`], listed and parsed once in a call that holds its reads (`karo_os::held`): a standalone task's home is over a thousand
// files, and a tick asks for them from a dozen places.
#[must_use]
pub fn once_of(d: &Path) -> Rc<Vec<Listed>> {
    karo_os::held::made("task files", d, || read_dir(d))
}

// For a call that holds its reads and asks of the standalone tasks `ids` alone, `d` their home: [`once_of`] gives it those, each task
// whose id their texts hold, and each that those texts' hold in turn, and no other is read. A reader that counts or lists every task
// is not for such a call.
pub fn hold_named(d: &Path, ids: &[&str]) {
    let _ = karo_os::held::made("task files", d, || {
        named_from(&place_of(d).0, ids, FOLLOWED)
    });
}

// For a call that holds its reads and wants the texts of the standalone tasks `ids` and of no other, `d` their home: [`once_of`] gives it
// those alone. Where one of `ids` has no file nothing is held, and [`once_of`] reads every file as before.
pub fn hold_own(d: &Path, ids: &[&str]) {
    if is_home_dir(d) {
        let own = named_from(&place_of(d).0, ids, 1);
        if ids.iter().all(|id| holding(&own, id).is_some()) {
            let _ = karo_os::held::made("task files", d, || own);
        }
    }
}

// How far [`hold_named`] follows the ids: those asked, those they name, and those these name (GUESS).
// PROCESS: NONE - a reader's bound, no process decision lies behind it.
const FOLLOWED: usize = 3;

// The files of the tasks `ids` of the tree at `root`, and of those their texts name, `rounds` readings in all.
fn named_from(root: &Path, ids: &[&str], rounds: usize) -> Vec<Listed> {
    let mut asked: BTreeSet<String> = ids.iter().map(|id| (*id).to_owned()).collect();
    let mut found: BTreeMap<String, Listed> = BTreeMap::new();
    for _ in 0..rounds {
        let mut named = BTreeSet::new();
        for id in asked {
            for folder in [Folder::Open, Folder::Closed] {
                let path = format!(
                    "{}/{}/standalone-tasks/{id}.md",
                    lookup::SPECS,
                    folder.name()
                );
                let Ok(text) = std::fs::read_to_string(root.join(&path)) else {
                    continue;
                };
                named.extend(standalone_ids(&text).map(str::to_owned));
                let task = super::task_file::read(&format!("{id}.md"), &text);
                let open = folder == Folder::Open;
                found.insert(id.clone(), Listed { path, open, task });
            }
        }
        named.retain(|id| !found.contains_key(id));
        asked = named;
    }
    in_order(found.into_values().collect())
}

// Each word of `text` in a standalone task's form, `S12` or `S12a`.
fn standalone_ids(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| lookup::is_standalone(w))
}

// The task files [`of_dir`] gives, read from disk.
fn read_dir(d: &Path) -> Vec<Listed> {
    if is_home_dir(d) {
        return in_order(listed(At::Tree(&place_of(d).0), None).unwrap_or_default());
    }
    if !d.join(super::tasks::DIR).is_dir() {
        return Vec::new();
    }
    let (root, path) = place_of(d);
    let home = Feature {
        name: py_name(d),
        path,
        folder: Folder::Open, // read by nothing here: the path says where it stands
    };
    listed(At::Tree(&root), Some(&home)).unwrap_or_default()
}

// The standalone tasks' `files` in the order of their numbers, as a feature's lines stand: by name `S10` would come before `S2`, and the
// run list offers the first.
fn in_order(mut files: Vec<Listed>) -> Vec<Listed> {
    files.sort_by_key(|f| {
        let name = f.path.rsplit('/').next().unwrap_or_default();
        let id = name.trim_start_matches('S').trim_end_matches(".md");
        // a late note's `S12a` stands after `S12`
        let number = id.trim_end_matches(|c: char| c.is_ascii_lowercase());
        let letter = id[number.len()..].to_owned();
        (number.parse::<u64>().unwrap_or(u64::MAX), letter)
    });
    files
}

// The task files of the features `homes`, each a directory's path from `specs/`, as the revision `rev` holds them, in that order.
#[must_use]
pub fn of_revision(dir: &Path, rev: &str, homes: &[&str]) -> Vec<Vec<Listed>> {
    if let Some(at) = homes
        .iter()
        .position(|h| is_home_dir(&Path::new("specs").join(h)))
    {
        let mut found = of_revision(dir, rev, &[&homes[..at], &homes[at + 1..]].concat());
        found.insert(at, standalone_at(dir, rev));
        return found;
    }
    if homes.is_empty() {
        return Vec::new();
    }
    let homes: Vec<Feature> = homes
        .iter()
        .map(|home| Feature {
            name: home.rsplit('/').next().unwrap_or_default().to_owned(),
            path: format!("{}/{home}", lookup::SPECS),
            folder: Folder::Open, // read by nothing here either
        })
        .collect();
    listed_at(dir, rev, &homes)
}

// Every standalone task's file as `rev` holds it, parsed once a reading for a commit ([`karo_os::made`]).
fn standalone_at(dir: &Path, rev: &str) -> Vec<Listed> {
    let at = karo_os::ref_tips::pinned(dir, rev);
    let made = karo_os::made::of_commit("standalone task files", &at, || {
        let (found, good) = super::tasks::listed::whole(|| listed(At::Rev(dir, &at), None));
        let good = good && found.is_ok();
        (in_order(found.unwrap_or_default()), good)
    });
    made.to_vec()
}

// The task files of each of the features named `names` as `rev` holds them, in whichever layout it keeps each: one `git ls-tree` for
// them all.
#[must_use]
pub fn of_names(dir: &Path, rev: &str, names: &[&str]) -> Vec<Vec<Listed>> {
    let homes: Vec<String> = names
        .iter()
        .flat_map(|n| places(n, ""))
        .map(|p| p.trim_matches('/')["specs/".len()..].to_owned())
        .collect();
    let homes: Vec<&str> = homes.iter().map(String::as_str).collect();
    let each = homes.len() / names.len().max(1);
    let mut found = of_revision(dir, rev, &homes).into_iter();
    names
        .iter()
        .map(|_| found.by_ref().take(each).flatten().collect())
        .collect()
}

// [`of_names`] of the one feature `name`.
#[must_use]
pub fn of_named(dir: &Path, rev: &str, name: &str) -> Vec<Listed> {
    of_names(dir, rev, &[name]).concat()
}

// Whether a feature's task files add to its file `name` ([`added`]).
#[must_use]
pub fn adds_to(name: &str) -> bool {
    name == OPEN || name == PLAN
}

// The text `text` of a feature's file `name` with what its open task files `files` add to it: their lines to `tasks.md`, whose own
// open task lines are left out, their sections to `plan.md`, whose own sections of them are left out ([`apart`]), nothing to any other. For a reader that asks for a feature's files by name; a rolled-over text's parts are read
// after, in their place.
#[must_use]
pub fn added(name: &str, text: String, files: &[Listed]) -> String {
    match name {
        OPEN => joined(&listed_in(&text), &lines(files, true)),
        PLAN => with_sections(apart(&text, files), files, true),
        _ => text,
    }
}

// The open tasks of the feature directory `d`, its tasks.md and a line for each task's file; "" where it has
// neither, or its tasks.md cannot be read (`tasks::open_text` says so).
#[must_use]
pub fn open_tasks(d: &Path) -> String {
    added(
        OPEN,
        super::archive::files(d)(OPEN).unwrap_or_default(),
        &of_dir(d),
    )
}

// [`open_tasks`] of the feature directory `home` (`specs/open/features/<name>`, a `/` after it or not) as the revision `rev` of the repository at
// `dir` holds it, its lists read by `read`.
#[must_use]
pub fn open_tasks_at(read: super::archive::Read, dir: &Path, rev: &str, home: &str) -> String {
    let home = home.trim_end_matches('/');
    let home = home.strip_prefix("specs/").unwrap_or(home);
    let files = of_revision(dir, rev, &[home]).concat();
    added(OPEN, read(OPEN).unwrap_or_default(), &files)
}

// [`open_tasks_at`] of the standalone tasks' home, of its tasks `ids` alone: each is one file named by its id, which `read` gives by that
// name, so that no other of the thousands there is asked of git. None where one of `ids` is no standalone task's id.
#[must_use]
pub fn open_own_at(read: super::archive::Read, ids: &[String]) -> Option<String> {
    let own = |id: &String| {
        let path = format!("{id}.md");
        let task = super::task_file::read(&path, &read(&path)?);
        Some(Listed {
            path,
            open: true,
            task,
        })
    };
    let ours = ids.iter().all(|id| lookup::is_standalone(id));
    ours.then(|| {
        added(
            OPEN,
            String::new(),
            &ids.iter().filter_map(own).collect::<Vec<_>>(),
        )
    })
}

// The lines of task `task` alone, open or finished, where it is a standalone task and `d` their home, its file the only one read; none
// for a task of a feature or one with no file there.
#[must_use]
pub fn own_lines(d: &Path, task: &str) -> Option<String> {
    if !is_home_dir(d) || !lookup::is_standalone(task) {
        return None;
    }
    let own = named_from(&place_of(d).0, &[task], 1);
    own.first().map(|f| lines(std::slice::from_ref(f), f.open))
}

// The id a file's task has within its feature: `T06` of `F498.T06`.
#[must_use]
pub fn own_id(file: &Listed) -> &str {
    task_file(file.id()).map_or(file.id(), |(_, id)| id)
}

// The file among `files` that is task `task`'s (`T6` finds `T06`).
#[must_use]
pub fn holding<'f>(files: &'f [Listed], task: &str) -> Option<&'f Listed> {
    let key = id_key(task);
    files.iter().find(|f| id_key(own_id(f)) == key)
}

// Where `file`, of the feature directory `d` or of the standalone tasks' home, stands on the disk.
#[must_use]
pub fn on_disk(d: &Path, file: &Listed) -> PathBuf {
    place_of(d).0.join(&file.path)
}

// Where task `task`'s own file in `d` stands, open or finished, and which; none where the task is a line.
#[must_use]
pub fn file_of(d: &Path, task: &str) -> Option<(PathBuf, bool)> {
    // a standalone task's file is named by its id, so no other is read; one asked by another spelling of its id is looked for among all
    if is_home_dir(d) && lookup::is_standalone(task) {
        let own = named_from(&place_of(d).0, &[task], 1);
        if let Some(f) = own.first() {
            return Some((on_disk(d, f), f.open));
        }
    }
    let files = once_of(d);
    holding(&files, task).map(|f| (on_disk(d, f), f.open))
}

// What task `task`'s own file in `d` holds, which alone says its `phase:` and `old-code:`; "" where the task has none.
#[must_use]
pub fn own_text(d: &Path, task: &str) -> String {
    file_of(d, task)
        .and_then(|(at, _)| std::fs::read_to_string(at).ok())
        .unwrap_or_default()
}

// Makes task `own` (`T06`, or `S12` where `d` is the standalone tasks' home) of the feature directory `d` a file of its own, with no text:
// `title`, whose leading tags become its fields, as a filing's do. Where a type is owed ([`work_type::owed_at`]) it is by the signs of
// `title`, else `or_type`. Its path. It writes over no file.
//
// # Errors
// A file that would be malformed, one that stands already, or one that cannot be written.
pub fn open_new(d: &Path, own: &str, title: &str, or_type: &str) -> Result<PathBuf, String> {
    let (dir, id) = if is_home_dir(d) {
        (d.to_path_buf(), own.to_owned())
    } else {
        let key = karo_text::names::key_of(&py_name(d));
        (d.join(super::tasks::DIR), format!("F{key}.{own}"))
    };
    let path = dir.join(format!("{id}.md"));
    let said = |why: String| format!("{}: {why}", path.display());
    let (_, rel) = place_of(d);
    let work = if work_type::owed_at(&rel) {
        Some(work_type::of(title)).filter(|t| !t.is_empty())
    } else {
        Some(String::new())
    };
    let (tags, title, _) = super::task_turned::tags(title);
    let mut fields = vec![
        ("id", id.as_str()),
        ("title", title.as_str()),
        (TYPE, work.as_deref().unwrap_or(or_type)),
    ];
    fields.extend(tags.iter().map(|(k, v)| (k.as_str(), v.as_str())));
    fields.push(("research", "rendering"));
    let text = written(&fields, "");
    super::task_file::read(&id, &text).map_err(|why| said(why.join("; ")))?;
    std::fs::create_dir_all(&dir)
        .and_then(|()| std::fs::File::create_new(&path))
        .and_then(|mut f| std::io::Write::write_all(&mut f, text.as_bytes()))
        .map_err(|e| said(e.to_string()))?;
    Ok(path)
}

// The file at `path` with the field `key` given `value`.
//
// # Errors
// The file unreadable or its header with it, or a file that cannot be written.
pub fn set_field(path: &Path, key: &str, value: &str) -> Result<(), String> {
    let said = |why: String| format!("{}: {why}", path.display());
    let text = std::fs::read_to_string(path).map_err(|e| said(e.to_string()))?;
    let text = with_field(&text, key, value).map_err(|why| said(why.join("; ")))?;
    std::fs::write(path, text).map_err(|e| said(e.to_string()))
}

// The folded notes a task's `text` opens with, and the rest. A plan review judges the rest alone, so a note filed after it owes no new
// one, as under a box.
#[must_use]
pub fn notes_of(text: &str) -> (&str, &str) {
    let long = text
        .split_inclusive('\n')
        .take_while(|l| l.starts_with(FOLDED))
        .map(str::len)
        .sum();
    text.split_at(long)
}

// The task's file `whole` with the folded notes `notes`, whole lines, in place of those it has.
//
// # Errors
// Every fault that leaves its header unread.
pub fn with_notes(whole: &str, notes: &str) -> Result<String, Vec<String>> {
    let (fields, text) = split(whole)?;
    let rest = notes_of(text.trim_start_matches('\n')).1;
    let rest = rest.trim_start_matches('\n');
    let gap = if notes.is_empty() || rest.is_empty() {
        ""
    } else {
        "\n"
    };
    Ok(written(&fields, &format!("{notes}{gap}{rest}")))
}

// `file`'s box line, and under it its research line, its folded notes and its verify line where it has them.
#[must_use]
pub fn line(file: &Listed) -> String {
    let (mark, id) = (if file.open { ' ' } else { 'x' }, own_id(file));
    let task = match &file.task {
        Ok(task) => task,
        Err(faults) => {
            return format!(
                "- [{mark}] {id} {MALFORMED} {} is no task's file: {}\n",
                file.path,
                faults.join("; ")
            )
        }
    };
    let mut out = format!("- [{mark}] {id} ");
    for (key, value) in task.others.iter().filter(|(key, _)| is_tag(key)) {
        // `[bugfix]` is filed as `bugfix: yes`
        if value == "yes" {
            out.extend(["[", key, "] "]);
        } else {
            out.extend(["[", key, ": ", value, "] "]);
        }
    }
    let (own, others) = waits(file, task);
    let touches = if task.touches.is_empty() {
        NOTHING.to_owned()
    } else {
        task.touches.join(", ")
    };
    out.extend([TOUCHES, &touches, "] "]);
    if !others.is_empty() {
        out.extend([WAITS_ON, &others.join(", "), "] "]);
    }
    if !own.is_empty() {
        let lands = if own.len() == 1 { "lands" } else { "land" };
        out.extend(["(waits: ", &own.join(", "), " ", lands, ") "]);
    }
    out.push_str(&task.title);
    let field = |name: &str| task.others.iter().find(|(key, _)| key == name);
    if let Some((_, host)) = field(BUILT_INSIDE) {
        out.extend([" built inside ", host]);
    }
    if let Some((_, why)) = field(WITHDRAWN) {
        out.extend([" Withdrawn ", why]);
    }
    out.push('\n');
    for name in UNDER {
        // a line's verify line stands last, since a tick keeps only a physical task's boxes after it
        if name == VERIFY {
            out.push_str(notes_of(&task.text).0);
        }
        if let Some((key, value)) = field(name) {
            out.extend(["      ", key, ": ", value, "\n"]);
        }
    }
    out
}

// Whether the field `key` is a tag of its line.
fn is_tag(key: &str) -> bool {
    key != BUILT_INSIDE && key != WITHDRAWN && !UNDER.contains(&key)
}

// The file `file` of the feature directory `d` moved to its `closed/` - a standalone task's to `closed/standalone-tasks/` -, its header saying `fields`: the tick of a task that is a file,
// staged as the archive's new files are. It is moved because a file is open or finished by its folder alone, so no other mark would
// close it.
//
// # Errors
// The file unreadable or its header with it, `closed/` that cannot be written, or git that cannot stage the move.
pub fn close(d: &Path, file: &Listed, fields: &[(&str, &str)]) -> Result<(), String> {
    moved(d, file, folders(d), fields)
}

// The file `file` of `d`, closed as withdrawn, moved back among the open ones with no `withdrawn` field, staged as [`close`] stages its
// move: a task that was withdrawn and has been built all the same.
//
// # Errors
// As [`close`]'s.
pub fn reopen_withdrawn(d: &Path, file: &Listed) -> Result<(), String> {
    // git keeps no empty folder, so the last open task's withdrawal took the standalone tasks' one with it
    std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    let (open, closed) = folders(d);
    // a field given no value is not written
    moved(d, file, (closed, open), &[(WITHDRAWN, "")])
}

// Where `d` keeps its open and its closed task files, from `d`.
fn folders(d: &Path) -> (PathBuf, PathBuf) {
    if is_home_dir(d) {
        // `specs/open/standalone-tasks` beside `specs/closed/standalone-tasks`
        let (under, own) = (Path::new("../.."), py_name(d));
        return (PathBuf::new(), under.join(Folder::Closed.name()).join(own));
    }
    let open = Path::new(super::tasks::DIR).to_path_buf();
    let closed = open.join(Folder::Closed.name());
    (open, closed)
}

// `file` moved from the first folder of `d` to the second, its header saying `fields`, both ends staged.
fn moved(
    d: &Path,
    file: &Listed,
    (old, new): (PathBuf, PathBuf),
    fields: &[(&str, &str)],
) -> Result<(), String> {
    let name = file.path.rsplit('/').next().unwrap_or_default();
    let (from, to) = (d.join(&old).join(name), d.join(&new));
    let said = |e: std::io::Error| format!("{}: {e}", file.path);
    let mut text = std::fs::read_to_string(&from).map_err(said)?;
    for (key, value) in fields {
        text = with_field(&text, key, value).map_err(|why| why.join("; "))?;
    }
    std::fs::create_dir_all(&to).map_err(said)?;
    std::fs::write(to.join(name), text).map_err(said)?;
    std::fs::remove_file(&from).map_err(said)?;
    let [old, new] = [old, new].map(|at| at.join(name).to_string_lossy().into_owned());
    super::archive::stage_paths(d, &[&old, &new])
}

// What the tag `open` of a box line says ([`TOUCHES`], [`WAITS_ON`]); none on a line without it. The tag is read among those the line
// opens with, so a line that quotes one in its prose has none.
fn tag<'l>(line: &'l str, open: &str) -> Option<&'l str> {
    let mut rest = line.trim_start();
    rest = ["- [ ] ", "- [x] "]
        .iter()
        .find_map(|mark| rest.strip_prefix(mark))
        .map_or(rest, |r| r.split_once(' ').map_or("", |(_, r)| r));
    while rest.starts_with('[') {
        let (tag, after) = rest.split_once(']')?;
        if let Some(said) = tag.strip_prefix(open) {
            return Some(said);
        }
        rest = after.trim_start();
    }
    None
}

// The paths, parted by commas, that the box line `line` of a task's own file says it touches; none for a line without the tag.
#[must_use]
pub fn touches_of(line: &str) -> Option<&str> {
    tag(line, TOUCHES)
}

// What the box line `line`, or its title alone, waits on outside its own feature: `S118`, `F123.T118` or `F123`.
#[must_use]
pub fn waits_outside(line: &str) -> Vec<&str> {
    tag(line, WAITS_ON).map_or_else(Vec::new, |said| said.split(", ").collect())
}

// What `task` waits on: the tasks of its own feature by their ids there, and the rest as its header names them.
fn waits(file: &Listed, task: &TaskFile) -> (Vec<String>, Vec<String>) {
    let home = task_file(file.id()).map(|(feature, _)| feature);
    let (mut own, mut others) = (Vec::new(), Vec::new());
    for word in &task.waits_on {
        match task_file(word) {
            Some((feature, id)) if Some(feature) == home => own.push(id.to_owned()),
            _ => others.push(word.clone()),
        }
    }
    (own, others)
}

// The lines of those of `files` that are open, or of those that are not.
#[must_use]
pub fn lines(files: &[Listed], open: bool) -> String {
    files.iter().filter(|f| f.open == open).map(line).collect()
}

// Whether `line` holds research boxes, by its shape: an indented checkbox.
fn holds_boxes(line: &str) -> bool {
    line.starts_with([' ', '\t']) && line.trim_start().starts_with("- [")
}

// The research boxes of `file`, as they stand under a list's line: the box lines its text opens with, before its first heading.
#[must_use]
pub fn boxes(file: &Listed) -> String {
    let text = file.task.as_ref().map_or("", |t| t.text.as_str());
    text.lines()
        .take_while(|l| !l.starts_with('#'))
        .filter(|l| holds_boxes(l))
        .flat_map(|l| [l, "\n"])
        .collect()
}

// The task's file `whole` with the lines of those boxes as `ticked` writes them.
#[must_use]
pub fn boxes_ticked(whole: &str, ticked: impl Fn(&str) -> String) -> String {
    let mut headed = false;
    whole
        .split_inclusive('\n')
        .map(|l| {
            headed |= l.starts_with('#');
            if headed || !holds_boxes(l) {
                l.to_owned()
            } else {
                ticked(l)
            }
        })
        .collect()
}

// `file`'s text as a plan's section, its folded notes left out: as it stands where it opens with a heading of the task's own, else under
// one.
#[must_use]
pub fn section(file: &Listed) -> String {
    let Ok(task) = &file.task else {
        return String::new();
    };
    let text = notes_of(&task.text).1.trim();
    if text.is_empty() {
        return String::new();
    }
    let id = own_id(file);
    let first = text.lines().next().unwrap_or_default();
    let title = first.trim_start_matches('#');
    let headed = title.len() < first.len()
        && leading_tasks(title.trim_start())
            .iter()
            .any(|t| id_key(t) == id_key(id));
    if headed {
        format!("{text}\n")
    } else {
        format!("### {id} ({})\n\n{text}\n", task.title)
    }
}

// Where byte `at` of `plan` with the sections of its open task files after it ([`with_sections`]) stands: the file, from the feature's
// directory, and its 1-based line there, its title's for a heading the file does not have. `text_of` reads a file by its path from the
// root. None where `at` is in the plan's own text.
#[must_use]
pub fn place_in(
    plan: &str,
    files: &[Listed],
    at: usize,
    text_of: impl Fn(&str) -> String,
) -> Option<(String, usize)> {
    if at < plan.len() {
        return None;
    }
    let mut whole = plan.to_owned();
    for file in files.iter().filter(|f| f.open) {
        whole = with_sections(whole, std::slice::from_ref(file), true);
        if at >= whole.len() {
            continue;
        }
        let shown = section(file);
        let within = at.saturating_sub(whole.len() - shown.len());
        let text = text_of(&file.path);
        // the section ends with the file's own text, whatever heading was put over it
        let own = file
            .task
            .as_ref()
            .map_or("", |t| notes_of(&t.text).1.trim());
        let heading = shown.trim_end().len() - own.len();
        let start = text.rfind(own).filter(|_| within >= heading);
        let to = start.map_or_else(
            || text.find("\ntitle:").map_or(0, |t| t + 1),
            |start| start + within - heading,
        );
        let line = text[..to.min(text.len())].matches('\n').count() + 1;
        let name = file.path.rsplit('/').next().unwrap_or_default();
        let in_tasks = file.path.rsplit_once("/tasks/");
        let rel = in_tasks.map_or_else(
            || name.to_owned(),
            |(_, rel)| format!("{}/{rel}", super::tasks::DIR),
        );
        return Some((rel, line));
    }
    None
}

// `plan` with the sections of those of `files` that are open, or of those that are not, after its own.
#[must_use]
pub fn with_sections(plan: String, files: &[Listed], open: bool) -> String {
    let mut out = plan;
    for text in files.iter().filter(|f| f.open == open).map(section) {
        if text.is_empty() {
            continue;
        }
        if !out.is_empty() {
            out.push_str(if out.ends_with('\n') { "\n" } else { "\n\n" });
        }
        out.push_str(&text);
    }
    out
}

mod apart;
pub use apart::{apart, apart_from, place_apart, sections_of};
#[cfg(test)]
mod tests;
