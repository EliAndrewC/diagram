// A CHANGE OF COMMENTS COMPILES NOTHING IN A BUILDER'S TREE. Cargo judges a crate by its files' times, so a comment written in a file
// of `l7r_base` compiles that crate and every crate built on it, to the same programs. So a run of the tests that begins in a builder's
// tree first gives each Rust file whose code is what the last run found (`code::compiled`: comments and white space left out) the time
// it had then, and cargo finds the crate as it was.
//
// WHY THE OLD TIME IS TRUE. The record says of each file "this code stood here at this time", read as a run ends. Any build made before
// that read the same code or is older than the time, and so is built again whatever this does. A build the record knows nothing of
// (a launcher's, a run that was killed) may have read other code since: where the build directory holds a unit begun after the record
// closed, or a cargo is at work, no file is given a time, and the run ends with a new record. That costs one compile, never a program
// its sources do not make.
//
// WHAT STILL COMPILES: a doc comment, which a macro can read; a file that asks for its own line (`line!()`); a file that another
// compiles in as text; and any file under a check that reads lines from what was compiled, the coverage run and the lint. Those begin
// by giving each file that stands at an old time under other text a new one, as `FRESH=1` does. A panic in such a file names the line of the last
// compile, so a red run says which files those are.
//
// EVERY OTHER TREE GIVES AN OLD TIME TO THE SAME BYTES ALONE (S1277), a comment's change compiling there as ever: promotion takes its tree
// from one batch to `origin/main` and on to the next, and git writes each file on the way, so a file that comes back as it was built has
// a new time and compiles every crate above it. The files compiled in as text are among them, which the same bytes cannot
// mislead. Whose a tree is, `builder_pool::read` says.
//
// A LAUNCHER'S STAMP written since the record says its kept program matches sources no newer than it (`scripts/hooks/lib/tool-source.sh`).
// A file given an older time would be believed to match, so those stamps go first, and the launcher compares again.
//
// A FILE PUT BACK WITH THE TIME IT WAS SAVED AT (`tar`, `cp -p`, `mv`) IS GIVEN A NEW ONE (S1874). It stands under a time from before the
// last build, so cargo would take the crate as built and test the text that is gone; and the record, written as that run closed, would
// then vouch for the text no build had read, against a touch and a fresh run alike. So before anything is built, in every tree, a file
// that is not the one the record knows and whose time is no time of its writing (`set_back`) is made new.
// PROCESS: BUILDER_TREES_FROM_POOL.comments_compile_nothing, BUILDER_TREES_FROM_POOL.same_bytes_keep_time, BUILDER_TREES_FROM_POOL.put_back_file_compiled

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs::{metadata, read_dir, read_to_string, File};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use l7r_os::os_lock::{asked, LOCK_NB, LOCK_SH};
use l7r_text::{builder_pool, given_times, layout};

use super::super::{phase, rust_sources, World};
use super::code::compiled;
use super::sources::holds;
use super::{content_ids, content_ids_over, indexed};
use crate::Reply;

// The record, in the tree's own git directory.
pub(in crate::rustc) const RECORD: &str = "compiled-code";
// What the record writes for a thing it does not say.
const UNSAID: &str = "-";
// Directories of a build directory that hold no mark of when a unit was begun: not walked.
const MADE: [&str; 5] = ["deps", "incremental", "build", "examples", "l7r-alone"];
// How far below the build directory a profile stands at the most: `cover-joined/target/debug`.
// PROCESS: NONE
const DEEP: usize = 3;
// How long after its writing a file's time may be set, or its name given, and still be the time it was written: an editor writes a file
// beside the old one and renames it. No build ends and a file comes back within it.
// PROCESS: GUESS
const WRITING: Duration = Duration::from_secs(1);
// How many files a red run names before it counts the rest.
// PROCESS: GUESS
const NAMED: usize = 5;

// How a command takes a file whose comments alone changed.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(in crate::rustc) enum Takes {
    // By its code: the old time does.
    Code,
    // By its whole text, whose lines it reads.
    Text,
}

// How `cmd` takes a file; none for the format, which compiles nothing.
pub(in crate::rustc) fn takes(cmd: &str, fresh: bool) -> Option<Takes> {
    match cmd {
        "format" => None,
        "test" | "test-times" | "test-counters" | "test-no-counters" | "check" | "hamlet"
            if !fresh =>
        {
            Some(Takes::Code)
        }
        _ => Some(Takes::Text),
    }
}

// One file as a run left it: its time, git's id of its text, and what the text gives the compiler ([`compiled`]) where git holds no copy
// of it. Git's index knows the ids, so a record reads no file but the few with an edit; git gives the old text of a file that moves.
struct Seen {
    at: SystemTime,
    id: String,
    code: Option<String>,
}

// By what a file may have its old time back.
#[derive(Clone, Copy, PartialEq)]
enum Whose {
    // A builder's: a Rust file, by its code.
    Builder,
    // Any other: whatever its crates are made of, by its bytes.
    Other,
}

// What the last run found of a tree's files, and when it closed: never, where a cargo was at work as it did.
#[derive(Default)]
struct Record {
    // Whether a run wrote one here.
    kept: bool,
    closed: Option<SystemTime>,
    files: BTreeMap<String, Seen>,
}

pub(in crate::rustc) fn time(path: &Path) -> Option<SystemTime> {
    metadata(path).and_then(|m| m.modified()).ok()
}

// `<seconds> <nanoseconds>`, and read again.
fn said(at: SystemTime) -> String {
    let d = at.duration_since(UNIX_EPOCH).unwrap_or_default();
    format!("{} {}", d.as_secs(), d.subsec_nanos())
}

fn read(secs: &str, nanos: &str) -> Option<SystemTime> {
    Some(UNIX_EPOCH + Duration::new(secs.parse().ok()?, nanos.parse().ok()?))
}

impl Record {
    fn of(file: &Path) -> Self {
        let text = read_to_string(file).unwrap_or_default();
        let mut lines = text.lines();
        let closed = lines.next().and_then(|l| l.split_once(' '));
        let entry = |line: &str| {
            let mut w = line.splitn(5, ' ');
            let at = read(w.next()?, w.next()?)?;
            let id = w.next()?.to_owned();
            let code = Some(w.next()?.to_owned()).filter(|c| c != UNSAID);
            Some((w.next()?.to_owned(), Seen { at, id, code }))
        };
        Self {
            kept: !text.is_empty(),
            closed: closed.and_then(|(s, n)| read(s, n)),
            files: lines.filter_map(entry).collect(),
        }
    }

    // The files of `root` as they stand once a run in it has ended, written to `file`. What is known of a file whose time is the same is
    // kept, whatever its comments say by now: that is the text its builds read. A file written while this read it, or since it began,
    // is left out, and so compiles; one put back meanwhile is named with nothing known of it.
    //
    // WHERE NO UNIT WAS BEGUN SINCE THE RECORD CLOSED it is left as it is: it tells of the last builds, and they are still the last. A file
    // edited since stands in it as they read it, and one it does not know is compiled. Writing it asks git for the whole tree.
    // PROCESS: GATE_PREFLIGHT_FIRST.builder_checks_cheap_first
    fn close(&self, root: &Path, target: &Path, file: &Path) -> Option<()> {
        if self.closed.is_some_and(|c| !built_since(target, c)) {
            return Some(());
        }
        let new = file.with_extension(format!("new-{}", std::process::id()));
        // the file system's own clock, which the units' times are read by
        std::fs::write(&new, "").ok()?;
        let closed = time(&new)?;
        let open = built_since(target, closed);
        let mut text = if open {
            UNSAID.to_owned()
        } else {
            said(closed)
        };
        text.push('\n');
        let held = indexed(root);
        let ids = content_ids_over(root, held.clone());
        let mut before = sources(root);
        let named = Texts::of(root, &before).named;
        before.extend(beside(root, &ids, &named));
        for (path, at) in before {
            let known = self.files.get(&path).filter(|s| s.at == at);
            if known.is_none() && self.kept && set_back(&root.join(&path), at) {
                // no file stands at this time, nor has one this id: the next run finds it moved, and its text not the one known
                let _ = writeln!(text, "0 0  {UNSAID} {path}");
                continue;
            }
            // a file git does not list has no id, and its code is read
            let id = known.map(|s| &s.id).or_else(|| ids.get(&path));
            let code = match known {
                Some(seen) => seen.code.clone(),
                None if id.is_some() && held.get(&path) == id => None,
                None => read_to_string(root.join(&path)).ok().map(|t| compiled(&t)),
            };
            let id = id.map_or("", String::as_str);
            if at < closed && time(&root.join(&path)) == Some(at) {
                let code = code.as_deref().unwrap_or(UNSAID);
                let _ = writeln!(text, "{} {id} {code} {path}", said(at));
            }
        }
        std::fs::write(&new, text).ok()?;
        std::fs::rename(&new, file).ok()
    }

    // The files that stand at their recorded time under another text than stood there then.
    fn old(&self, root: &Path) -> Vec<String> {
        let ids = content_ids(root);
        let other = |(path, seen): (&String, &Seen)| {
            let moved = *ids.get(path)? != seen.id;
            (moved && time(&root.join(path))? == seen.at).then(|| path.clone())
        };
        self.files.iter().filter_map(other).collect()
    }

    // What each of `paths` gave the compiler then.
    fn codes(&self, root: &Path, paths: &[String]) -> BTreeMap<String, String> {
        let mut known = BTreeMap::new();
        let mut asked = Vec::new();
        for path in paths {
            match &self.files[path].code {
                Some(code) => drop(known.insert(path.clone(), code.clone())),
                None => asked.push(path),
            }
        }
        let ids: Vec<&str> = asked.iter().map(|p| self.files[*p].id.as_str()).collect();
        for (path, text) in asked.into_iter().zip(blobs(root, &ids)) {
            known.extend(text.map(|t| (path.clone(), compiled(&t))));
        }
        known
    }
}

// The texts of the blobs `ids`, in turn, from one git; none for one it does not hold.
fn blobs(root: &Path, ids: &[&str]) -> Vec<Option<String>> {
    let mut git = Command::new("git");
    git.arg("-C").arg(root).args(["cat-file", "--batch"]);
    let done = l7r_os::spawn::fed(&mut git, ids.join("\n") + "\n");
    let out = done.map(|o| o.stdout).unwrap_or_default();
    let mut rest = out.as_slice();
    let mut next = || {
        let end = rest.iter().position(|&b| b == b'\n')?;
        let head = String::from_utf8_lossy(&rest[..end]).into_owned();
        rest = &rest[end + 1..];
        // `<id> blob <bytes>`, or `<id> missing` with nothing after it
        let size: usize = head.rsplit(' ').next()?.parse().ok()?;
        let text = String::from_utf8(rest.get(..size)?.to_vec()).ok();
        rest = rest.get(size + 1..)?;
        text
    };
    ids.iter().map(|_| next()).collect()
}

// The tree's Rust files and their times, by their paths from its root.
fn sources(root: &Path) -> Vec<(String, SystemTime)> {
    let mut found = Vec::new();
    rust_sources(&root.join("rust"), &mut found);
    let named = |p: PathBuf| {
        let rel = p.strip_prefix(root).ok()?.to_str()?.to_owned();
        Some((rel, time(&p)?))
    };
    found.into_iter().filter_map(named).collect()
}

// The files that are no Rust source and that a crate may compile in, with their times: what git lists under `rust/`, and what a string
// of a compiling-in macro names outside it, as the Makefile.
fn beside(
    root: &Path,
    ids: &BTreeMap<String, String>,
    named: &BTreeSet<String>,
) -> Vec<(String, SystemTime)> {
    let rust = |p: &str| {
        Path::new(p)
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("rs"))
    };
    ids.keys()
        .filter(|p| !rust(p) && (p.starts_with("rust/") || named.contains(*p)))
        .filter_map(|p| Some((p.clone(), time(&root.join(p))?)))
        .collect()
}

// Whether a unit was begun under `target` since `since`, or a cargo is at work there.
fn built_since(target: &Path, since: SystemTime) -> bool {
    fn walk(dir: &Path, since: SystemTime, deep: usize) -> bool {
        let all = read_dir(dir).into_iter().flatten().flatten();
        all.into_iter().any(|e| {
            let (path, name) = (e.path(), e.file_name().to_string_lossy().into_owned());
            match name.as_str() {
                ".fingerprint" => {
                    read_dir(&path).into_iter().flatten().flatten().any(|u| {
                        time(&u.path().join("invoked.timestamp")).is_some_and(|t| t >= since)
                    })
                }
                // a lock that cannot be asked about is no sign of a cargo
                ".cargo-lock" => File::open(&path)
                    .is_ok_and(|f| asked(&f, LOCK_SH | LOCK_NB).is_ok_and(|got| !got)),
                n => deep < DEEP && !MADE.contains(&n) && walk(&path, since, deep + 1),
            }
        })
    }
    walk(target, since, 0)
}

pub(in crate::rustc) fn give(path: &Path, at: SystemTime) -> bool {
    let open = File::options().append(true).open(path);
    open.and_then(|f| f.set_modified(at)).is_ok()
}

// The launchers' stamps under `target` written since `since`, removed: whether none is left.
fn stamps_gone(target: &Path, since: SystemTime, deep: usize) -> bool {
    let all = read_dir(target).into_iter().flatten().flatten();
    all.into_iter().all(|e| {
        let (path, name) = (e.path(), e.file_name().to_string_lossy().into_owned());
        if path.is_dir() {
            let walked = deep < DEEP && name != ".fingerprint" && !MADE.contains(&name.as_str());
            return !walked || stamps_gone(&path, since, deep + 1);
        }
        let stamp = name.starts_with(".tools-") || name.starts_with(".suite.");
        !stamp || time(&path).is_some_and(|t| t < since) || std::fs::remove_file(&path).is_ok()
    })
}

// The files of `root` that hold again the very bytes the record knows, each given its time of then.
fn put_back_same(root: &Path, target: &Path, record: &Record) {
    let Some(closed) = record.closed else { return };
    let moved = |(path, seen): (&String, &Seen)| {
        let now = time(&root.join(path))?;
        (seen.at != now && !seen.id.is_empty()).then(|| path.clone())
    };
    let found: Vec<String> = record.files.iter().filter_map(moved).collect();
    if found.is_empty() || built_since(target, closed) || !stamps_gone(target, closed, 0) {
        return;
    }
    // read before git is asked, so that an edit made meanwhile is seen by one or the other
    let read = |p: &String| Some((p.clone(), read_to_string(root.join(p)).ok()?));
    let texts: Vec<(String, String)> = found.iter().filter_map(read).collect();
    let ids = content_ids(root);
    let mut given = Vec::new();
    for (path, text) in texts {
        let seen = &record.files[&path];
        if ids.get(&path) == Some(&seen.id) {
            given.extend(give_back(&root.join(&path), seen.at, &text));
        }
    }
    given_times::note(root, &given);
}

// The files of `root` that hold again the code the record knows, each given its time of then.
fn put_back(root: &Path, target: &Path, record: &Record) {
    let Some(closed) = record.closed else { return };
    let moved = |(path, now): (String, SystemTime)| {
        let seen = record.files.get(&path)?;
        (seen.at != now).then_some(path)
    };
    let mut found: Vec<String> = sources(root).into_iter().filter_map(moved).collect();
    if found.is_empty() || built_since(target, closed) || !stamps_gone(target, closed, 0) {
        return;
    }
    let texts = Texts::of(root, &sources(root));
    found.retain(|path| !texts.hold(path));
    let mut given = Vec::new();
    for (path, code) in record.codes(root, &found) {
        let file = root.join(&path);
        let text = read_to_string(&file).unwrap_or_default();
        if compiled(&text) == code {
            given.extend(give_back(&file, record.files[&path].at, &text));
        }
    }
    given_times::note(root, &given);
}

// Whether the file at `path` was given the time `at` well after `at`: the system's own time of the file's last change, which no command
// can set, says so.
fn set_back(path: &Path, at: SystemTime) -> bool {
    metadata(path).is_ok_and(|m| {
        let changed = Duration::new(
            m.ctime().unsigned_abs(),
            u32::try_from(m.ctime_nsec()).unwrap_or(0),
        );
        UNIX_EPOCH + changed >= at + WRITING
    })
}

// Each file of `root` that is not as `record` knows it, and stands at a time from before the last builds, made new. A file written since,
// at the time of its writing, is left: cargo sees it, and a build of it may stand.
fn renew(root: &Path, record: &Record) {
    if !record.kept {
        return;
    }
    let mut paths: BTreeSet<String> = record.files.keys().cloned().collect();
    paths.extend(sources(root).into_iter().map(|(path, _)| path));
    for path in paths {
        let file = root.join(&path);
        let old = time(&file).is_some_and(|at| {
            let known = record.files.get(&path).is_some_and(|s| s.at == at);
            !known && (record.closed.is_some_and(|c| at < c) || set_back(&file, at))
        });
        if old {
            give(&file, SystemTime::now());
        }
    }
}

// The file at `path`, just read as `text`, given its old time `at`. An edit made between the reading and the time would stand under an old
// one, so a file that holds another text by then is given a new time. The path of one that keeps the old.
pub(in crate::rustc) fn give_back(path: &Path, at: SystemTime, text: &str) -> Option<PathBuf> {
    if !give(path, at) {
        return None;
    }
    if read_to_string(path).ok().as_deref() == Some(text) {
        return Some(path.to_owned());
    }
    give(path, SystemTime::now());
    None
}

// The files that others of a tree compile in as text: by their paths; by the strings a path built at compile time is made of; and the
// texts of the files whose macro is handed a path with no string of its own, which name it elsewhere.
#[derive(Default)]
struct Texts {
    named: BTreeSet<String>,
    built: Vec<Vec<String>>,
    handed: Vec<String>,
}

impl Texts {
    // Those of `files`, the tree's Rust sources.
    fn of(root: &Path, files: &[(String, SystemTime)]) -> Self {
        let mut found = Self::default();
        let paths: Vec<String> = files.iter().map(|(path, _)| path.clone()).collect();
        for (by, holds) in holds(root, &paths) {
            found.named.extend(holds.named);
            let (handed, built): (Vec<_>, Vec<_>) =
                holds.built.into_iter().partition(Vec::is_empty);
            found.built.extend(built);
            if !handed.is_empty() {
                found.handed.extend(read_to_string(root.join(&by)));
            }
        }
        found
    }

    // Whether the file at `path` is held as text, or may be: every string a built path is made of, from its last step up on, is in it.
    fn hold(&self, path: &str) -> bool {
        let name = format!("{}\"", path.rsplit('/').next().unwrap_or(path));
        let part = |p: &String| path.contains(p.rsplit("./").next().unwrap_or(p));
        self.named.contains(path)
            || self.built.iter().any(|parts| parts.iter().all(part))
            || self.handed.iter().any(|t| t.contains(&name))
    }
}

// Whose the tree at `root` is; none where it is no git tree, which has no record.
fn whose(root: &Path) -> Option<Whose> {
    let common = layout::common_dir(root)?;
    let real = root.canonicalize().ok()?;
    let mut trees = builder_pool::read(&common).into_iter();
    let ours = trees.any(|t| t.tree == real || t.tree == root);
    Some(if ours { Whose::Builder } else { Whose::Other })
}

// `go`, a run of `cmd` in `world`, between the two looks its tree is given.
pub(in crate::rustc) fn around(world: &World, cmd: &str, go: &dyn Fn() -> Reply) -> Reply {
    let root: &Path = &world.root;
    let (Some(takes), Some(whose)) = (takes(cmd, world.no_reuse), whose(root)) else {
        return go();
    };
    let file = layout::own_git_dir(root).join(RECORD);
    let record = phase::stretch(world, "times-back", &[], || {
        let record = Record::of(&file);
        given(world, (whose, takes), &record);
        record
    });
    let mut reply = go();
    if reply.code != 0 && takes == Takes::Code && whose == Whose::Builder {
        reply.stderr.push_str(&lines_said(&record.old(root)));
    }
    phase::stretch(world, "times-kept", &[], || {
        let _ = record.close(root, &world.target, &file);
    });
    reply
}

// What a run does to its tree's files before it builds: the old times given back, or new ones given.
fn given(world: &World, (whose, takes): (Whose, Takes), record: &Record) {
    let root: &Path = &world.root;
    match (whose, takes) {
        (Whose::Builder, Takes::Code) => put_back(root, &world.target, record),
        (Whose::Builder, Takes::Text) => {
            for path in record.old(root) {
                give(&root.join(path), SystemTime::now());
            }
        }
        (Whose::Other, _) if world.no_reuse => {}
        (Whose::Other, _) => put_back_same(root, &world.target, record),
    }
    renew(root, record);
}

// What a red run says of the files `old`, compiled before a change of their comments.
pub(in crate::rustc) fn lines_said(old: &[String]) -> String {
    if old.is_empty() {
        return String::new();
    }
    let more = match old.len().saturating_sub(NAMED) {
        0 => String::new(),
        n => format!(" and {n} more"),
    };
    let named = old[..old.len().min(NAMED)].join(", ");
    format!("rust-checks: only comments or spacing changed in {named}{more}, so they were not compiled again: a line number given there may be off by that change (`make rust-test CRATE=<dir> FRESH=1 REASON=\"<why>\"` compiles them)\n")
}
