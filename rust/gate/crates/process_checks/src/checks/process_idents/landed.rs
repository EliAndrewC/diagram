// THE LANDINGS READER (490 T14, moved from 485 T160): a task has landed on `origin/main` where its box was ticked there - its open
// box (`- [ ] T<n> `) left its feature's `tasks.md` (or a part of it) in a commit that added no open box of that id back, and a
// ticked box of that id (`- [x] T<n> `, no `Withdrawn`) was added under the same feature by any commit read, the tick's move to an
// archive part as much as the tick in place. A later commit that adds the open box back (an eject's revert) takes the landing
// out again; each `(feature, task)` counts once.
//
// Read from the boxes, never the tick commits' subjects: 479 T05's reader counted only `<feature>: T.. ticked (make land)`, and
// since 2026-12-08 a box ticks on its way to develop under other subjects - `<feature> T<n> ticked (promoted onto develop,
// check-<n>)` to 2026-12-14, the hand-in's own commit since - so `git log 99c23064bb..origin/main` on 2026-12-16 held 22 make-land
// subjects against 207 promotion ones, and REVIEWER_CALIBRATION's 100-landings trigger was never owed (485 T138). The box diff is
// the one record every road writes; `make tick`'s own subjects, 33 since 2026-12-15, were the only tick subjects left on main by
// 2026-12-21 (`git log --since=2026-12-15 origin/main`), the hand-ins' boxes uncounted by any subject reader.
//
// Its cost (2026-12-21, this tree, wall): the diff of the task files alone over `99c23064bb..origin/main` 2.1 s and 9.9 MB, against
// 11.8 s and 62 MB over `specs/` whole; over main's whole history 31 s, so a run reads from a trigger's day (`--since`).
// Mirrors `measure_time`'s `task_time/ticked.rs` (461 T245), which reads develop's first parent for the task time report.

use std::collections::BTreeSet;

// A task's key: its feature's directory name and its id.
type Key = (String, String);

// The marker of a commit's line in the log read here, its committer day after it.
const MARK: &str = "@@commit ";

// The task files of every feature in either layout (`l7r_records::features::lookup`: `specs/<feature>/`, and
// `specs/<folder>/features/<feature>/`), one level a `*`: a `**` keeps git from pruning the walk by directory, 5.1 s against 3.7 s
// over `origin/main` from 2026-12-09, the same 8,559,035 bytes (2026-12-21, wall).
const PATHS: [&str; 8] = [
    ":(glob)specs/*/tasks.md",
    ":(glob)specs/*/tasks/*",
    ":(glob)specs/*/tasks-done.md",
    ":(glob)specs/*/archive/tasks-done/*",
    ":(glob)specs/*/features/*/tasks.md",
    ":(glob)specs/*/features/*/tasks/*",
    ":(glob)specs/*/features/*/tasks-done.md",
    ":(glob)specs/*/features/*/archive/tasks-done/*",
];

// `git log`'s arguments for the box diff of `range`, from the day `since` where one is given.
#[must_use]
pub fn args(range: &str, since: Option<&str>) -> Vec<String> {
    let mut out: Vec<String> = [
        "log",
        range,
        "-p",
        "-U0",
        "--no-color",
        "--no-renames",
        "--format=@@commit %cs",
    ]
    .map(str::to_owned)
    .to_vec();
    // git reads a year past 2100 as no date and lists everything: such a day is left to the per-commit filter alone
    if let Some(day) = since.filter(|d| d.get(..4).is_some_and(|y| y < "2100")) {
        out.push(format!("--since={day}T00:00:00"));
    }
    out.push("--".to_owned());
    out.extend(PATHS.map(str::to_owned));
    out
}

// The id of a box line `line` opening with `boxed` (`- [ ] ` or `- [x] `): `T<n>`, followed by a space or the line's end.
fn id_of<'a>(line: &'a str, boxed: &str) -> Option<&'a str> {
    let id = line.strip_prefix(boxed)?.split(' ').next()?;
    (id.len() > 1 && id.starts_with('T') && id[1..].chars().all(|c| c.is_ascii_digit()))
        .then_some(id)
}

// The feature directory of a path inside a feature, in either layout, and whether it is its `tasks.md` or a part of it.
fn feature_of(path: &str) -> Option<(String, bool)> {
    let read = l7r_records::features::lookup::read(path)?;
    match read.unit {
        l7r_records::features::lookup::Unit::Feature(f) if !read.file.is_empty() => Some((
            f.to_owned(),
            read.file == "tasks.md" || l7r_records::features::archive::tasks_parts::is_part(path),
        )),
        _ => None,
    }
}

// One commit's boxes: its day, the open boxes that left a tasks file and were not added back, the open boxes it added that did not
// also leave, and the ticked boxes it added.
#[derive(Default)]
struct Commit {
    day: String,
    left: BTreeSet<Key>,
    opened: BTreeSet<Key>,
    ticked: BTreeSet<Key>,
}

impl Commit {
    fn read(&mut self, file: Option<&(String, bool)>, line: &str) {
        let Some((feature, tasks)) = file else {
            return;
        };
        let key = |id: &str| (feature.clone(), id.to_owned());
        if let Some(id) = line.strip_prefix('-').and_then(|l| id_of(l, "- [ ] ")) {
            if *tasks {
                self.left.insert(key(id));
            }
        } else if let Some(body) = line.strip_prefix('+') {
            if let Some(id) = id_of(body, "- [ ] ") {
                self.opened.insert(key(id));
            } else if let Some(id) = id_of(body, "- [x] ").filter(|_| !body.contains("Withdrawn")) {
                self.ticked.insert(key(id));
            }
        }
    }

    // An amendment that rewrites an open line both removes and adds it: neither a landing nor a reopening.
    fn settle(mut self) -> Self {
        let both: BTreeSet<Key> = self.left.intersection(&self.opened).cloned().collect();
        self.left.retain(|k| !both.contains(k));
        self.opened.retain(|k| !both.contains(k));
        self
    }
}

// The commits of a log `args` printed, newest first as git prints them.
fn commits(log: &str) -> Vec<Commit> {
    let mut out = Vec::new();
    let mut now: Option<Commit> = None;
    let mut file: Option<(String, bool)> = None;
    for line in log.lines() {
        if let Some(day) = line.strip_prefix(MARK) {
            out.extend(now.take().map(Commit::settle));
            now = Some(Commit {
                day: day.trim().to_owned(),
                ..Commit::default()
            });
            file = None;
        } else if let Some(paths) = line.strip_prefix("diff --git ") {
            // `diff --git a/<path> b/<path>` (no renames read); its `---`/`+++` header lines are no box
            file = feature_of(paths.rsplit(" b/").next().unwrap_or_default());
        } else if let Some(c) = now.as_mut() {
            c.read(file.as_ref(), line);
        }
    }
    out.extend(now.map(Commit::settle));
    out
}

// The tasks a log `args` printed landed, read from the day `since` where one is given.
#[must_use]
pub fn landed(log: &str, since: Option<&str>) -> usize {
    let (mut landed, mut ticked) = (BTreeSet::new(), BTreeSet::new());
    let kept = |c: &Commit| since.is_none_or(|d| c.day.as_str() >= d);
    for c in commits(log).into_iter().rev().filter(kept) {
        ticked.extend(c.ticked);
        for k in c.opened {
            landed.remove(&k);
        }
        landed.extend(c.left);
    }
    landed.intersection(&ticked).count()
}

#[cfg(test)]
mod tests {
    // A feature's directory alone names no file inside it, so no feature is read from it.
    #[test]
    fn a_feature_s_directory_alone_is_no_file_of_it() {
        let read = |p: &str| super::feature_of(p).map(|(f, tasks)| (f.ends_with("499-x"), tasks));
        assert_eq!(read("specs/499-x/tasks.md"), Some((true, true)));
        assert_eq!(read("specs/499-x/plan.md"), Some((true, false)));
        assert_eq!(read("specs/499-x/"), None);
    }
}
