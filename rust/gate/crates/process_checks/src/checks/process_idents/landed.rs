// How many tasks have landed on `develop`, read from the boxes of the task files. A task has landed where:
// - its open box (`- [ ] T<n> `) left its feature's `tasks.md`, or a part of it, in a commit that added no open box of that id back; and
// - a ticked box of that id (`- [x] T<n> `, not marked `Withdrawn`) was added under the same feature by any commit read, whether the
//   box was ticked in place or moved to an archive part.
// A task that is a file of its own ticks by its file's move to `tasks/closed/`, and a standalone task by its file's to
// `specs/closed/standalone-tasks/`, which is read as its line's (`task_diff::as_lines`).
// A later commit that adds the open box back, as when a landing is taken out again, takes the landing out of the count. Each
// `(feature, task)` counts once.
//
// The boxes are read and not the subjects of the commits that tick them, because a box can be ticked in several ways, by a hand-in
// or by `make tick` for example, each with a commit subject of its own. A reader of one subject misses most landings, so that a
// trigger which waits for a number of them never comes due. The change of the box is the one thing they all write.
//
// Only the task files are read: a diff of all of `specs/` takes over five times as long. A run reads from a trigger's day (`--since`):
// main's whole history takes half a minute.
//
// `measure_where`'s `shared/ticked.rs` reads the same boxes on the first parents of `develop` and HEAD, for the task time report.

use std::collections::BTreeSet;

use l7r_records::features::task_diff::{as_lines, list_of, STANDALONE_FILES};

// A task's key: its feature's directory name and its id.
type Key = (String, String);

// The marker of a commit's line in the log read here, its committer day after it.
const MARK: &str = "@@commit ";

// The task files of every feature in either layout (`l7r_records::features::lookup`: `specs/open/features/<feature>/`, and
// `specs/open/features/<folder>/features/<feature>/`), a `*` for each level: a `**` keeps git from pruning the walk by directory, which took more
// than a third longer over the same output. The spec root is cut from each: the move of `specs/` writes such a pattern for the new layout
// alone (`numbered.rs`), and the history these read has both.
const PATHS: [&str; 10] = [
    concat!(":(glob)specs", "/*/tasks.md"),
    concat!(":(glob)specs", "/*/tasks/*"),
    concat!(":(glob)specs", "/*/tasks/closed/*"),
    concat!(":(glob)specs", "/*/tasks-done.md"),
    concat!(":(glob)specs", "/*/archive/tasks-done/*"),
    concat!(":(glob)specs", "/*/features/*/tasks.md"),
    concat!(":(glob)specs", "/*/features/*/tasks/*"),
    concat!(":(glob)specs", "/*/features/*/tasks/closed/*"),
    concat!(":(glob)specs", "/*/features/*/tasks-done.md"),
    concat!(":(glob)specs", "/*/features/*/archive/tasks-done/*"),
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
    // git reads a year past 2100 as no date and lists everything, so such a day is left to `landed`'s own filter
    if let Some(day) = since.filter(|d| d.get(..4).is_some_and(|y| y < "2100")) {
        out.push(format!("--since={day}T00:00:00"));
    }
    out.push("--".to_owned());
    out.extend(PATHS.map(str::to_owned));
    out.extend(STANDALONE_FILES.map(str::to_owned));
    out
}

// The id of a box line `line` opening with `boxed` (`- [ ] ` or `- [x] `): `T<n>` or `S<n>`, followed by a space or the line's end.
fn id_of<'a>(line: &'a str, boxed: &str) -> Option<&'a str> {
    let id = line.strip_prefix(boxed)?.split(' ').next()?;
    l7r_text::py_text::is_task(id).then_some(id)
}

// The feature directory of a path inside a feature, in either layout, or the standalone tasks' home of their list, and whether it is its `tasks.md` or a part of it.
fn feature_of(path: &str) -> Option<(String, bool)> {
    let (feature, file) = list_of(path)?;
    let tasks = file == "tasks.md" || l7r_records::features::archive::tasks_parts::is_part(path);
    Some((feature, tasks))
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
    for line in as_lines(log).lines() {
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

// PROCESS: DECISION_REMEASURED_AT_TRIGGER.landing_is_a_ticked_box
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
        assert_eq!(
            read("specs/open/features/499-x/tasks.md"),
            Some((true, true))
        );
        assert_eq!(
            read("specs/open/features/499-x/plan.md"),
            Some((true, false))
        );
        assert_eq!(read("specs/open/features/499-x/"), None);
    }
}
