// The facts a queue's states are computed from (split out of `builder_queue.rs` at the 1,000-line bar, 2026-11-29).

// GUARD_EDIT_OK: feature 464 T61 - a new operation: the queue reads develop's tasks.md and plan.md at hand-in-base staged

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::Value;

use super::{list, Entry, Facts, State};
use l7r_base::builder_pool::Tree;
use l7r_base::py_text::is_task;
use l7r_records::features::task_view;

// A feature directory's key: the number its name opens with.
pub(super) fn key_of(dir: &Path) -> String {
    let name = dir.file_name().unwrap_or_default().to_string_lossy();
    name.chars().take_while(char::is_ascii_digit).collect()
}

// The repairs answered moot, and each repair's `done` commits ([`Reads`]' `answered`).
type Answered = (BTreeSet<String>, BTreeMap<String, Vec<String>>);

// A `done` line of the pool's log ([`Reads`]' `dones`): its tasks as (feature, task), each read by its own feature, and the entry
// it names (`"entry": k`), none where it names none, and whether its commit is a build half's hand-in (477 T538: [`facts_in`]'s
// `halves`).
type Done = (Vec<(String, String)>, Option<usize>, bool);

// THE READS EVERY BOARD OF A RANKING SHARES (472 T12): the pool's log, the lane's log, the hand-ins and the done refs, read once
// a ranking, and which repair-answering commits `origin/main` holds, asked once and only where a board asks it. Each board read
// them afresh - the lane's log (1.0 MB) and the pool's (0.64 MB, twice) parsed per board and a `git merge-base --is-ancestor` a
// commit, 33 of 1,118 git starts a `make builder-next` (observed 2026-12-01, method: a git shim on PATH logging every call).
pub struct Reads {
    // 470 T148: the logs as the pool-idle Stop's one reading parsed them ([`l7r_lane::lane_wake::Reading::logs`]), shared
    pool: std::sync::Arc<Vec<Value>>,
    lane: std::sync::Arc<Vec<Value>>,
    all: Vec<l7r_lane::lane_log::HandIn>,
    fix_ups: Vec<l7r_lane::lane_log::HandIn>, // GUARD_EDIT_OK: 477 T377 - the reading's fold's, for the owed tick
    // The done-ref names `<feature>-<task>` the hand-in refs stand for, done refs and task branches ([`super::task_refs::read`],
    // 463 T149); a read that failed, none.
    pub refs: BTreeSet<String>,
    on_main: std::cell::OnceCell<BTreeSet<String>>,
    // GUARD_EDIT_OK: feature 470 T135 - the lane log's index by commit, built once a ranking where a board asks it
    // The lane's log by the commits its lines name ([`l7r_lane::lane_log::Mentions`]), built the first time a board asks (470 T135).
    index: std::cell::OnceCell<l7r_lane::lane_log::Mentions>,
    // The repairs a `moot` line answers and each repair's `done` commits, from the pool's log in one pass the first time a board asks
    // ([`l7r_lane::lane_log::moots`], [`l7r_lane::lane_log::answers`]; 470 T135).
    answered: std::cell::OnceCell<Answered>,
    // The pool log's `done` lines, each its tasks with their own features ([`l7r_base::names::own`]) and the entry it names, read
    // once a ranking the first time a board asks (470 T135: each board split every line of the log, 0.5 of the ranking's 2.5
    // billion instructions on 2026-12-05).
    dones: std::cell::OnceCell<Vec<Done>>,
    // Each spec file read ([`Reads::spec`]), by its path in the clone: a ranking asked `tasks.md` and `plan.md` of one feature up
    // to five times, each a `git show` at `staged` - 65 of a `make builder-next`'s 118 git starts, for 33 files (472 T13, observed
    // 2026-12-02 by a git shim on PATH logging every call).
    texts: std::cell::RefCell<BTreeMap<std::path::PathBuf, String>>,
    // The git common directory, where a lane wait's repair entries are read (468 T94, [`super::lane::all`]).
    pub(super) common: std::path::PathBuf,
    // GUARD_EDIT_OK: feature 477 T265 - the lane's batches in the Stop's reading's cell, formed once between them
    // The lane's batches, in the cell the reading read over shares ([`l7r_lane::lane_wake::Reading::batches_cell`], 477 T265).
    batches: std::rc::Rc<std::cell::OnceCell<Vec<l7r_lane::lane_log::Batch>>>,
}

impl Reads {
    // The reads of `clone`, whose git common directory is `common`.
    #[must_use]
    pub fn of(clone: &Path, common: &Path) -> Self {
        Self::over(
            clone,
            &l7r_lane::lane_wake::Reading::new(common.to_path_buf()),
        )
    }

    // The reads of `clone` over `read`, the pool-idle Stop's one reading of the lane's and the pool's logs under its git common
    // directory (470 T148: the ranking parsed both again beside it, 905M of a 1.79G-instruction Stop, callgrind 2026-12-05).
    #[must_use]
    pub fn over(clone: &Path, read: &l7r_lane::lane_wake::Reading) -> Self {
        let (lane, pool) = read.logs();
        let all = read.hand_ins().to_vec(); // GUARD_EDIT_OK: feature 477 T257 - the Stop's reading's hand-ins, read once
        let refs = l7r_lane::task_refs::read(clone)
            .unwrap_or_default()
            .into_iter()
            .map(|r| r.name)
            .collect();
        Self {
            lane,
            pool,
            all,
            fix_ups: read.done_lines().hand_ins(true), // GUARD_EDIT_OK: 477 T377
            refs,
            on_main: std::cell::OnceCell::new(),
            index: std::cell::OnceCell::new(),
            answered: std::cell::OnceCell::new(),
            dones: std::cell::OnceCell::new(),
            texts: std::cell::RefCell::default(),
            common: read.common().to_path_buf(),
            batches: read.batches_cell(), // GUARD_EDIT_OK: feature 477 T265 - the reading's batches, shared
        }
    }

    // GUARD_EDIT_OK: feature 477 T265 - the lane's batches formed once a ranking and its reading, for the lane waits
    // The lane's batches ([`l7r_lane::lane_log::batches`]), formed at the first ask of this or the reading it was read over (477 T265).
    pub(super) fn batches(&self) -> &[l7r_lane::lane_log::Batch] {
        self.batches
            .get_or_init(|| l7r_lane::lane_log::batches(&self.lane))
    }

    // The lane's log, as read once a ranking (468 T94: a lane wait's batch).
    pub(super) fn lane(&self) -> &[Value] {
        &self.lane
    }

    // The pool's log, as read once a ranking (470 T135: `policy::on_main` parsed it again).
    pub(super) fn pool(&self) -> &[Value] {
        &self.pool
    }

    // Whether the repair `r` is answered: a `moot` line of the pool's log answers it ([`l7r_lane::lane_log::mooted`]), or a `done`
    // line answering it names a commit `origin/main` holds ([`l7r_lane::lane_log::answered_on_main`]) - their rules, the pool's log
    // gathered once a ranking (470 T135: a pass of it an ejected hand-in, 0.5 of the ranking's 2.5 billion instructions).
    fn answered(&self, clone: &Path, r: &str) -> bool {
        let (moots, answers) = self.answered.get_or_init(|| {
            let own = |s: &&str| (*s).to_owned();
            let answers = l7r_lane::lane_log::answers(&self.pool);
            (
                l7r_lane::lane_log::moots(&self.pool)
                    .iter()
                    .map(own)
                    .collect(),
                answers
                    .into_iter()
                    .map(|(r, cs)| (r.to_owned(), cs.iter().map(own).collect()))
                    .collect(),
            )
        });
        !r.is_empty()
            && (moots.contains(r)
                || answers
                    .get(r)
                    .is_some_and(|cs| cs.iter().any(|c| self.on_main(clone, c))))
    }

    // The pool log's `done` lines read once a ranking ([`Reads`]' `dones`).
    fn dones(&self) -> &[Done] {
        self.dones.get_or_init(|| {
            // the build halves' hand-in commits, their kinds folded from the briefs (477 T538; the pool's reading keeps no brief line)
            let halves: BTreeSet<&str> = self
                .all
                .iter()
                .filter(|h| h.build_half)
                .map(|h| h.commit.as_str())
                .collect();
            self.pool
                .iter()
                .filter(|row| row["event"] == "done")
                .map(|row| {
                    let half = row["commit"].as_str().is_some_and(|c| halves.contains(c));
                    let detail = row["detail"].as_str().unwrap_or_default();
                    let (feature, ids) = detail.split_once(' ').unwrap_or_default();
                    let tasks = list(ids)
                        .iter()
                        .map(|t| l7r_base::names::own(feature, t))
                        .map(|(f, t)| (f.to_owned(), t.to_owned()))
                        .collect();
                    let entry = row["entry"].as_u64().and_then(|k| usize::try_from(k).ok());
                    (tasks, entry, half)
                })
                .collect()
        })
    }

    // The lane's log indexed by commit, built once a ranking (470 T135).
    fn mentions(&self) -> &l7r_lane::lane_log::Mentions {
        self.index
            .get_or_init(|| l7r_lane::lane_log::Mentions::new(&self.lane))
    }

    // GUARD_EDIT_OK: 477 T377 - the hand-ins and fix-ups from the reading's fold of the pool's done lines
    // The pool's hand-ins, as the reading read them ([`l7r_lane::lane_wake::Reading::hand_ins`]).
    pub(super) fn hand_ins(&self) -> &[l7r_lane::lane_log::HandIn] {
        &self.all
    }

    // The pool's hand-ins and fix-ups ([`l7r_lane::lane_log::hand_ins_and_fix_ups`]) from the reading's fold of the pool's done
    // lines ([`l7r_lane::lane_wake::Reading::done_lines`], 477 T377), for the owed tick.
    pub(super) fn fix_ups(&self) -> Vec<l7r_lane::lane_log::HandIn> {
        self.fix_ups.clone()
    }

    // The features the pool's hand-ins name, by key: those `policy::on_main::read` asks the open boxes of (472 T31).
    pub(super) fn hand_in_keys(&self) -> BTreeSet<&str> {
        self.all.iter().map(|h| h.feature.as_str()).collect()
    }

    // Every spec file this ranking read, by its path in the clone: kept on the ranking so `policy::asked` reads no file again
    // (472 T31). THE LOGS ARE FREED ON A THREAD OF THEIR OWN (470 T142): dropping the two logs' values was 64 million of `make
    // builder-next`'s 1.17 billion instructions (callgrind 2026-12-05), 21 ms in the test build, all of it on the ranking's path;
    // where that thread cannot start they are freed here.
    #[must_use]
    pub fn into_texts(self) -> BTreeMap<std::path::PathBuf, String> {
        // GUARD_EDIT_OK: feature 470 T142 - the parsed logs freed off the ranking's path
        let Self {
            pool,
            lane,
            all,
            index,
            answered,
            dones,
            texts,
            ..
        } = self;
        let logs = (pool, lane, all, index, answered, dones);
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

    // GUARD_EDIT_OK: feature 477 T22 - tasks-done.md read once a ranking, where tasks.md is
    // [`done_text`] of the feature directory `dir`, read once a ranking (477 T22), kept beside the spec files under its path.
    pub fn done(&self, dir: &Path) -> String {
        let at = dir.join(l7r_records::features::tasks::DONE);
        if let Some(t) = self.texts.borrow().get(&at) {
            return t.clone();
        }
        let text = done_text(dir);
        self.texts.borrow_mut().insert(at, text.clone());
        text
    }

    // Reads `tasks.md` and `plan.md` of each of the feature directories `dirs` (of one clone) not yet read, at `staged` in ONE
    // `git cat-file --batch` ([`l7r_records::features::spec_dir::blobs`]), so a later [`Reads::spec`] of them starts no git (472 T13).
    // Elsewhere nothing: the clone's own files are read as asked, no git started.
    pub fn preload(&self, dirs: &[std::path::PathBuf]) {
        let Some(first) = dirs.first() else {
            return;
        };
        let clone = &l7r_records::features::spec_dir::tree_of(first).0;
        if !super::memo::knob_is(clone, l7r_lane::tiers::HAND_IN_BASE, "staged") {
            return;
        }
        let mut asked: Vec<(std::path::PathBuf, String)> = Vec::new();
        for d in dirs {
            let feature = d.file_name().unwrap_or_default().to_string_lossy();
            for name in ["tasks.md", "plan.md"] {
                let at = d.join(name);
                if !self.texts.borrow().contains_key(&at) && !asked.iter().any(|(a, _)| *a == at) {
                    asked.push((at, format!("{feature}/{name}")));
                }
            }
        }
        // GUARD_EDIT_OK: feature 477 T257 - each feature's archived tasks preloaded with its tasks.md, `done_text_at`'s two reads
        // made once for every feature (the flat file and the archive's index beside tasks.md, then the parts the indexes name)
        let done = l7r_records::features::tasks::DONE;
        let index = l7r_records::features::archive::INDEX;
        let mut archived: Vec<(std::path::PathBuf, String)> = Vec::new();
        for d in dirs {
            let at = d.join(done);
            if !self.texts.borrow().contains_key(&at) && !archived.iter().any(|(a, _)| *a == at) {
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
        let read = l7r_records::features::spec_dir::blobs(clone, STAGING, &rels);
        let first = |f: &str, rel: &str| read.get(&format!("{f}/{rel}")).cloned().flatten();
        let parts: Vec<String> = archived
            .iter()
            .flat_map(|(_, f)| {
                l7r_records::features::archive::part_paths(&|rel| first(f, rel), done)
                    .into_iter()
                    .map(move |p| format!("{f}/{p}"))
            })
            .collect();
        let more = l7r_records::features::spec_dir::blobs(clone, STAGING, &parts);
        let mut features: Vec<&str> = asked
            .iter()
            .filter_map(|(_, r)| r.split('/').next())
            .collect();
        features.dedup();
        let files = task_view::of_names(clone, STAGING, &features);
        let files: BTreeMap<&str, _> = features.into_iter().zip(files).collect();
        let mut texts = self.texts.borrow_mut();
        for (at, rel) in &asked {
            let text = read.get(rel).cloned().flatten().unwrap_or_default();
            let (feature, name) = rel.split_once('/').unwrap_or_default();
            let own = files.get(feature).map_or(&[][..], Vec::as_slice);
            texts.insert(at.clone(), task_view::added(name, text, own));
        }
        for (at, f) in archived {
            let both = |rel: &str| {
                first(&f, rel).or_else(|| more.get(&format!("{f}/{rel}")).cloned().flatten())
            };
            texts.insert(at, l7r_records::features::archive::text(&both, done));
        }
        drop(texts);
        self.preload_parts(clone, dirs);
    }

    // GUARD_EDIT_OK: feature 477 T640 - a slow ranking: a rolled-over tasks.md's and plan.md's parts preloaded with them
    // The parts of each of `dirs`' rolled-over `tasks.md` and `plan.md` ([`l7r_records::features::archive::tasks_parts`],
    // [`l7r_records::features::archive::plan_parts`]) not yet read, read at `staging` by one `git cat-file --batch` a round - a round
    // for each layer of parts a part names, until the whole texts ask for nothing more - so a later [`Reads::spec`] of a part starts
    // no git. WHY (477 T640): each part was read by a `git show` of its own, 187 of a `make builder-next`'s 307 git starts
    // (2026-12-17, a git shim on PATH).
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
                let _ = l7r_records::features::archive::tasks_parts::full_with(&read);
                let _ = l7r_records::features::archive::plan_parts::full_with(&read);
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
            let read = l7r_records::features::spec_dir::blobs(clone, STAGING, &rels);
            let mut texts = self.texts.borrow_mut();
            for (at, rel) in asked {
                texts.insert(at, read.get(&rel).cloned().flatten().unwrap_or_default());
            }
        }
    }

    // Whether `origin/main` holds `c`, a commit of a `done` line answering a repair: every such commit asked in one
    // [`held_by`] the first time, none where no board asks.
    fn on_main(&self, clone: &Path, c: &str) -> bool {
        self.on_main
            .get_or_init(|| {
                let asked: Vec<&str> = self
                    .pool
                    .iter()
                    .filter(|l| l["event"] == "done" && l["repair_of"].as_str().is_some())
                    .filter_map(|l| l["commit"].as_str())
                    .collect();
                held_by(clone, &asked, "refs/remotes/origin/main")
            })
            .contains(c)
    }
}

// THOSE OF `commits` THAT `rev` HOLDS (an ancestor of it, or it), as `git merge-base --is-ancestor` reads each, in two git calls
// whatever their count (472 T12): `rev-list --no-walk` names the commits the clone has (a name it cannot read is held by
// nothing, as `--is-ancestor` refuses it), then `rev-list ^rev` those commits names the ones `rev` lacks. A `rev` git cannot read
// holds none: `--ignore-missing` drops `^rev`, so every commit reads as lacking. Each is returned as it was asked.
pub(super) fn held_by(clone: &Path, commits: &[&str], rev: &str) -> BTreeSet<String> {
    held_by_each(clone, &[(rev, commits.to_vec())])
        .pop()
        .unwrap_or_default()
}

// [`held_by`] for several revs, each with its own commits, in one more git call a rev (470 T97): the commits the clone has named by
// ONE `rev-list --no-walk` over every rev's asks, then one `rev-list ^rev` a rev - `make lane`'s repairs asked `staging` and
// `origin/main` in four calls, now three. Each rev's held set in `asks`' order.
pub(super) fn held_by_each(clone: &Path, asks: &[(&str, Vec<&str>)]) -> Vec<BTreeSet<String>> {
    let run = |head: &[&str], tail: &[&str]| {
        let args: Vec<&str> = head.iter().chain(tail).copied().collect();
        git_ok(clone, &args).unwrap_or_default()
    };
    let mut every: Vec<&str> = Vec::new();
    for c in asks.iter().flat_map(|(_, cs)| cs.iter().copied()) {
        if !c.is_empty() && !every.contains(&c) {
            every.push(c);
        }
    }
    let known = if every.is_empty() {
        String::new()
    } else {
        run(&["rev-list", "--no-walk", "--ignore-missing"], &every)
    };
    let known: Vec<&str> = known.lines().collect();
    asks.iter()
        .map(|(rev, commits)| {
            let asked: Vec<&str> = commits.iter().copied().filter(|c| !c.is_empty()).collect();
            // the clone's names for this rev's own asks alone
            let mine: Vec<&str> = known
                .iter()
                .copied()
                .filter(|k| asked.iter().any(|c| k.starts_with(c)))
                .collect();
            if mine.is_empty() {
                return BTreeSet::new();
            }
            let lacks = run(
                &["rev-list", "--ignore-missing", "--not", rev, "--not"],
                &mine,
            );
            let lacks: BTreeSet<&str> = lacks.lines().collect();
            asked
                .into_iter()
                .filter(|c| mine.iter().any(|k| k.starts_with(*c) && !lacks.contains(k)))
                .map(str::to_owned)
                .collect()
        })
        .collect()
}

// The facts of the feature at `dir` in `clone`, whose git common directory is `common` and whose pool is `trees`.
#[must_use]
pub fn facts(clone: &Path, common: &Path, dir: &Path, trees: &[Tree]) -> Facts {
    facts_in(clone, dir, trees, &Reads::of(clone, common))
}

// [`facts`] over a ranking's shared `reads` ([`Reads`]).
#[must_use]
pub fn facts_in(clone: &Path, dir: &Path, trees: &[Tree], reads: &Reads) -> Facts {
    let key = key_of(dir);
    // a ticked box is in `tasks.md` until the tick archives it to `tasks-done.md` (449 T142), where nearly every landed task is
    // at `staged`, `staging`'s copy (464 T154, [`spec_text`])
    // tasks.md read once (472 T08: at `staged` each read is a `git show`, and this one was asked twice)
    // GUARD_EDIT_OK: 477 T330 read whole, a rolled-over tasks.md's parts too
    let open_md =
        l7r_records::features::archive::tasks_parts::full_with(&|n| Some(reads.spec(dir, n)));
    // GUARD_EDIT_OK: feature 477 T22 - tasks-done.md read from where tasks.md is (staging's tasks.md beside the clone's lagging
    // tasks-done.md lost a box)
    let tasks = open_md.clone() + "\n" + &reads.done(dir);
    // GUARD_EDIT_OK: feature 486 T04 - the ticked boxes' parse shared with `promoted`'s read of develop
    let ticked = ticked_in(&tasks);
    let open = open_md
        .lines()
        .filter_map(|l| l.trim_start().strip_prefix("- [ ] "))
        .filter_map(|l| {
            let (id, rest) = l.split_once(' ').unwrap_or((l, ""));
            is_task(id).then(|| (id.to_owned(), rest.to_owned()))
        })
        .collect();
    let (mut dones, mut named): (BTreeMap<String, usize>, Vec<_>) = (BTreeMap::new(), Vec::new());
    let mut halves: BTreeMap<String, usize> = BTreeMap::new(); // GUARD_EDIT_OK: feature 477 T538 - a build half's unentried dones
                                                               // GUARD_EDIT_OK: feature 470 T135 - the done lines split once a ranking, not once a board
    for (owned, entry, half) in reads.dones() {
        // each task read by its own feature (470 T37): `472 472:T26,470:T27` is 472's T26 and 470's T27, never a T27 of 472's
        let tasks: Vec<String> = owned
            .iter()
            .filter(|(f, _)| *f == key)
            .map(|(_, t)| t.clone())
            .collect();
        if tasks.is_empty() {
            continue;
        }
        match entry.filter(|k| *k > 0) {
            Some(k) => named.push((tasks, k)),
            None => {
                for t in tasks {
                    if *half {
                        *halves.entry(t.clone()).or_default() += 1;
                    }
                    *dones.entry(t).or_default() += 1;
                }
            }
        }
    }
    let ours = format!("{key}-");
    let uncarried = reads
        .refs
        .iter()
        .filter_map(|r| r.strip_prefix(&ours))
        .map(str::to_owned)
        .collect();
    let (ejected, filed) = ejections(clone, reads, dir, &key, &ticked);
    Facts {
        key,
        promoted: ticked.clone(), // GUARD_EDIT_OK: feature 486 T04 - off `staged` the one record; the board reads develop at it
        ticked,
        held: trees.iter().filter(|t| !t.free()).cloned().collect(),
        dones,
        halves,
        named,
        uncarried,
        ejected,
        filed,
        open,
        perf: BTreeSet::new(),
        unlanded: BTreeMap::new(),
        develop: false,
        staged: BTreeMap::new(),
        unboxed: BTreeSet::new(),
        gm_asked: BTreeMap::new(), // GUARD_EDIT_OK: feature 468 T90 - the board fills it
        lane: BTreeMap::new(),     // GUARD_EDIT_OK: feature 468 T94 - the board fills it
        days: BTreeMap::new(),     // GUARD_EDIT_OK: feature 477 T526 - the board fills it
        elsewhere: BTreeMap::new(), // GUARD_EDIT_OK: feature 489 T04 - the board fills it
    }
}

// The task ids of `text`'s ticked boxes (`- [x] T<n>` or `- [X] T<n>`, indented or not).
pub(super) fn ticked_in(text: &str) -> BTreeSet<String> {
    // GUARD_EDIT_OK: feature 489 T04 - read by elsewhere.rs too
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

// GUARD_EDIT_OK: feature 486 T04 - a new operation: a wait's box read on develop, its tasks and archive
// PROCESS: TASK_TICK_BRANCH.waits_read_develop
// A WAIT READS ITS TASK'S BOX ON `develop` (486 T04; plan D6, spec FR-006): the tasks of the feature at `dir` whose boxes
// [`super::branches::DEVELOP`] holds ticked, in its `tasks.md` (its rolled-over parts too) or its archive - at
// `hand-in-base` `staged`, where the queue's other reads are `staging`'s ([`spec_text`]); elsewhere `ticked`, the clone's own
// files being the one record. Read only where `waits` (some entry of the queue names a `waits=`): ONE `git cat-file --batch` for
// `tasks.md`, the archive's index and its flat file, one more for the parts they name; none where nothing is waited on (then
// empty). A `develop` git cannot read holds no box: every wait on a task stays unmet (the safe side). WHY: once a hand-in ticks
// its box on `staging` (D2), a wait read there would be met before the correctness tier promoted the work, earlier than today;
// the open boxes the queue offers stay `staging`'s, so a task handed in is not offered again.
pub(super) fn promoted(
    clone: &Path,
    dir: &Path,
    ticked: &BTreeSet<String>,
    waits: bool,
) -> BTreeSet<String> {
    if !super::memo::knob_is(clone, l7r_lane::tiers::HAND_IN_BASE, "staged") {
        return ticked.clone();
    }
    if !waits {
        return BTreeSet::new();
    }
    let open = l7r_records::features::tasks::OPEN;
    let (done, index) = (
        l7r_records::features::tasks::DONE,
        l7r_records::features::archive::INDEX,
    );
    let spec = l7r_records::features::spec_dir::name(dir);
    let at_develop = |rels: &[String]| {
        let rels: Vec<String> = rels.iter().map(|r| format!("{spec}/{r}")).collect();
        l7r_records::features::spec_dir::blobs(clone, super::branches::DEVELOP, &rels)
    };
    let first = at_develop(&[open, index, done].map(str::to_owned));
    let read = |rel: &str| first.get(&format!("{spec}/{rel}")).cloned().flatten();
    let mut parts = l7r_records::features::archive::part_paths(&read, done);
    parts.extend(l7r_records::features::archive::tasks_parts::listed(
        &read(open).unwrap_or_default(),
    ));
    let more = at_develop(&parts);
    let both =
        |rel: &str| read(rel).or_else(|| more.get(&format!("{spec}/{rel}")).cloned().flatten());
    let open_md = l7r_records::features::archive::tasks_parts::full_with(&both);
    // a finished task that is a file of its own is ticked too (498 T07)
    let files = task_view::of_named(clone, super::branches::DEVELOP, &spec);
    let filed = task_view::lines(&files, false);
    ticked_in(
        &(open_md + "\n" + &l7r_records::features::archive::text(&both, done) + "\n" + &filed),
    )
}

// A WAIT ENDS ON THE START BASE, NOT AT THE HAND-IN (470 T19): of `waited` (the unticked tasks some entry's `waits=` names), each whose LAST
// `done` line of the pool's log carrying a commit - a repair's after the change it repairs - names a commit that is not an ancestor
// of origin/main ([`super::branches::MAIN`]) - of `develop` alone where `develop` says the start base is `develop`
// ([`develop_start`], 477 T61; 494 T83: a commit origin/main alone holds is in no such tree) - with that commit. WHY: the done ref goes at the carry onto `staging`, so on
// 2026-12-01 `make builder-next` offered 469 T12 (waits=T10) while 469 T10's repair r114 (00624ffedc) still waited in the lane.
// Each task's feature read by [`l7r_base::names::own`] (`9 T1,451:T3` is 451's T3). A commit the clone lacks, or a base it
// cannot read, is not on it: the line waits (the safe side), naming the commit. Read from the ranking's shared [`Reads`] (472
// T12): the pool's log already parsed, and every waited commit asked in one [`held_by`]; no git call where nothing is waited on.
pub(super) fn unlanded(
    clone: &Path,
    reads: &Reads,
    key: &str,
    waited: &BTreeSet<String>,
    develop: bool,
) -> BTreeMap<String, String> {
    let mut last: BTreeMap<String, String> = BTreeMap::new();
    if waited.is_empty() {
        return last;
    }
    for row in reads.pool.iter().filter(|r| r["event"] == "done") {
        let (Some(detail), Some(commit)) = (row["detail"].as_str(), row["commit"].as_str()) else {
            continue;
        };
        let (feature, ids) = detail.split_once(' ').unwrap_or_default();
        for t in list(ids) {
            let (f, t) = l7r_base::names::own(feature, &t);
            if f == key && waited.contains(t) {
                last.insert(t.to_owned(), commit.to_owned());
            }
        }
    }
    let asked: Vec<&str> = last.values().map(String::as_str).collect();
    let base = if develop {
        super::branches::DEVELOP
    } else {
        super::branches::MAIN
    };
    let held = held_by(clone, &asked, base);
    last.retain(|_, c| !held.contains(c.as_str()));
    last
}

// IS A BUILDER'S TREE STARTED AT `develop`'s TIP (477 T61; `start-base`, 461 plan D18)? Then a wait is met by a commit `develop`
// holds, and by no commit origin/main alone holds: the handout stands at `develop`'s tip, nothing of main merged in (494 T83), so
// `develop` alone says what the tree a builder starts from holds - the test `make builder-brief`'s handout applies. WHY: on 2026-12-07 ~05:00Z
// `make builder-next` held 479 T03 and T04 (waits=T02) for T02's 84b1a1e7f6 not yet on origin/main, while `make builder-brief
// T=T03 F=479` handed out b3, which held it - each link of a chained feature waited a lane landing (hours). b3 stood at
// `staging`'s tip, not `develop`'s (develop first held 84b1a1e7f6 at dcb720b4e5, 05:00:13Z): T03's line names T02, whose done commit
// `staging` held and `develop` lacked, so its handout started there ([`super::staging_start::staging_start`]); such an entry's wait
// is met on `staging` too ([`staging_met`], lane-259 f329). Any other entry's commit on `staging` alone still waits (470 T19).
// A knob the record cannot give reads as `origin`, the stricter.
pub(super) fn develop_start(clone: &Path) -> bool {
    super::memo::knob_is(clone, l7r_lane::tiers::START_BASE, "develop")
}

// THE WAITS A `staging` START MEETS (477 T61, lane-259 f329): at `start-base` `develop` (`develop`), each entry some of whose
// waited-on tasks' `unlanded` done commits `staging` holds, and whose handout starts at `staging`'s tip
// ([`super::staging_start::staging_start`] gives a reason), by its line, with those tasks: the tree it starts from holds them, the
// test `make builder-brief` applies. Every other entry's staging-only commit still waits (470 T19). One rev-list over `staging`
// where anything is unlanded, a `staging_start` only for an entry waiting on such a commit.
pub(super) fn staging_met(
    clone: &Path,
    key: &str,
    entries: &[super::Entry],
    unlanded: &BTreeMap<String, String>,
    develop: bool,
) -> BTreeMap<usize, BTreeSet<String>> {
    if !develop || unlanded.is_empty() {
        return BTreeMap::new();
    }
    let asked: Vec<&str> = unlanded.values().map(String::as_str).collect();
    let held = held_by(clone, &asked, STAGING);
    entries
        .iter()
        .filter_map(|e| {
            let met: BTreeSet<String> = e
                .waits
                .iter()
                .filter(|t| unlanded.get(*t).is_some_and(|c| held.contains(c)))
                .cloned()
                .collect();
            (!met.is_empty() && super::staging_start::staging_start(clone, key, &e.tasks).is_some())
                .then_some((e.line, met))
        })
        .collect()
}

// The tasks an added line of a commit's diff opens as a box (`+- [ ] T<n> ...`) that no removed line held: the boxes a change
// filed, never one it edited.
#[must_use]
pub fn filed_in(diff: &str) -> Vec<String> {
    let ids = |mark: &'static str| {
        diff.lines()
            .filter_map(move |l| l.strip_prefix(mark))
            .filter_map(|l| l.split_whitespace().next())
            .filter(|id| is_task(id))
    };
    let had: BTreeSet<&str> = ids("-- [ ] ").collect();
    ids("+- [ ] ")
        .filter(|id| !had.contains(id))
        .map(str::to_owned)
        .collect()
}

// Where the queue reads a feature's `tasks.md` and `plan.md` at `hand-in-base` `staged`: where the brief reads a task's line
// (464 T144, T154).
pub const STAGING: &str = l7r_base::names::STAGING;

// THE QUEUE'S READING OF A SPEC FILE: `name` of the feature directory `dir` - at `hand-in-base`
// `staged` as [`STAGING`] holds it, where the coordinator files (`make file-staged`) and the brief reads (464 T144); else the
// clone's own file. The knob is read from the clone's switch record (no git call); "" where the file or the rev holds nothing.
// WHY [`STAGING`] (464 T154): 464 T61 read `develop`, so a task filed onto `staging` and not yet promoted was briefable but not
// offered - the brief and the policy disagreed (lane-43's tier review, f77); `staging` holds every line `develop` does.
#[must_use]
pub fn spec_text(dir: &Path, name: &str) -> String {
    let clone = &l7r_records::features::spec_dir::tree_of(dir).0;
    let staged = super::memo::knob_is(clone, l7r_lane::tiers::HAND_IN_BASE, "staged");
    // a task that is a file of its own is read with the feature's lists and plan (498 T07)
    let filed = task_view::adds_to(name);
    if !staged {
        let text = std::fs::read_to_string(dir.join(name)).unwrap_or_default();
        let files = if filed {
            task_view::of_dir(dir)
        } else {
            Vec::new()
        };
        return task_view::added(name, text, &files);
    }
    let feature = l7r_records::features::spec_dir::name(dir);
    let rel = format!("{feature}/{name}");
    let text = l7r_records::features::spec_dir::blobs(clone, STAGING, &[rel])
        .into_values()
        .find_map(|t| t)
        .unwrap_or_default();
    let files = if filed {
        task_view::of_named(clone, STAGING, &feature)
    } else {
        Vec::new()
    };
    task_view::added(name, text, &files)
}

// GUARD_EDIT_OK: feature 477 T22 - the archived tasks read where tasks.md is, so a box staging archived is never "no box"
// THE QUEUE'S READING OF A FEATURE'S ARCHIVED TASKS (477 T22): `tasks-done.md` of `dir`, its parts too, from where [`spec_text`]
// reads `tasks.md` - at `staged` as [`STAGING`] holds it, else the clone's own ([`l7r_records::features::tasks::done_text`]). WHY: the
// queue read `staging`'s tasks.md beside the clone's tasks-done.md, so between a landing's tick on `staging` and the coordinator's
// tree taking it the ticked box stood in neither: 476 T60 read "waiting on T12 (no box of 476's ...)" on 2026-12-06, T12 landed.
#[must_use]
pub fn done_text(dir: &Path) -> String {
    let clone = &l7r_records::features::spec_dir::tree_of(dir).0;
    let staged = super::memo::knob_is(clone, l7r_lane::tiers::HAND_IN_BASE, "staged");
    if !staged {
        return l7r_records::features::tasks::done_text(dir).unwrap_or_default();
    }
    l7r_records::features::tasks::done_text_at(
        clone,
        STAGING,
        &l7r_records::features::spec_dir::name(dir),
    )
}

// [`spec_text`] of `name` for each of the feature directories `dirs` of one clone, in their order: at `staged` every file read by
// ONE `git cat-file --batch` (472 T12: `unqueued::features` asked a `git show` of each of some 330 specs, three times a ranking -
// 990 of a `make builder-next`'s 1,118 git starts, observed 2026-12-01 by a git shim on PATH logging every call).
#[must_use]
pub fn spec_texts(dirs: &[std::path::PathBuf], name: &str) -> Vec<String> {
    let Some(first) = dirs.first() else {
        return Vec::new();
    };
    let clone = &l7r_records::features::spec_dir::tree_of(first).0;
    let staged = super::memo::knob_is(clone, l7r_lane::tiers::HAND_IN_BASE, "staged");
    if !staged {
        return dirs
            .iter()
            .map(|d| {
                if name == l7r_records::features::tasks::OPEN {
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
    let read = l7r_records::features::spec_dir::blobs(clone, STAGING, &rels);
    // GUARD_EDIT_OK: 477 T330 a rolled-over tasks.md read whole, the parts it lists in one more call
    let texts: Vec<String> = rels
        .iter()
        .map(|r| read.get(r).cloned().flatten().unwrap_or_default())
        .collect();
    if name != l7r_records::features::tasks::OPEN {
        return texts;
    }
    let parts: Vec<String> = rels
        .iter()
        .zip(&texts)
        .flat_map(|(r, t)| {
            let feature = r.split('/').next().unwrap_or_default().to_owned();
            l7r_records::features::archive::tasks_parts::listed(t)
                .into_iter()
                .map(move |p| format!("{feature}/{p}"))
        })
        .collect();
    let more = l7r_records::features::spec_dir::blobs(clone, STAGING, &parts);
    let features: Vec<&str> = rels.iter().filter_map(|r| r.split('/').next()).collect();
    let files = task_view::of_names(clone, STAGING, &features);
    features
        .iter()
        .zip(texts)
        .zip(files)
        .map(|((feature, t), files)| {
            let lists = l7r_records::features::archive::tasks_parts::full_with(&|n| {
                if n == name {
                    Some(t.clone())
                } else {
                    more.get(&format!("{feature}/{n}")).cloned().flatten()
                }
            });
            task_view::added(name, lists, &files)
        })
        .collect()
}

pub(super) fn git_ok(clone: &Path, args: &[&str]) -> Option<String> {
    // its start retried (462 T647)
    let o = l7r_base::spawn::output(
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

// D21 STEP 3'S RULES (ii) AND (iii) FOR THE QUEUE (461 T136): the feature's tasks whose newest hand-in is ejected (with its repair),
// and the boxes each ejected hand-in of the feature filed, waiting on its task until that task is ticked or a later hand-in of it
// (the repair's), not itself ejected, is an ancestor of `develop` - "on `develop`" read by ancestry, the hand-in commit being the
// one `staging` took (D17) and `develop` moved to; with no `develop` (the origin setting) the repair's landing ticks the task. The
// lane's and the pool's logs read once; a git call an ejected hand-in, and none where the lane's log names no ejection.
pub(super) fn ejections(
    clone: &Path,
    reads: &Reads,
    dir: &Path,
    key: &str,
    ticked: &BTreeSet<String>,
) -> (BTreeMap<String, String>, BTreeMap<String, String>) {
    let (mut ejected, mut filed) = (BTreeMap::new(), BTreeMap::new());
    let (lane, all) = (&reads.lane, &reads.all);
    if !lane.iter().any(|l| l["event"] == "eject") {
        return (ejected, filed);
    }
    // each hand-in with its tasks of this feature, each read by its own feature (464 T129 f71): a repair spanning features
    // (`462 T621,464:T82`) is 464's T82's hand-in, so it answers that ejection; a hand-in with none is not ours
    let mine = |h: &l7r_lane::lane_log::HandIn| -> Vec<String> {
        h.owned()
            .into_iter()
            .filter(|(f, _)| f == key)
            .map(|(_, t)| t)
            .collect()
    };
    let ours: Vec<(&l7r_lane::lane_log::HandIn, Vec<String>)> = all
        .iter()
        .map(|h| (h, mine(h)))
        .filter(|(_, ts)| !ts.is_empty())
        .collect();
    // 464 T97: a hand-in whose repair `make repair-moot` answered - its change already on origin/main - is ejected no more; nor
    // (465 T04) one whose repair's done commit is on origin/main, an integrate repair's, which hands nothing in to the lane
    // 472 T12: every such commit asked once a ranking ([`Reads::on_main`]), not a `git merge-base` each
    // 470 T135: every lane line naming a commit read through the index (its 7-byte key, which `moot`'s commits, all read ejected
    // first, have), never the whole log a hand-in; the repair's answers gathered once a ranking
    let index = reads.mentions();
    let moot = |c: &str| {
        index
            .lines(c, lane)
            .rev()
            .find(|l| l["event"] == "eject" && l["change"].as_str() == Some(c))
            .and_then(|l| l["repair"].as_str())
            .is_some_and(|r| reads.answered(clone, r))
    };
    // GUARD_EDIT_OK: feature 477 T257 - each task's newest hand-in found once from the feature's own, its ejection's rule unchanged
    // 477 T257: a task's newest hand-in is the newest of `ours` naming it (`ours` holds every hand-in naming a task of this feature,
    // in the pool's order), found once a task here, where `ejected_task` searched every hand-in of the pool once a task a hand-in
    let mut newest: BTreeMap<&str, &l7r_lane::lane_log::HandIn> = BTreeMap::new();
    for (h, tasks) in &ours {
        for t in tasks {
            newest.insert(t, h);
        }
    }
    for (t, h) in newest {
        if let Some(repair) = index.ejected_repair(&h.commit, lane) {
            if !moot(&h.commit) {
                ejected.insert(t.to_owned(), repair);
            }
        }
    }
    let tasks_md = format!(
        "{}/tasks.md",
        l7r_records::features::lookup::place_of(dir).1
    );
    // each ejected hand-in with its first unticked task and that task's newest hand-in; then whether `develop` holds each newest
    // that could answer it, asked in one [`held_by`] (472 T12), not a `git merge-base` each
    let waiting: Vec<_> = ours
        .iter()
        .filter(|(h, _)| index.ejected(&h.commit, lane) && !moot(&h.commit))
        .filter_map(|(h, tasks)| {
            let task = tasks.iter().find(|t| !ticked.contains(*t))?;
            let newest = ours
                .iter()
                .rev()
                .find(|(_, ts)| ts.contains(task))
                .map_or(h.commit.as_str(), |(o, _)| o.commit.as_str());
            let could = newest != h.commit && !index.ejected(newest, lane);
            Some((h, tasks, task, newest, could))
        })
        .collect();
    let asked: Vec<&str> = waiting.iter().filter(|w| w.4).map(|w| w.3).collect();
    let on_develop = held_by(clone, &asked, "refs/heads/develop");
    for (h, tasks, task, newest, could) in waiting {
        if could && on_develop.contains(newest) {
            continue;
        }
        let diff =
            git_ok(clone, &["show", "--format=", &h.commit, "--", &tasks_md]).unwrap_or_default();
        for f in filed_in(&diff).into_iter().filter(|f| !tasks.contains(f)) {
            filed.entry(f).or_insert_with(|| task.clone());
        }
    }
    (ejected, filed)
}

// THE OPEN PERFORMANCE TASKS OF THE READY ENTRIES (FR-013): a task whose open box carries the `[perf]` tag after its id, or whose
// plan section opens with the checklist `make task-add PERF=1` writes - `perf::performance`, the one test `make
// task-start` and the Stop hook's next task already ask. FR-013's measurement clause (work that measures where the time goes)
// is read through that tag, which such tasks carry (T08-T11, T22, T53), never from an entry's kind: a `measurement` entry may
// measure a correctness question. Asked of READY entries only, the plan read once, so a Stop pays for no other box.
pub(super) fn perf_of(
    dir: &Path,
    entries: &[Entry],
    states: &[State],
    f: &Facts,
) -> BTreeSet<String> {
    let ready = entries
        .iter()
        .zip(states)
        .filter(|(_, s)| **s == State::Ready);
    let tasks: BTreeSet<&String> = ready.flat_map(|(e, _)| &e.tasks).collect();
    let mut plan = None;
    let mut out = BTreeSet::new();
    for t in tasks {
        let Some(title) = f.open.get(t) else {
            continue;
        };
        // the whole plan, its rolled-over parts too (477 T329)
        let text =
            plan.get_or_insert_with(|| l7r_records::features::archive::plan_parts::full(dir));
        if crate::builder_queue::perf::performance(t, title, text) {
            out.insert(t.clone());
        }
    }
    out
}

#[cfg(test)]
mod tests;
