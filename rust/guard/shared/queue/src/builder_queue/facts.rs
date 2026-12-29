// The facts a ranking is computed from: the logs and each feature's lists, read once a ranking.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::Path;

use serde_json::Value;

use super::Facts;
use karo_records::features::task_view;
use karo_text::py_text::is_task;

// A feature directory's key: the number its name opens with.
pub(super) fn key_of(dir: &Path) -> String {
    karo_text::names::key_of(&dir.file_name().unwrap_or_default().to_string_lossy())
}

// THE READS A WHOLE RANKING SHARES: the pool's log, the lane's log, the hand-ins, the done refs and each feature's files, read once a
// ranking. The logs run to megabytes and each file read at `staging` is a git start, so readers that read for themselves are slow.
pub struct Reads {
    // the logs as the pool-idle Stop's one reading parsed them ([`karo_lane::lane_wake::Reading::logs`]), shared
    pool: std::sync::Arc<karo_lane::lane_log::tail::Rows>,
    lane: std::sync::Arc<karo_lane::lane_log::tail::Rows>,
    all: Vec<karo_lane::lane_log::HandIn>,
    fix_ups: Vec<karo_lane::lane_log::HandIn>,
    // The done-ref names `<feature>-<task>` the hand-in refs stand for, done refs and task branches ([`karo_lane::task_refs::read`]); a
    // read that failed, none.
    pub refs: BTreeSet<String>,
    // Each spec file read ([`Reads::spec`]), by its path in the clone: a ranking asks for one feature's `tasks.md` and `plan.md`
    // several times, and each read at `staging` is a git start.
    texts: std::cell::RefCell<BTreeMap<std::path::PathBuf, String>>,
    // The git common directory.
    pub(super) common: std::path::PathBuf,
}

impl Reads {
    // The reads of `clone`, whose git common directory is `common`, over the one reading of the logs a command shares.
    #[must_use]
    pub fn of(clone: &Path, common: &Path) -> Self {
        Self::over(clone, &super::memo::reading(common))
    }

    // The reads of `clone` over `read`, the pool-idle Stop's one reading of the lane's and the pool's logs under its git common
    // directory: parsing both logs again beside it would double the Stop's work.
    #[must_use]
    pub fn over(clone: &Path, read: &karo_lane::lane_wake::Reading) -> Self {
        let (lane, pool) = read.logs();
        let all = read.hand_ins().to_vec();
        let refs = karo_lane::task_refs::read(clone)
            .unwrap_or_default()
            .into_iter()
            .map(|r| r.name)
            .collect();
        Self {
            lane,
            pool,
            all,
            fix_ups: read.done_lines().hand_ins(true),
            refs,
            texts: std::cell::RefCell::default(),
            common: read.common().to_path_buf(),
        }
    }

    // The lane's log, as read once a ranking.
    pub(super) fn lane(&self) -> &[Value] {
        &self.lane
    }

    // The pool's log, as read once a ranking.
    pub(super) fn pool(&self) -> &[Value] {
        &self.pool
    }

    // The pool's hand-ins, as the reading read them ([`karo_lane::lane_wake::Reading::hand_ins`]).
    pub(super) fn hand_ins(&self) -> &[karo_lane::lane_log::HandIn] {
        &self.all
    }

    // The pool's hand-ins and fix-ups ([`karo_lane::lane_log::hand_ins_and_fix_ups`]) from the reading's fold of the pool's done
    // lines ([`karo_lane::lane_wake::Reading::done_lines`]), for the owed tick.
    pub(super) fn fix_ups(&self) -> Vec<karo_lane::lane_log::HandIn> {
        self.fix_ups.clone()
    }

    // The features the pool's hand-ins name, by key: those `policy::on_main::read` asks the open boxes of.
    pub(super) fn hand_in_keys(&self) -> BTreeSet<&str> {
        self.all.iter().map(|h| h.feature.as_str()).collect()
    }

    // Every spec file this ranking read, by its path in the clone: kept on the ranking so `policy::asked` reads no file again. THE
    // LOGS ARE FREED ON A THREAD OF THEIR OWN: dropping their many parsed values takes some 20 ms, all of it on the ranking's path;
    // where that thread cannot start they are freed here, so its failure to start is ignored.
    #[must_use]
    pub fn into_texts(self) -> BTreeMap<std::path::PathBuf, String> {
        let Self {
            pool,
            lane,
            all,
            texts,
            ..
        } = self;
        let logs = (pool, lane, all);
        let _ = std::thread::Builder::new().spawn(move || drop(logs));
        texts.into_inner()
    }

    // [`spec_text`] of `name` in the feature directory `dir`, read once a ranking: a later ask is answered from the first.
    pub fn spec(&self, dir: &Path, name: &str) -> String {
        let at = dir.join(name);
        if let Some(t) = self.texts.borrow().get(&at) {
            return t.clone();
        }
        let text = spec_text(dir, name);
        self.texts.borrow_mut().insert(at, text.clone());
        text
    }

    // [`done_text`] of the feature directory `dir`, read once a ranking, kept beside the spec files under its path.
    pub fn done(&self, dir: &Path) -> String {
        let at = dir.join(karo_records::features::tasks::DONE);
        if let Some(t) = self.texts.borrow().get(&at) {
            return t.clone();
        }
        let text = done_text(dir);
        self.texts.borrow_mut().insert(at, text.clone());
        text
    }

    // Reads `tasks.md`, `plan.md` and the archived tasks of each of the feature directories `dirs` (of one clone) not yet read, at
    // `staged` in a few `git cat-file --batch` calls whatever the number of features ([`karo_records::features::spec_dir::blobs`]), so a
    // later [`Reads::spec`] or [`Reads::done`] of them starts no git. Elsewhere nothing: the clone's own files are read as asked, no
    // git started.
    pub fn preload(&self, dirs: &[std::path::PathBuf]) {
        self.preload_of(dirs, true);
    }

    // [`Reads::preload`] of each directory's `tasks.md` alone, its task files with it: for a reader of the open boxes, which asks for no
    // plan and no archived task. Those are the larger part of what [`Reads::preload`] reads; one asked after all is read then.
    pub(super) fn preload_open(&self, dirs: &[std::path::PathBuf]) {
        self.preload_of(dirs, false);
    }

    // [`Reads::preload`] where `whole`, else [`Reads::preload_open`].
    fn preload_of(&self, dirs: &[std::path::PathBuf], whole: bool) {
        let Some(first) = dirs.first() else {
            return;
        };
        let clone = &karo_records::features::spec_dir::tree_of(first).0;
        if !karo_os::work_base::tiered(clone) {
            return;
        }
        let mut asked: Vec<(std::path::PathBuf, String)> = Vec::new();
        for d in dirs {
            let feature = d.file_name().unwrap_or_default().to_string_lossy();
            let names: &[&str] = if whole {
                &["tasks.md", "plan.md"]
            } else {
                &["tasks.md"]
            };
            for name in names {
                let at = d.join(name);
                if !self.texts.borrow().contains_key(&at) && !asked.iter().any(|(a, _)| *a == at) {
                    asked.push((at, format!("{feature}/{name}")));
                }
            }
        }
        // each feature's archived tasks beside its tasks.md, `done_text_at`'s two reads made once for every feature: the flat file
        // and the archive's index here, then the parts the indexes name
        let done = karo_records::features::tasks::DONE;
        let index = karo_records::features::archive::INDEX;
        let mut archived: Vec<(std::path::PathBuf, String)> = Vec::new();
        for d in dirs {
            let at = d.join(done);
            if whole
                && !self.texts.borrow().contains_key(&at)
                && !archived.iter().any(|(a, _)| *a == at)
            {
                let feature = d.file_name().unwrap_or_default().to_string_lossy();
                archived.push((at, feature.into_owned()));
            }
        }
        let mut rels: Vec<String> = asked.iter().map(|(_, r)| r.clone()).collect();
        rels.extend(
            archived
                .iter()
                .flat_map(|(_, f)| [format!("{f}/{index}"), format!("{f}/{done}")]),
        );
        let mut read = karo_records::features::spec_dir::blobs(clone, STAGING, &rels);
        let names: Vec<&str> = asked.iter().map(|(_, r)| r.as_str()).collect();
        let own_texts = karo_records::features::spec_dir::handed(&mut read, &names);
        let first = |f: &str, rel: &str| read.get(&format!("{f}/{rel}")).cloned().flatten();
        let parts: Vec<String> = archived
            .iter()
            .flat_map(|(_, f)| {
                karo_records::features::archive::part_paths(&|rel| first(f, rel), done)
                    .into_iter()
                    .map(move |p| format!("{f}/{p}"))
            })
            .collect();
        let more = karo_records::features::spec_dir::blobs(clone, STAGING, &parts);
        let mut features: Vec<&str> = asked
            .iter()
            .filter_map(|(_, r)| r.split('/').next())
            .collect();
        features.dedup();
        // a feature whose lists were read before is asked for its archive alone
        for (_, f) in &archived {
            if !features.contains(&f.as_str()) {
                features.push(f);
            }
        }
        let files = task_view::of_names(clone, STAGING, &features);
        let files: BTreeMap<&str, _> = features.into_iter().zip(files).collect();
        let mut texts = self.texts.borrow_mut();
        for ((at, rel), text) in asked.iter().zip(own_texts) {
            let text = text.unwrap_or_default();
            let (feature, name) = rel.split_once('/').unwrap_or_default();
            let own = files.get(feature).map_or(&[][..], Vec::as_slice);
            texts.insert(at.clone(), task_view::added(name, text, own));
        }
        for (at, f) in &archived {
            let both = |rel: &str| {
                first(f, rel).or_else(|| more.get(&format!("{f}/{rel}")).cloned().flatten())
            };
            // with its finished tasks that are files of their own, as [`done_text`] has them: without them a closed task reads as open
            let own = files.get(f.as_str()).map_or(&[][..], Vec::as_slice);
            let text = karo_records::features::tasks::joined(
                &karo_records::features::archive::text(&both, done),
                &task_view::lines(own, false),
            );
            texts.insert(at.clone(), text);
        }
        drop((texts, read, more));
        if whole {
            self.preload_parts(clone, dirs);
        }
    }

    // The parts of each of `dirs`' rolled-over `plan.md` ([`karo_records::features::archive::plan_parts`]) not yet read, read at
    // `staging` by one `git cat-file --batch` a round - a round
    // for each layer of parts a part names, until the whole texts ask for nothing more - so a later [`Reads::spec`] of a part starts
    // no git: read one at a time, the parts were more than half of a `make builder-next`'s git starts.
    fn preload_parts(&self, clone: &Path, dirs: &[std::path::PathBuf]) {
        // a bound on the rounds: a part's list names parts, never a third layer (the decisions under plan.md's head)
        for _ in 0..4 {
            let mut asked: Vec<(std::path::PathBuf, String)> = Vec::new();
            for d in dirs {
                let missing = std::cell::RefCell::new(Vec::new());
                let read = |n: &str| {
                    let at = d.join(n);
                    let had = self.texts.borrow().get(&at).cloned();
                    if had.is_none() {
                        missing.borrow_mut().push(n.to_owned());
                    }
                    had
                };
                let _ = karo_records::features::archive::plan_parts::full_with(&read);
                let feature = d.file_name().unwrap_or_default().to_string_lossy();
                for n in missing.into_inner() {
                    let at = d.join(&n);
                    if !asked.iter().any(|(a, _)| *a == at) {
                        asked.push((at, format!("{feature}/{n}")));
                    }
                }
            }
            if asked.is_empty() {
                return;
            }
            let rels: Vec<&str> = asked.iter().map(|(_, r)| r.as_str()).collect();
            let mut read = karo_records::features::spec_dir::blobs(clone, STAGING, &rels);
            let own = karo_records::features::spec_dir::handed(&mut read, &rels);
            let texts = own.into_iter().map(Option::unwrap_or_default);
            let ats = asked.iter().map(|(at, _)| at.clone());
            self.texts.borrow_mut().extend(ats.zip(texts));
        }
    }
}

// FOR EACH REV OF `asks`, THOSE OF ITS COMMITS THAT IT HOLDS (an ancestor of it, or it), as `git merge-base --is-ancestor` reads each:
// the commits the clone has are named by ONE `rev-list --no-walk` over every rev's asks (a name it cannot read is held by nothing, as
// `--is-ancestor` refuses it), then one `rev-list` of them a rev, `--not` that rev, names those it lacks. A rev git cannot read holds
// none: `--ignore-missing` drops it, so every commit reads as lacking; nor does one whose `rev-list` fails, or an unread history would
// meet the waits asked of it. Each is returned as it was asked, the sets in `asks`' order.
pub(super) fn held_by_each(clone: &Path, asks: &[(&str, Vec<&str>)]) -> Vec<BTreeSet<String>> {
    held_as_told(&|args| git_ok(clone, args), asks)
}

// [`held_by_each`] by what `git` answers, `None` where it failed.
fn held_as_told(
    git: &dyn Fn(&[&str]) -> Option<String>,
    asks: &[(&str, Vec<&str>)],
) -> Vec<BTreeSet<String>> {
    let run = |head: &[&str], tail: &[&str]| {
        let args: Vec<&str> = head.iter().chain(tail).copied().collect();
        git(&args)
    };
    let mut seen: HashSet<&str> = HashSet::new();
    let all = asks.iter().flat_map(|(_, cs)| cs.iter().copied());
    let every: Vec<&str> = all.filter(|c| !c.is_empty() && seen.insert(c)).collect();
    let known = if every.is_empty() {
        String::new()
    } else {
        run(&["rev-list", "--no-walk", "--ignore-missing"], &every).unwrap_or_default()
    };
    // in order, so that the ones a short name opens stand together
    let known: BTreeSet<&str> = known.lines().collect();
    asks.iter()
        .map(|(rev, commits)| {
            let asked: Vec<&str> = commits.iter().copied().filter(|c| !c.is_empty()).collect();
            // the clone's names for this rev's own asks alone
            let mine: BTreeSet<&str> = asked
                .iter()
                .flat_map(|c| known.range(*c..).take_while(move |k| k.starts_with(c)))
                .copied()
                .collect();
            if mine.is_empty() {
                return BTreeSet::new();
            }
            let Some(lacks) = run(
                &["rev-list", "--ignore-missing", "--not", rev, "--not"],
                &mine.iter().copied().collect::<Vec<_>>(),
            ) else {
                return BTreeSet::new();
            };
            let lacks: BTreeSet<&str> = lacks.lines().collect();
            // in order, the ones a name opens stand together from where the name itself would
            let held: BTreeSet<&str> = mine.into_iter().filter(|k| !lacks.contains(k)).collect();
            let of = |c: &str| held.range(c..).next().is_some_and(|k| k.starts_with(c));
            let kept = asked.into_iter().filter(|c| of(c));
            kept.map(str::to_owned).collect()
        })
        .collect()
}

// The facts of the feature at `dir`, read through a ranking's shared `reads` ([`Reads`]).
#[must_use]
pub fn facts_in(dir: &Path, reads: &Reads) -> Facts {
    let key = key_of(dir);
    // a ticked box is in `tasks.md` until the tick archives it to `tasks-done.md`, where nearly every landed task is; tasks.md read
    // once, since each read at `staging` is a git start
    let open_md = reads.spec(dir, karo_records::features::tasks::OPEN);
    // tasks-done.md read from where tasks.md is: staging's tasks.md beside the clone's lagging tasks-done.md loses a box
    let tasks = open_md.clone() + "\n" + &reads.done(dir);
    let ticked = ticked_in(&tasks);
    let open = open_md
        .lines()
        .filter_map(|l| l.trim_start().strip_prefix("- [ ] "))
        .filter_map(|l| {
            let (id, rest) = l.split_once(' ').unwrap_or((l, ""));
            is_task(id).then(|| (id.to_owned(), rest.to_owned()))
        })
        .collect();
    Facts { key, ticked, open }
}

// The task ids of `text`'s ticked boxes (`- [x] T<n>` or `- [X] T<n>`, indented or not).
pub(super) fn ticked_in(text: &str) -> BTreeSet<String> {
    text.lines()
        .map(str::trim_start)
        .filter_map(|l| {
            l.strip_prefix("- [x] ")
                .or_else(|| l.strip_prefix("- [X] "))
        })
        .filter_map(|l| l.split_whitespace().next())
        .map(str::to_owned)
        .collect()
}

// Where the queue reads a feature's `tasks.md` and `plan.md`: where the brief reads a task's line.
pub const STAGING: &str = karo_text::names::STAGING;

// THE QUEUE'S READING OF A SPEC FILE: `name` of the feature directory `dir` - as [`STAGING`] holds it,
// where the coordinator files (`make file-staged`) and the brief reads; the clone's own file in a repository with no `staging`.
// "" where the file or the rev holds nothing. WHY [`STAGING`] and not `develop`: a task filed onto
// `staging` and not yet promoted can be briefed, so read from `develop` the policy would not offer it; `staging` holds every line
// `develop` does.
#[must_use]
pub fn spec_text(dir: &Path, name: &str) -> String {
    let clone = &karo_records::features::spec_dir::tree_of(dir).0;
    let staged = karo_os::work_base::tiered(clone);
    // a task that is a file of its own is read with the feature's lists and plan (498 T07)
    let files = if task_view::adds_to(name) {
        task_files(dir)
    } else {
        Vec::new()
    };
    if !staged {
        let text = std::fs::read_to_string(dir.join(name)).unwrap_or_default();
        return task_view::added(name, text, &files);
    }
    let feature = karo_records::features::spec_dir::name(dir);
    let rel = format!("{feature}/{name}");
    let text = karo_records::features::spec_dir::blobs(clone, STAGING, &[rel])
        .into_values()
        .find_map(|t| t)
        .unwrap_or_default();
    task_view::added(name, text, &files)
}

// The tasks of the feature directory `dir` that are files of their own, from where [`spec_text`] reads its `tasks.md`.
#[must_use]
pub fn task_files(dir: &Path) -> Vec<karo_records::features::task_file::Listed> {
    let clone = &karo_records::features::spec_dir::tree_of(dir).0;
    if !karo_os::work_base::tiered(clone) {
        return task_view::of_dir(dir);
    }
    task_view::of_named(clone, STAGING, &karo_records::features::spec_dir::name(dir))
}

// THE QUEUE'S READING OF A FEATURE'S ARCHIVED TASKS: `tasks-done.md` of `dir`, its parts too, from where [`spec_text`] reads
// `tasks.md` - as [`STAGING`] holds it where the clone has that branch, else the clone's own ([`karo_records::features::tasks::done_text`]). WHY THE SAME
// PLACE: between a landing's tick on `staging` and the coordinator's tree taking it, a ticked box read from `staging`'s tasks.md and
// the clone's tasks-done.md stands in neither, and a wait on it reads as a task with no box.
#[must_use]
pub fn done_text(dir: &Path) -> String {
    let clone = &karo_records::features::spec_dir::tree_of(dir).0;
    let staged = karo_os::work_base::tiered(clone);
    if !staged {
        return karo_records::features::tasks::done_text(dir).unwrap_or_default();
    }
    karo_records::features::tasks::done_text_at(
        clone,
        STAGING,
        &karo_records::features::spec_dir::name(dir),
    )
}

// [`spec_text`] of `name` for each of the feature directories `dirs` of one clone, in their order, a rolled-over `tasks.md` whole: at
// `staged` all are read by ONE `git cat-file --batch`, and the parts of the rolled-over ones by one more, since there are hundreds of
// features and a ranking asks more than once.
#[must_use]
pub fn spec_texts(dirs: &[std::path::PathBuf], name: &str) -> Vec<String> {
    let Some(first) = dirs.first() else {
        return Vec::new();
    };
    let clone = &karo_records::features::spec_dir::tree_of(first).0;
    let staged = karo_os::work_base::tiered(clone);
    if !staged {
        return dirs
            .iter()
            .map(|d| {
                if name == karo_records::features::tasks::OPEN {
                    task_view::open_tasks(d)
                } else {
                    std::fs::read_to_string(d.join(name)).unwrap_or_default()
                }
            })
            .collect();
    }
    let rels: Vec<String> = dirs
        .iter()
        .map(|d| {
            let feature = d.file_name().unwrap_or_default().to_string_lossy();
            format!("{feature}/{name}")
        })
        .collect();
    let read = karo_records::features::spec_dir::blobs(clone, STAGING, &rels);
    // tasks.md read with the tasks that are files
    let texts: Vec<String> = rels
        .iter()
        .map(|r| read.get(r).cloned().flatten().unwrap_or_default())
        .collect();
    if name != karo_records::features::tasks::OPEN {
        return texts;
    }
    let features: Vec<&str> = rels.iter().filter_map(|r| r.split('/').next()).collect();
    let files = task_view::of_names(clone, STAGING, &features);
    texts
        .into_iter()
        .zip(files)
        .map(|(t, files)| task_view::added(name, t, &files))
        .collect()
}

pub(super) fn git_ok(clone: &Path, args: &[&str]) -> Option<String> {
    // spawned through the helper that tries a failed start again
    let o = karo_os::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(clone)
            .args(args),
    )
    .ok()?;
    o.status
        .success()
        .then(|| String::from_utf8_lossy(&o.stdout).into_owned())
}

#[cfg(test)]
mod tests;
