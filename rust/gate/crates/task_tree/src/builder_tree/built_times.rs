// A pool tree's sources keep the times their last build read them at, across the checkouts of a hand-in, a park and a handout. Git
// gives each file it writes a new time, though the file may come back to the very bytes it held, and cargo judges a crate by its files'
// times: one untouched file of a crate that most are built on, written again so, compiles them all.
//
// [`note`] writes down, before the first checkout, the commit whose content the tree's sources hold and the time of each. [`put_back`],
// after a checkout, gives a file its noted time where its content is that commit's again. The note stands across any number of
// checkouts, so a file that is another commit's at the park and the noted one's at the next handout has its time back there.
//
// AN OLD TIME IS SAFE ONLY WHERE NOTHING WAS BUILT SINCE THE NOTE. A build made meanwhile read the file at its other content, and the
// old time would hide the change from it: the wrong program, run as current. So a tree in whose build cache anything was
// written since the note, or is being built, has its note dropped and its files left new, which costs a compile and no more
// ([`Cache::built`]: a file it does not know counts as a build). The launchers' stamps say that the sources match a kept build until one
// is newer (`scripts/hooks/lib/tool-source.sh`); one written since the note would be believed over a file put back, so each such is
// removed first, and the next call compares again. A build given a target directory outside the tree's cache is not seen: none is given
// one between a hand-in and the next handout.
// PROCESS: BUILDER_TREES_FROM_POOL.built_times_kept

use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::fs::{metadata, read_to_string, remove_file, rename, write, File};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use karo_os::os_lock::{asked, LOCK_NB, LOCK_SH};
use karo_text::given_times;

use super::{git, tree_git_dir};

// The note, in the tree's own git directory.
const NOTE: &str = "built-times";
// The directories under a build cache that hold what cargo made and no mark of when: not walked.
const MADE: [&str; 6] = [
    "deps",
    "incremental",
    "build",
    "examples",
    "doc",
    "karo-alone",
];
// How far below the cache a build directory stands at the most: `cover-joined/target/debug`.
// PROCESS: NONE
const DEEP: usize = 3;

// A tree's build cache as it stands against a time.
#[derive(Default)]
struct Cache {
    // Something was built since, or is being built.
    built: bool,
    // The launchers' stamps written since.
    stamps: Vec<PathBuf>,
}

impl Cache {
    fn since(cache: &Path, since: SystemTime) -> Self {
        let mut found = Self::default();
        found.walk(cache, since, 0);
        found
    }

    fn walk(&mut self, dir: &Path, since: SystemTime, deep: usize) {
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let (path, name) = (e.path(), e.file_name().to_string_lossy().into_owned());
            if name == ".fingerprint" {
                self.built |= units(&path).any(|t| t >= since);
            } else if path.is_dir() {
                if deep < DEEP && !MADE.contains(&name.as_str()) {
                    self.walk(&path, since, deep + 1);
                }
            } else if name == ".cargo-lock" {
                self.built |= locked(&path);
            } else if time(&path).is_some_and(|t| t >= since) {
                if name.starts_with(".tools-") || name.starts_with(".suite.") {
                    self.stamps.push(path);
                } else {
                    self.built |= !idle(&name);
                }
            }
        }
    }
}

// A file of the cache written with nothing built: a lock, a turn, a log or a launcher's look at the clock.
fn idle(name: &str) -> bool {
    name == ".karo-turn"
        || name.starts_with(".store-look")
        || [".lock", ".log", ".looked"]
            .iter()
            .any(|end| name.ends_with(end))
}

// When cargo began each unit under `fingerprint`.
fn units(fingerprint: &Path) -> impl Iterator<Item = SystemTime> {
    let all = std::fs::read_dir(fingerprint)
        .into_iter()
        .flatten()
        .flatten();
    all.filter_map(|u| time(&u.path().join("invoked.timestamp")))
}

// Whether a cargo holds its build directory's `lock`.
fn locked(lock: &Path) -> bool {
    File::open(lock).is_ok_and(|f| asked(&f, LOCK_SH | LOCK_NB).is_ok_and(|got| !got))
}

fn time(path: &Path) -> Option<SystemTime> {
    metadata(path).and_then(|m| m.modified()).ok()
}

// A tree's note: the commit whose content its files held, when it was taken, and each file's time.
struct Note {
    commit: String,
    since: SystemTime,
    times: HashMap<String, SystemTime>,
}

// A time as the note writes it, seconds and nanoseconds.
fn said(at: SystemTime) -> Option<String> {
    let d = at.duration_since(UNIX_EPOCH).ok()?;
    Some(format!("{} {}", d.as_secs(), d.subsec_nanos()))
}

// `<seconds> <nanoseconds> <word>` read again.
fn read(line: &str) -> Option<(SystemTime, &str)> {
    let mut words = line.splitn(3, ' ');
    let (secs, nanos) = (words.next()?.parse().ok()?, words.next()?.parse().ok()?);
    Some((UNIX_EPOCH + Duration::new(secs, nanos), words.next()?))
}

fn noted(file: &Path) -> Option<Note> {
    let text = read_to_string(file).ok()?;
    let mut lines = text.lines().filter_map(read);
    let (since, commit) = lines.next()?;
    Some(Note {
        commit: commit.to_owned(),
        since,
        times: lines.map(|(t, p)| (p.to_owned(), t)).collect(),
    })
}

// The paths git lists in `tree`, or `None` where it could not say.
fn listed(tree: &Path, args: &[&str]) -> Option<Vec<String>> {
    let (code, out) = git(tree, args);
    let all = String::from_utf8_lossy(&out);
    (code == Some(0)).then(|| {
        all.split('\0')
            .filter(|p| !p.is_empty())
            .map(str::to_owned)
            .collect()
    })
}

// The sources of `tree` whose content is not `commit`'s.
fn other(tree: &Path, commit: &str) -> Option<HashSet<String>> {
    let diff = [
        "diff",
        "--no-renames",
        "--name-only",
        "-z",
        commit,
        "--",
        "rust",
    ];
    Some(listed(tree, &diff)?.into_iter().collect())
}

// The times of `tree`'s sources noted, their content `commit`'s but for a file that differs, which is left out. `cache` is the tree's
// build cache; a tree with none has nothing to keep. A note that still stands is the last build's own, and is kept.
pub fn note(tree: &Path, cache: &Path, commit: &str) {
    let Ok(dir) = tree_git_dir(tree) else { return };
    let file = dir.join(NOTE);
    if noted(&file).is_some_and(|n| !Cache::since(cache, n.since).built) {
        return;
    }
    let _ = remove_file(&file);
    if cache.is_dir() {
        let _ = taken(tree, cache, commit, &file);
    }
}

fn taken(tree: &Path, cache: &Path, commit: &str, file: &Path) -> Option<()> {
    let new = file.with_extension("new");
    // the file system's own clock, which the cache's times are read by; a build begun from here on is newer
    write(&new, "").ok()?;
    let since = time(&new)?;
    if Cache::since(cache, since).built {
        return None;
    }
    let (sha, other) = (git(tree, &["rev-parse", commit]).1, other(tree, commit)?);
    let mut text = format!("{} {}\n", said(since)?, super::text(&sha));
    for p in listed(tree, &["ls-files", "-z", "--", "rust"])? {
        if other.contains(&p) {
            continue;
        }
        if let Some(at) = time(&tree.join(&p)).and_then(said) {
            let _ = writeln!(text, "{at} {p}");
        }
    }
    write(&new, text).ok()?;
    rename(&new, file).ok()
}

// Each source of `tree` that holds its noted content again and has another time given the noted one: how many. None where no note
// stands, or something was built in `cache` since it.
pub fn put_back(tree: &Path, cache: &Path) -> usize {
    let Ok(dir) = tree_git_dir(tree) else {
        return 0;
    };
    let file = dir.join(NOTE);
    let Some(note) = noted(&file) else { return 0 };
    let found = Cache::since(cache, note.since);
    if found.built {
        let _ = remove_file(&file);
        return 0;
    }
    let moved = |(p, t): &(&String, &SystemTime)| time(&tree.join(p)).is_some_and(|now| now != **t);
    let moved: Vec<_> = note.times.iter().filter(moved).collect();
    if moved.is_empty() {
        return 0;
    }
    let Some(other) = other(tree, &note.commit) else {
        return 0;
    };
    // a stamp that cannot be removed would be believed: nothing is put back beside it
    if !found.stamps.iter().all(|s| remove_file(s).is_ok()) {
        return 0;
    }
    let again = moved.into_iter().filter(|(p, _)| !other.contains(*p));
    let given: Vec<PathBuf> = again
        .filter_map(|(p, t)| {
            let path = tree.join(p);
            let open = File::options().append(true).open(&path);
            open.and_then(|f| f.set_modified(*t)).ok().map(|()| path)
        })
        .collect();
    // git's index read again: by its old times each file given one back looks changed, and the handout's next `checkout -f` (`base.rs`)
    // would write it anew
    git(tree, &["update-index", "--refresh"]);
    given_times::note(tree, &given);
    given.len()
}
