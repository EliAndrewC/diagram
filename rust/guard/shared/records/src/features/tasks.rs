// A feature's tasks, the open ones in `tasks.md` and the ticked ones archived in `tasks-done.md` (feature 449 T142).
//
// WHY (the GM, 2026-11-15: "please do that, because I imagine that will make our long-running featuers with tons of tasks much more
// token efficient"). 449's tasks.md held 131 ticked tasks of 137, about 63 KB, read whole by every session and agent that opened it to
// find the six still open. A ticked task is finished text: the tick moves its block - its `- [x] Tnn` line and the indented lines
// under it - into `tasks-done.md`, as the tick already moves a finished plan section from plan.md to plan-done.md (feature 385 T63).
//
// THE ONE READER (FR-003). Every reader that needs the ticked tasks - the spec-kit state, the next free id, the closing check, the
// tick's own "already ticked", the research boxes, the feature report, the push's plan check, the feature-approval guard - reads both
// files through [`all_text`] (or [`joined`], where the texts come from `git show`); a reader of the open tasks alone reads tasks.md as
// before. It lives here, in the guard, because the guard cannot build on the gate's crates and both read it.
//
// WHAT MOVES, AND WHAT STAYS (feature 449 T142's decisions):
// - every ticked task with an id (`- [x] T<n>`) whose lines hold no open box: a ticked task with a box still open under it is not
//   done (feature 330's indented rule) and still holds a landing (`holding_with` reads it in tasks.md), so it stays;
// - NO "most recent few" are kept: nothing reads a ticked task from tasks.md - the tick prints what it moved, the land's commit names
//   it, `git log` holds its time and the verify note travels with its block - so a kept window would be a number with no reason;
// - the GM-review box (`- [ ] GM review (make gm-reviewed F=<n>) [lands-open]`) has no task id and never moves: `make gm-reviewed`,
//   `ensure_box` and the state rule's "landed, the GM's box open" read it in tasks.md; nor do the phase headings, the `## Occasions`
//   section the reviews read, or any prose;
// - tasks-done.md holds the blocks in task order (by id), each byte for byte, under one header line; tasks.md gets ONE pointer line
//   under its title. No marker is left where a block stood: the tick ends a task's block at the next column-0 `- [` or `## ` and keeps
//   only box lines after its `verify:` line, so a column-0 marker below a task would be eaten by that task's next tick.

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::{re, read_text};

// The open tasks' file.
pub const OPEN: &str = "tasks.md";
// The archived tasks' file.
pub const DONE: &str = "tasks-done.md";
// The one line tasks.md carries once a task has moved.
pub const POINTER: &str = "Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.";

static TICKED: LazyLock<Regex> = LazyLock::new(|| re(r"^- \[[xX]\] (T(\d+)([a-z]?))\b"));
static ANY_BOX: LazyLock<Regex> = LazyLock::new(|| re(r"^- \[[ xX]\] "));
// A task line's id: a column-0 box with a `T<n>` id (spec-lint's check 7 reads ids by it too).
static ID_LINE: LazyLock<Regex> = LazyLock::new(|| re(r"^- \[[ xX]\] (T\d+[a-z]?)\b"));

// The task id `line` carries, where it is a column-0 task line: what spec-lint's check 7 and [`taken`] read.
#[must_use]
pub fn line_id(line: &str) -> Option<&str> {
    let c = ID_LINE.captures(line).ok().flatten()?;
    c.get(1).map(|m| m.as_str())
}

// The id a task id names, its number's leading zeros dropped (474 T23): `T076` and `T76` are one id, `T076a` is `T76a`, `T00` is
// `T0`. 463 held both `T076` (a unit its spec cycle wrote) and `T76` (a follow-up `make task-add` filed), which a reader, a brief and
// a tick could not tell apart.
#[must_use]
pub fn id_key(id: &str) -> String {
    let rest = id.strip_prefix('T').unwrap_or(id);
    let digits = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    let number = rest[..digits].trim_start_matches('0');
    let number = if number.is_empty() { "0" } else { number };
    format!("T{number}{}", &rest[digits..])
}

// Each task id on two or more task lines of `text` - a feature's tasks read as one ([`joined`], [`all_text_at`]) - once, in the
// order its second line comes (464 T131: spec-lint's check 7, asked where a commit lands on `staging` or `develop`).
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

// GUARD_EDIT_OK: feature 489 T53 - the filing's reservation reader moved here from the gate (`task_add::id`), its one copy
// The reservation file in the git common directory: one line an id handed out, `<feature> T<n>`, never rewritten but by
// `task_add::id::release` under the filing lock. A tree git does not know has no other worktree to clash with, and keeps none.
pub const RESERVED: &str = "task-ids.txt";

// The reservation file of the repository holding `d`, none outside git: its common directory read by the layout resolver from the
// files (463 T065), the one store every tree of the clone - or of the develop branch layout's main checkout - shares, a tree git
// cannot answer for among them.
#[must_use]
pub fn reserved_path(d: &Path) -> Option<std::path::PathBuf> {
    l7r_base::layout::common_dir(d).map(|c| c.join(RESERVED))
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
            let n = t.strip_prefix('T')?.parse().ok()?;
            (f == name).then_some(n)
        })
        .collect()
}

// The archived tasks of feature directory `d` ("" where there are none).
//
// # Errors
// A tasks-done.md that cannot be read.
pub fn done_text(d: &Path) -> Result<String, String> {
    if d.join(super::archive::DIR).is_dir() {
        // split into parts (451 T537): every part, then the flat tail
        return Ok(super::archive::text(&super::archive::files(d), DONE));
    }
    text_if_file(&d.join(DONE))
}

// GUARD_EDIT_OK: feature 477 T22 - a new operation: the archived tasks read at a rev, so the queue reads tasks-done.md as staging holds it
// The archived tasks of `spec` (a directory path in the repository) as `rev` holds it under `dir`, its parts too ([`done_text`] at a
// rev; "" where none): the index and the flat tail in one `git cat-file --batch`, then the parts it names in another. WHY (477 T22):
// at `staged` the queue read `staging`'s tasks.md beside the clone's own tasks-done.md, so a box `staging` had archived and the
// clone not yet taken read as no box at all.
#[must_use]
pub fn done_text_at(dir: &Path, rev: &str, spec: &str) -> String {
    let first = blobs(dir, rev, spec, &[super::archive::INDEX, DONE]);
    let parts = super::archive::part_paths(&|rel| first.get(rel).cloned().flatten(), DONE);
    let more = blobs(dir, rev, spec, &parts);
    let read = |rel: &str| first.get(rel).or_else(|| more.get(rel)).cloned().flatten();
    super::archive::text(&read, DONE)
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

// GUARD_EDIT_OK: 477 T330 the open tasks read with their rolled-over parts, adding no refusal
// The open tasks of feature directory `d` ("" where tasks.md is not a file): tasks.md as it stood unsplit, its rolled-over parts
// read in their place (477 T330, `archive::tasks_parts`).
//
// # Errors
// A tasks.md that cannot be read.
pub fn open_text(d: &Path) -> Result<String, String> {
    let text = text_if_file(&d.join(OPEN))?;
    if super::archive::tasks_parts::listed(&text).is_empty() {
        return Ok(text);
    }
    Ok(super::archive::tasks_parts::full(d))
}

// Every task of `d`, open and archived ([`joined`]).
//
// # Errors
// A tasks.md or tasks-done.md that cannot be read.
pub fn all_text(d: &Path) -> Result<String, String> {
    Ok(joined(&open_text(d)?, &done_text(d)?))
}

// Every task of feature `key`'s spec directory (`specs/<key>` or the one `specs/<key>-*`) as `rev` holds it, read from git under
// `dir` ([`joined`] of its tasks.md and its archived tasks, parts too): "" where the rev or the directory is missing. For a reader of
// a rev no tree has checked out (461 T79: the lane and the repair entries asking what `origin/main` ticks).
#[must_use]
pub fn all_text_at(dir: &Path, rev: &str, key: &str) -> String {
    TextsAt::new(dir, rev).get(key).to_owned()
}

// [`all_text_at`] for many features of one `rev`, each read once and kept (470 T97): ONE `ls-tree` of `specs/` whatever the count,
// and the features asked together by [`TextsAt::prefetch`] read in two `git cat-file --batch` calls between them (the indexes and
// tails of all, then the parts they name), where each feature asked alone cost those three. WHY: `make lane` read origin/main's
// tasks for 4 features in 4 `ls-tree` and 6 `cat-file` calls (2026-12-04, `GIT_TRACE`), `landed_on` and `repairs::open` apart.
pub struct TextsAt {
    dir: std::path::PathBuf,
    rev: String,
    listed: Option<Vec<String>>,
    texts: std::collections::BTreeMap<String, String>,
    // The task map as `rev` holds it, read once ([`TextsAt::moves`], 489 T26).
    moves: Option<std::sync::Arc<Vec<super::moved::Move>>>,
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
        }
    }

    // GUARD_EDIT_OK: feature 489 T26 - an operation added: the task map and a feature's directory as `rev` holds them
    // The task map (`features::moved::MAP`) as `rev` holds it, read now unless already read: no move where it is absent, and one
    // with a malformed line moves nothing, as [`super::moved::resolve`] reads such a map (489 T26: rule 4 of the repair entries
    // reads `origin/main`'s ticks, so it reads that rev's map, never a tree's).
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

    // The one directory under `specs/` that `key` names (`specs/<key>` or the one `specs/<key>-*`), its name without `specs/`.
    fn spec_of(&mut self, key: &str) -> Option<String> {
        let listed = self.listed.get_or_insert_with(|| {
            // its start retried (462 T640: under a shim failing every 300th start, an empty read here dropped a lane test's set)
            l7r_base::spawn::output(
                std::process::Command::new("git")
                    .arg("-C")
                    .arg(&self.dir)
                    .args(["ls-tree", "-d", "--name-only", &self.rev, "specs/"]),
            )
            .ok()
            .filter(|o| o.status.success())
            .map(|o| {
                String::from_utf8_lossy(&o.stdout)
                    .lines()
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default()
        });
        let prefix = format!("specs/{key}-");
        let named: Vec<&String> = listed
            .iter()
            .filter(|l| **l == format!("specs/{key}") || l.starts_with(&prefix))
            .collect();
        let [spec] = named[..] else {
            return None;
        };
        spec.strip_prefix("specs/").map(str::to_owned)
    }

    // Reads every one of `keys` not yet read, together.
    // A slice, not a generic iterator: each caller's own instantiation of the loop's closure was a line no test reached (repair r214).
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
        // 472 T08: the files read in two `git cat-file --batch` calls - the index and both tails, then the parts it names - where a
        // `git show` a file cost 130 starts a `make builder-done` for 461's 127 parts (0.57-0.80 s of its keep:next, observed
        // 2026-12-01, method: a git shim on PATH counting calls, and a timed copy of policy::ranked against the clone, load average 32)
        let firsts: Vec<String> = specs
            .iter()
            .flat_map(|(_, s)| [super::archive::INDEX, OPEN, DONE].map(|r| format!("{s}/{r}")))
            .collect();
        let first = blobs(&self.dir, &self.rev, "specs", &firsts);
        let parts: Vec<String> = specs
            .iter()
            .flat_map(|(_, s)| {
                let read = |rel: &str| first.get(&format!("{s}/{rel}")).cloned().flatten();
                // the open tasks' rolled-over parts (477 T330) read in the same second call
                let open = super::archive::tasks_parts::listed(&read(OPEN).unwrap_or_default());
                super::archive::part_paths(&read, DONE)
                    .into_iter()
                    .chain(open)
                    .map(move |p| format!("{s}/{p}"))
                    .collect::<Vec<_>>()
            })
            .collect();
        let more = blobs(&self.dir, &self.rev, "specs", &parts);
        for (key, s) in specs {
            let read = |rel: &str| {
                let at = format!("{s}/{rel}");
                first.get(&at).or_else(|| more.get(&at)).cloned().flatten()
            };
            let done = super::archive::text(&read, DONE);
            let open = super::archive::tasks_parts::full_with(&read);
            self.texts.insert(key, joined(&open, &done));
        }
    }
}

// The files `rels` of `spec` (a directory path in the repository) as `rev` holds them, read by ONE `git cat-file --batch` under
// `dir`: each `None` where the rev lacks it, every one `None` where git cannot be run or its output is cut short.
pub fn blobs(
    dir: &Path,
    rev: &str,
    spec: &str,
    rels: &[impl AsRef<str>],
) -> std::collections::HashMap<String, Option<String>> {
    use std::fmt::Write as _;
    use std::io::Write as _;
    let mut out: std::collections::HashMap<String, Option<String>> =
        rels.iter().map(|r| (r.as_ref().to_owned(), None)).collect();
    if rels.is_empty() {
        return out;
    }
    let ask = rels.iter().fold(String::new(), |mut ask, r| {
        let _ = writeln!(ask, "{rev}:{spec}/{}", r.as_ref());
        ask
    });
    let mut cmd = std::process::Command::new("git");
    cmd.arg("-C")
        .arg(dir)
        .args(["cat-file", "--batch"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null());
    // git that cannot be started or waited on reads as an empty reply: every file `None`
    let stdout = l7r_base::spawn::spawn(&mut cmd)
        .ok()
        .and_then(|mut child| {
            // written from its own thread: a reply larger than the pipe would otherwise stop git while the asks are still being written
            let writer = child.stdin.take().map(|mut stdin| {
                std::thread::spawn(move || {
                    let _ = stdin.write_all(ask.as_bytes());
                })
            });
            let done = child.wait_with_output().ok();
            let _ = writer.map(std::thread::JoinHandle::join);
            done
        })
        .map(|done| done.stdout)
        .unwrap_or_default();
    parse_batch(&mut out, rels, &stdout);
    out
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
        let head = String::from_utf8_lossy(&rest[..end]).into_owned();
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
            out.insert(
                rel.as_ref().to_owned(),
                Some(String::from_utf8_lossy(body).into_owned()),
            );
        }
        rest = rest.get(size + 1..).unwrap_or_default();
    }
}

// GUARD_EDIT_OK: feature 477 T450 - the ticked ids of a text, read once, so an open box beside its archived tick is no owed tick
// EVERY ID `text` HOLDS TICKED (`- [x] T402 ...`, column 0), once: [`archived`] for a whole set of ids at one pass (477 T450). WHY:
// a merge on 2026-12-12 (e95bfb4d15) put 477 T402's open box back beside its archived tick, and the lane read the open box as a tick
// owed, refused every step for want of the plan section the archive held.
#[must_use]
pub fn ticked_ids(text: &str) -> std::collections::BTreeSet<String> {
    text.lines()
        .filter(|l| l.starts_with("- [x] ") || l.starts_with("- [X] "))
        .filter_map(|l| TICKED.captures(l).ok().flatten().map(|c| c[1].to_owned()))
        .collect()
}

// Does the archived text hold `task` ticked?
#[must_use]
pub fn archived(done: &str, task: &str) -> bool {
    // only a line opening `- [x] <task>` or `- [X] <task>` can match, so the regex reads those alone (470 T95): asked a hand-in over
    // a feature's whole task text, its run on every line was 1.3 s of `make lane`'s 4.2 s at 1,044 hand-ins (2026-12-04)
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

// A task's place in task order: its number, then its letter; a block with no id after every one that has.
fn order(block: &str) -> (u128, String) {
    TICKED
        .captures(block.lines().next().unwrap_or(""))
        .ok()
        .flatten()
        .map_or((u128::MAX, String::new()), |c| {
            (c[2].parse().unwrap_or(u128::MAX), c[3].to_owned())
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
fn block_end(lines: &[&str], at: usize) -> usize {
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

// The ticked blocks of `open` that may move, as (first line, end) line ranges.
fn movable(lines: &[&str]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if TICKED.is_match(lines[i]).unwrap_or(false) {
            let end = block_end(lines, i);
            if !lines[i + 1..end].iter().any(|l| l.contains("- [ ]")) {
                out.push((i, end));
            }
            i = end;
        } else {
            i += 1;
        }
    }
    out
}

// The blocks of an archive: from each column-0 box to the next, their trailing blank lines dropped; and the header above the first.
fn split_done(done: &str) -> (String, Vec<String>) {
    let mut head = String::new();
    let mut blocks: Vec<String> = Vec::new();
    for line in done.split_inclusive('\n') {
        if ANY_BOX.is_match(line).unwrap_or(false) {
            blocks.push(String::new());
        }
        match blocks.last_mut() {
            Some(b) => b.push_str(line),
            None => head.push_str(line),
        }
    }
    for b in &mut blocks {
        let kept = b.trim_end().len();
        b.truncate(kept);
        b.push('\n');
    }
    (head, blocks)
}

// tasks.md with the pointer line under its title (or at its top), once.
fn with_pointer(text: &str) -> String {
    if text.lines().any(|l| l == POINTER) {
        return text.to_owned();
    }
    let mut lines: Vec<&str> = text.split_inclusive('\n').collect();
    let at = match lines.iter().position(|l| l.starts_with("# ")) {
        Some(h) if lines.get(h + 1).is_some_and(|l| blank(l)) => h + 2,
        Some(h) => {
            lines.insert(h + 1, "\n");
            h + 2
        }
        None => 0,
    };
    let line = format!("{POINTER}\n");
    lines.insert(at, "\n");
    lines.insert(at, &line);
    lines.concat()
}

// What moves: (tasks.md's new text, tasks-done.md's new text, the ids moved in task order), or None when no ticked task may move.
// `name` is the feature directory's name, for a new archive's header.
#[must_use]
pub fn archive_text(open: &str, done: &str, name: &str) -> Option<(String, String, Vec<String>)> {
    let lines: Vec<&str> = open.split_inclusive('\n').collect();
    let moving = movable(&lines);
    if moving.is_empty() {
        return None;
    }
    let mut kept = String::new();
    let mut moved: Vec<String> = Vec::new();
    let mut next = 0;
    for &(start, end) in &moving {
        kept.extend(lines[next..start].iter().copied());
        let mut block = lines[start..end].concat();
        if !block.ends_with('\n') {
            block.push('\n');
        }
        moved.push(block);
        next = end;
        // the blank line that separated the block from what came before goes with it where a blank line follows too
        if kept.ends_with("\n\n") || kept.is_empty() {
            while lines.get(next).is_some_and(|l| blank(l)) {
                next += 1;
            }
        }
    }
    kept.extend(lines[next..].iter().copied());
    let (mut head, mut blocks) = split_done(done);
    if head.trim().is_empty() {
        head = format!("# {name} - the ticked tasks, archived by `make tick` (feature 449 T142; the open ones are in tasks.md)\n\n");
    }
    let mut ids: Vec<&String> = moved.iter().collect();
    ids.sort_by_key(|b| order(b));
    let ids: Vec<String> = ids
        .into_iter()
        .filter_map(|b| TICKED.captures(b).ok().flatten().map(|c| c[1].to_owned()))
        .collect();
    blocks.extend(moved);
    // a stable sort: an id archived twice keeps both blocks, in the order they came, for the spec lint's check 7 to name
    blocks.sort_by_key(|b| order(b));
    Some((
        with_pointer(&kept),
        format!("{head}{}", blocks.concat()),
        ids,
    ))
}

// Move every ticked task of `d` that may move from tasks.md to tasks-done.md ([`archive_text`]); the ids moved, none when tasks.md is
// absent or nothing may move. The archive is written first: a failure between the two writes leaves a task in both files, which the
// spec lint's duplicate check names, never in neither.
//
// # Errors
// A file that cannot be read or written.
pub fn archive(d: &Path) -> Result<Vec<String>, String> {
    let path = d.join(OPEN);
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let name = super::py_name(d);
    // the flat tail alone: a split feature's parts are folded, never rewritten (451 T537)
    let mut done = text_if_file(&d.join(DONE))?;
    // GUARD_EDIT_OK: 477 T330 the ticked tasks archived from each file the open tasks stand in, tasks.md and its rolled-over parts
    let (mut opens, mut ids) = (Vec::new(), Vec::new());
    // the parts first, the oldest tasks, then tasks.md: the ids in the order the whole open text holds them
    let mut files = super::archive::tasks_parts::files(d);
    files.rotate_left(1);
    for file in files {
        if let Some((open, now, moved)) = archive_text(&read_text(&file)?, &done, &name) {
            done = now;
            ids.extend(moved);
            // the pointer line is tasks.md's alone: a part keeps its opening line first
            let open = match open.strip_prefix(&format!("{POINTER}\n\n")) {
                Some(rest) if file != d.join(OPEN) => rest.to_owned(),
                _ => open,
            };
            opens.push((file, open));
        }
    }
    if opens.is_empty() {
        return Ok(Vec::new());
    }
    let write =
        |p: &Path, t: &str| std::fs::write(p, t).map_err(|e| format!("{}: {e}", p.display()));
    write(&d.join(DONE), &done)?;
    for (file, open) in &opens {
        write(file, open)?;
    }
    super::archive::tasks_parts::tidy(d)?;
    Ok(ids)
}

#[cfg(test)]
mod tests;
