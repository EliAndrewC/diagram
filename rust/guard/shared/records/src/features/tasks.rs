// A feature's tasks: each is a file of its own in `tasks/` (`task_file`), and `tasks.md` keeps the feature's GM review line. The tasks
// ticked while a task was a line stand in `tasks-done.md` and its parts, and in a closed feature's `tasks.md`; an open task's line is read
// by nothing ([`listed_in`]).
//
// THE ONE READER. Every reader that needs the ticked tasks - the feature state, the next free id, the closing check, the tick's own
// "already ticked", the research boxes, the feature report, the push's plan check, the feature-approval guard - reads both files
// through [`all_text`] (or [`joined`], where the texts come from `git show`); a reader of the open tasks alone reads [`open_text`]. It
// lives here, in the guard, because the guard cannot build on the gate's crates and both read it.

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::lookup::{At, Which};
use super::{re, read_text, task_view};

// The file of the feature's GM review line, and in a closed feature of the tasks ticked while a task was a line.
pub const OPEN: &str = "tasks.md";
// The directory of a feature's tasks, feature-relative: each open one's file, and the finished ones' in its `closed/`.
pub const DIR: &str = "tasks";
// The archived tasks' file.
pub const DONE: &str = "tasks-done.md";
// The line a tasks.md carries whose ticked lines were moved out of it.
pub const POINTER: &str = "Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.";

static TICKED: LazyLock<Regex> = LazyLock::new(|| re(r"^- \[[xX]\] ([ST]\d+[a-z]?)\b"));
// A task line's id: a column-0 box with a `T<n>` id, or a standalone task's `S<n>` (spec-lint's check 7 reads ids by it too).
static ID_LINE: LazyLock<Regex> = LazyLock::new(|| re(r"^- \[[ xX]\] ([ST]\d+[a-z]?)\b"));

// The task id `line` carries, where it is a column-0 task line: what spec-lint's check 7 and [`taken`] read.
#[must_use]
pub fn line_id(line: &str) -> Option<&str> {
    let c = ID_LINE.captures(line).ok().flatten()?;
    c.get(1).map(|m| m.as_str())
}

// The id a task id names, its number's leading zeros dropped: `T076` and `T76` are one id, `T076a` is `T76a`, `T00` is `T0`. Were
// they two, a feature could hold both, one written by hand and one filed by `make task-add`, and a reader, a brief and a tick could
// not tell them apart.
#[must_use]
pub fn id_key(id: &str) -> String {
    // a standalone task's `S7` is no feature's `T7`
    let kind = if id.starts_with('S') { 'S' } else { 'T' };
    let rest = id.strip_prefix(kind).unwrap_or(id);
    let digits = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    let number = rest[..digits].trim_start_matches('0');
    let number = if number.is_empty() { "0" } else { number };
    format!("{kind}{number}{}", &rest[digits..])
}

// Each task id on two or more task lines of `text` - a feature's tasks read as one ([`joined`], [`all_text_at`]) - once, in the
// order its second line comes: spec-lint's check 7, asked where a commit lands on `staging` or `develop`.
#[must_use]
pub fn taken(text: &str) -> Vec<String> {
    let mut seen = std::collections::BTreeSet::new();
    let mut named = std::collections::BTreeSet::new();
    let mut out: Vec<String> = Vec::new();
    for id in text.lines().filter_map(line_id) {
        let key = id_key(id);
        if !seen.insert(key.clone()) && named.insert(key) {
            out.push(id.to_owned());
        }
    }
    out
}

// The text of `path` where it is a file, else "".
fn text_if_file(path: &Path) -> Result<String, String> {
    if path.is_file() {
        read_text(path)
    } else {
        Ok(String::new())
    }
}

// The reservation file in the git common directory: one line an id handed out, `<feature> T<n>`, never rewritten but by
// `task_add::id::release` under the filing lock. A tree git does not know has no other worktree to clash with, and keeps none.
pub const RESERVED: &str = "task-ids.txt";

// The reservation file of the repository holding `d`, none outside git: its common directory read by the layout resolver from the
// files, the one store every tree of the clone - or of the develop branch layout's main checkout - shares, a tree git cannot answer
// for among them.
#[must_use]
pub fn reserved_path(d: &Path) -> Option<std::path::PathBuf> {
    karo_text::layout::common_dir(d).map(|c| c.join(RESERVED))
}

// The ids [`RESERVED`] holds for `d`'s feature, as numbers; none where it cannot be read.
#[must_use]
pub fn reserved(d: &Path) -> Vec<u128> {
    let name = d.file_name().unwrap_or_default().to_string_lossy();
    reserved_path(d)
        .and_then(|p| std::fs::read_to_string(p).ok())
        .unwrap_or_default()
        .lines()
        .filter_map(|l| {
            let (f, t) = l.split_once(' ')?;
            // `S<n>`: a standalone task's, whose folder's name stands for the feature's
            let n = t.strip_prefix(['T', 'S'])?.parse().ok()?;
            (f == name).then_some(n)
        })
        .collect()
}

// The archived tasks of feature directory `d` ("" where there are none).
//
// # Errors
// A tasks-done.md that cannot be read.
pub fn done_text(d: &Path) -> Result<String, String> {
    let text = if d.join(super::archive::DIR).is_dir() {
        // split into parts: every part, then the flat tail
        super::archive::text(&super::archive::files(d), DONE)
    } else {
        text_if_file(&d.join(DONE))?
    };
    Ok(joined(
        &text,
        &task_view::lines(&task_view::once_of(d), false),
    ))
}

// The archived tasks of the feature named `name` as `rev` holds it under `dir`, open or closed, its parts too ([`done_text`] at a
// rev; "" where none): the index and the flat tail in one `git cat-file --batch`, then the parts it names in another. WHY: a queue
// that reads `staging`'s tasks.md must read `staging`'s archive beside it, not the clone's own, or a box `staging` has archived and
// the clone not yet taken reads as no box at all.
#[must_use]
pub fn done_text_at(dir: &Path, rev: &str, name: &str) -> String {
    let at = |rel: &str| format!("{name}/{rel}");
    let first = super::spec_dir::blobs(dir, rev, &[at(super::archive::INDEX), at(DONE)]);
    let parts: Vec<String> =
        super::archive::part_paths(&|rel| first.get(&at(rel)).cloned().flatten(), DONE)
            .iter()
            .map(|p| at(p))
            .collect();
    let more = super::spec_dir::blobs(dir, rev, &parts);
    let read = |rel: &str| {
        let held = first.get(&at(rel)).or_else(|| more.get(&at(rel)));
        held.cloned().flatten()
    };
    let text = super::archive::text(&read, DONE);
    joined(
        &text,
        &task_view::lines(&task_view::of_named(dir, rev, name), false),
    )
}

// The open tasks' text and the archived ones', as one text for a reader that counts or finds tasks (never for one that writes back): a
// newline between them, so the last line of one never runs into the first of the other.
#[must_use]
pub fn joined(open: &str, done: &str) -> String {
    if done.is_empty() {
        return open.to_owned();
    }
    let gap = if open.is_empty() || open.ends_with('\n') {
        ""
    } else {
        "\n"
    };
    format!("{open}{gap}{done}")
}

// The open tasks of feature directory `d` as lines: its tasks.md ([`listed_in`]; "" where that is not a file), then a line for each task's file.
//
// # Errors
// A tasks.md that cannot be read.
pub fn open_text(d: &Path) -> Result<String, String> {
    let list = text_if_file(&d.join(OPEN))?;
    Ok(joined(
        &listed_in(&list),
        &task_view::lines(&task_view::once_of(d), true),
    ))
}

// Every task of `d`, open and archived ([`joined`]).
//
// # Errors
// A tasks.md or tasks-done.md that cannot be read.
pub fn all_text(d: &Path) -> Result<String, String> {
    // the task files, which both read, are listed once
    karo_os::held::held(|| Ok(joined(&open_text(d)?, &done_text(d)?)))
}

// Every task of feature `key`'s spec directory (its whole name, or the one of its number) as `rev` holds it, read from git under
// `dir` ([`joined`] of its tasks.md and its archived tasks, parts too): "" where the rev or the directory is missing. For a reader
// of a rev no tree has checked out, such as the lane and the repair entries asking what `origin/main` ticks.
#[must_use]
pub fn all_text_at(dir: &Path, rev: &str, key: &str) -> String {
    let read = |at: &str| TextsAt::new(dir, at).get(key).to_owned();
    listed::of_root(dir, rev, &format!("tasks of {key}"), read)
}

// [`all_text_at`] for many features of one `rev`, each read once and kept, since a feature asked alone costs its own git calls: the
// features are listed ONCE whatever the count, and those asked together by [`TextsAt::prefetch`] have their lists read in two `git
// cat-file --batch` calls between them (the indexes and tails of all, then the parts they name).
pub struct TextsAt {
    dir: std::path::PathBuf,
    rev: String,
    listed: Option<Vec<super::lookup::Feature>>,
    texts: std::collections::BTreeMap<String, String>,
    // The task map as `rev` holds it, read once ([`TextsAt::moves`]).
    moves: Option<std::sync::Arc<Vec<super::moved::Move>>>,
    // The file names of the closed standalone tasks, listed once ([`TextsAt::ticks`]).
    closed: Option<Vec<String>>,
}

impl TextsAt {
    // A reader of `rev`'s tasks under `dir`, nothing read yet.
    #[must_use]
    pub fn new(dir: &Path, rev: &str) -> Self {
        Self {
            dir: dir.to_path_buf(),
            rev: rev.to_owned(),
            listed: None,
            texts: std::collections::BTreeMap::new(),
            moves: None,
            closed: None,
        }
    }

    // The task map (`features::moved::MAP`) as `rev` holds it, read now unless already read: no move where it is absent, and one
    // with a malformed line moves nothing, as [`super::moved::resolve`] reads such a map. A reader of `origin/main`'s ticks must
    // follow that rev's map, never a tree's.
    pub fn moves(&mut self) -> std::sync::Arc<Vec<super::moved::Move>> {
        let (dir, rev) = (&self.dir, &self.rev);
        std::sync::Arc::clone(self.moves.get_or_insert_with(|| {
            let map = super::moved::MAP.trim_start_matches("specs/");
            let text = blobs(dir, rev, "specs", &[map]).remove(map).flatten();
            std::sync::Arc::new(super::moved::parse(&text.unwrap_or_default()).unwrap_or_default())
        }))
    }

    // Whether `rev` holds feature `key`'s one spec directory.
    pub fn holds(&mut self, key: &str) -> bool {
        self.spec_of(key).is_some()
    }

    // Feature `key`'s text ([`all_text_at`]'s), read now unless already read.
    pub fn get(&mut self, key: &str) -> &str {
        self.prefetch(&[key]);
        self.texts.get(key).map_or("", String::as_str)
    }

    // Whether `rev` holds task `id` of feature `key` ticked, by its own box, the task map left aside. A standalone task is ticked by its
    // file's folder, so its folder is listed and no file read: the home's 1,400 files are 11 git runs and 6.6 MB of text.
    fn ticks(&mut self, key: &str, id: &str) -> bool {
        if !super::lookup::is_home(key) {
            return archived(self.get(key), id);
        }
        let at = At::Rev(&self.dir, &self.rev);
        let closed = self
            .closed
            .get_or_insert_with(|| super::lookup::closed_standalone(at));
        closed
            .iter()
            .any(|name| name.strip_suffix(".md") == Some(id))
    }

    // The directory of the one feature `key` names ([`super::lookup`]), its path from the spec root.
    fn spec_of(&mut self, key: &str) -> Option<String> {
        if super::lookup::is_home(key) {
            let home = super::lookup::standalone_home().path;
            return home.strip_prefix("specs/").map(str::to_owned);
        }
        let (dir, rev) = (&self.dir, &self.rev);
        // a revision that cannot be listed holds no feature, as one that lacks the spec root
        let listed = self.listed.get_or_insert_with(|| {
            super::lookup::features(At::Rev(dir, rev), Which::All).unwrap_or_default()
        });
        let [spec] = super::lookup::named(listed, key)[..] else {
            return None;
        };
        spec.path.strip_prefix("specs/").map(str::to_owned)
    }

    // Reads every one of `keys` not yet read, together.
    // A slice, not a generic iterator: each caller would else have its own copy of the loop's closure, a line the coverage counts
    // and no test reaches.
    pub fn prefetch(&mut self, keys: &[&str]) {
        let mut specs: Vec<(String, String)> = Vec::new();
        for &key in keys {
            if self.texts.contains_key(key) || specs.iter().any(|(k, _)| k == key) {
                continue;
            }
            match self.spec_of(key) {
                Some(spec) => specs.push((key.to_owned(), spec)),
                None => {
                    self.texts.insert(key.to_owned(), String::new());
                }
            }
        }
        if specs.is_empty() {
            return;
        }
        // the files read in two `git cat-file --batch` calls - the index and both tails, then the parts it names - since a `git
        // show` a file would start git once for each part of a long archive
        let firsts: Vec<String> = specs
            .iter()
            .flat_map(|(_, s)| [super::archive::INDEX, OPEN, DONE].map(|r| format!("{s}/{r}")))
            .collect();
        let first = blobs(&self.dir, &self.rev, "specs", &firsts);
        let parts: Vec<String> = specs
            .iter()
            .flat_map(|(_, s)| {
                let read = |rel: &str| first.get(&format!("{s}/{rel}")).cloned().flatten();
                super::archive::part_paths(&read, DONE)
                    .into_iter()
                    .map(move |p| format!("{s}/{p}"))
                    .collect::<Vec<_>>()
            })
            .collect();
        let more = blobs(&self.dir, &self.rev, "specs", &parts);
        let homes: Vec<&str> = specs.iter().map(|(_, s)| s.as_str()).collect();
        let files = task_view::of_revision(&self.dir, &self.rev, &homes);
        for ((key, s), files) in specs.into_iter().zip(files) {
            let read = |rel: &str| {
                let at = format!("{s}/{rel}");
                first.get(&at).or_else(|| more.get(&at)).cloned().flatten()
            };
            let done = super::archive::text(&read, DONE);
            let open = listed_in(&read(OPEN).unwrap_or_default());
            let open = joined(&open, &task_view::lines(&files, true));
            let done = joined(&done, &task_view::lines(&files, false));
            self.texts.insert(key, joined(&open, &done));
        }
    }
}

// The files `rels` of `spec` (a directory path in the repository) as `rev` holds them, read by ONE `git cat-file --batch` under
// `dir`: each `None` where the rev lacks it, every one `None` where git cannot be run, and those after the cut where its output is
// cut short. Many files of the spec root, or of any directory under it, are read by their ids ([`listed`]).
pub fn blobs(
    dir: &Path,
    rev: &str,
    spec: &str,
    rels: &[impl AsRef<str>],
) -> std::collections::HashMap<String, Option<String>> {
    if let Some(own) = listed::own(spec) {
        let names: Vec<String> = rels
            .iter()
            .map(|r| format!("{own}{}", r.as_ref()))
            .collect();
        if let Some(read) = listed::read(dir, rev, &names) {
            let read = read.into_iter();
            return read
                .map(|(name, text)| (name[own.len()..].to_owned(), text))
                .collect();
        }
    }
    let rels: Vec<&str> = rels.iter().map(AsRef::as_ref).collect();
    let mut out = rels.iter().map(|r| ((*r).to_owned(), None)).collect();
    batch(dir, &mut out, &rels, &|r| format!("{rev}:{spec}/{r}"));
    out
}

// The names one `git cat-file` is asked: its reply stands whole in memory beside the bodies parsed of it, and a ranking's ask for every
// feature's files in one was 134 MB of the lane's runner and of the coordinator's watchdog (2026-12-24).
// PROCESS: GUESS
const ASKED_AT_ONCE: usize = 128;

// Reads into `out` the objects `rels`, each asked of git under `dir` as `name` words it, [`ASKED_AT_ONCE`] of them to a git; git is not
// started for none. Not generic: line coverage counts each instantiation by itself.
fn batch(
    dir: &Path,
    out: &mut std::collections::HashMap<String, Option<String>>,
    rels: &[&str],
    name: &dyn Fn(&str) -> String,
) {
    for some in rels.chunks(ASKED_AT_ONCE) {
        let ask = some.iter().fold(String::new(), |mut ask, r| {
            ask.push_str(&name(r));
            ask.push('\n');
            ask
        });
        // git that cannot be asked reads as an empty reply: every file of it `None`
        let stdout = karo_os::objects::batch(dir, ask).unwrap_or_else(|| {
            listed::failed();
            Vec::new()
        });
        parse_batch(out, some, &stdout);
    }
}

// `git cat-file --batch`'s reply `stdout` to the asks `rels`, in order, into `out`: a blob's body under its name, a missing
// name or another kind left as it was, and the walk stopped where the reply is cut short.
fn parse_batch(
    out: &mut std::collections::HashMap<String, Option<String>>,
    rels: &[impl AsRef<str>],
    stdout: &[u8],
) {
    let mut rest = stdout;
    for rel in rels {
        let Some(end) = rest.iter().position(|b| *b == b'\n') else {
            break;
        };
        let head = karo_text::lossy::text(&rest[..end]);
        rest = &rest[end + 1..];
        // `<oid> <type> <size>`, else `<name> missing` (or `ambiguous`), which carries no body
        let mut words = head.rsplitn(3, ' ');
        let (size, kind) = (
            words.next().unwrap_or_default(),
            words.next().unwrap_or_default(),
        );
        let Ok(size) = size.parse::<usize>() else {
            continue;
        };
        let Some(body) = rest.get(..size) else {
            break;
        };
        if kind == "blob" {
            out.insert(rel.as_ref().to_owned(), Some(karo_text::lossy::text(body)));
        }
        rest = rest.get(size + 1..).unwrap_or_default();
    }
}

// EVERY ID `text` HOLDS TICKED (`- [x] T402 ...`, column 0), once: [`archived`] for a whole set of ids at one pass. A merge can put
// a task's open box back beside its archived tick, and a reader that asked the open box alone would read a tick as still owed.
#[must_use]
pub fn ticked_ids(text: &str) -> std::collections::BTreeSet<String> {
    text.lines()
        .filter(|l| l.starts_with("- [x] ") || l.starts_with("- [X] "))
        .filter_map(|l| TICKED.captures(l).ok().flatten().map(|c| c[1].to_owned()))
        .collect()
}

// Whether every one of `tasks` (a bare id of the feature `key`, its number, or `<feature>:<task>`) is ticked on the rev that `ticks`
// reads, each feature's tasks text read once. No task is not ticked. The repair queue reads its landed entries by it, and the round
// arbiter's list the triggers of closed tasks.
//
// Each task is read through that rev's task map: `make task-move` renames a closing feature's open entries alone, so an
// answered or landed one keeps the closed key, and once the closed feature's directory is removed its ticks would read as none and
// a landed entry would open again. A task the map moves is ticked where its successor's box is ticked; one of a closed feature (a
// feature the map moves tasks out of) that the map leaves, its directory gone, is ticked - the move carries every open task, so one
// it left was not open. A feature no move names whose directory the rev lacks (not landed there yet) is not closed.
#[must_use]
pub fn all_ticked(ticks: &mut TextsAt, tasks: &[String], key: &str) -> bool {
    !tasks.is_empty()
        && tasks.iter().all(|t| {
            let (k, id) = karo_text::names::own(key, t.as_str());
            let moves = ticks.moves();
            let from = (k.to_owned(), id.to_owned());
            if let Some((k, id)) = super::moved::follow(&moves, &from) {
                return ticks.ticks(&k, &id);
            }
            let closed = moves.iter().any(|m| m.from.0 == k);
            (closed && !ticks.holds(k)) || ticks.ticks(k, id)
        })
}

// Does the archived text hold `task` ticked?
#[must_use]
pub fn archived(done: &str, task: &str) -> bool {
    // only a line opening `- [x] <task>` or `- [X] <task>` can match, so the regex reads those alone: a hand-in is asked over a
    // feature's whole task text, and run on every line the regex took about a third of `make lane`'s time
    let could = |l: &str| {
        let b = l.as_bytes();
        b.len() > 6
            && b.starts_with(b"- [")
            && matches!(b[3], b'x' | b'X')
            && b[4..6] == *b"] "
            && b[6..].starts_with(task.as_bytes())
    };
    done.lines().filter(|l| could(l)).any(|l| {
        TICKED
            .captures(l)
            .ok()
            .flatten()
            .is_some_and(|c| &c[1] == task)
    })
}

fn blank(line: &str) -> bool {
    line.trim().is_empty()
}

fn indented(line: &str) -> bool {
    line.starts_with([' ', '\t']) && !blank(line)
}

// Where the block starting at line `at` ends: its indented lines, and a blank run only where an indented line follows it (old features
// wrote a task's notes in paragraphs); the blank lines after it are not its own.
pub(super) fn block_end(lines: &[&str], at: usize) -> usize {
    let mut end = at + 1;
    let mut i = at + 1;
    while i < lines.len() {
        if indented(lines[i]) {
            i += 1;
            end = i;
        } else if blank(lines[i]) {
            i += 1;
        } else {
            break;
        }
    }
    end
}

pub mod listed;
mod open_lines;
pub use open_lines::{listed_in, open_box};
#[cfg(test)]
mod tests;
