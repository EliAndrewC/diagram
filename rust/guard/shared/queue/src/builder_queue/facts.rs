// The facts a queue's states are computed from.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;

use serde_json::Value;

use super::{list, Entry, Facts, State};
use l7r_records::features::task_view;
use l7r_text::builder_pool::Tree;
use l7r_text::py_text::is_task;

// A feature directory's key: the number its name opens with.
pub(super) fn key_of(dir: &Path) -> String {
    l7r_text::names::key_of(&dir.file_name().unwrap_or_default().to_string_lossy())
}

// The repairs answered moot, and each repair's `done` commits ([`Reads`]' `answered`).
type Answered = (BTreeSet<String>, BTreeMap<String, Vec<String>>);

// A `done` line of the pool's log as one feature's board asks it ([`Reads`]' `dones`): its tasks of that feature, and the entry it
// names (`"entry": k`), none where it names none, and whether its commit is a build half's hand-in ([`facts_in`]'s `halves`).
type Done = (Vec<String>, Option<usize>, bool);

// THE READS EVERY BOARD OF A RANKING SHARES: the pool's log, the lane's log, the hand-ins and the done refs, read once a ranking, and
// which repair-answering commits `origin/main` holds, asked once and only where a board asks it. A ranking makes a board of every
// queue, the logs run to megabytes, and each question of a commit is a git start, so boards that read for themselves are slow.
pub struct Reads {
    // the logs as the pool-idle Stop's one reading parsed them ([`l7r_lane::lane_wake::Reading::logs`]), shared
    pool: std::sync::Arc<l7r_lane::lane_log::tail::Rows>,
    lane: std::sync::Arc<l7r_lane::lane_log::tail::Rows>,
    all: Vec<l7r_lane::lane_log::HandIn>,
    fix_ups: Vec<l7r_lane::lane_log::HandIn>,
    // The done-ref names `<feature>-<task>` the hand-in refs stand for, done refs and task branches ([`l7r_lane::task_refs::read`]); a
    // read that failed, none.
    pub refs: BTreeSet<String>,
    on_develop: std::cell::OnceCell<BTreeSet<String>>,
    // The lane's log by the commits its lines name ([`l7r_lane::lane_log::Mentions`]), built the first time a board asks.
    index: std::cell::OnceCell<l7r_lane::lane_log::Mentions>,
    // The repairs a `moot` line answers and each repair's `done` commits, from the pool's log in one pass the first time a board asks
    // ([`l7r_lane::lane_log::moots`], [`l7r_lane::lane_log::answers`]).
    answered: std::cell::OnceCell<Answered>,
    // The pool log's `done` lines by the features of their tasks ([`l7r_text::names::own`]), in the log's order, read the first time a
    // board asks: splitting every line of the log for each board was a fifth of a ranking's work, and passing over every line for
    // each a fortieth.
    dones: std::cell::OnceCell<HashMap<String, Vec<Done>>>,
    // Each spec file read ([`Reads::spec`]), by its path in the clone: a ranking asks for one feature's `tasks.md` and `plan.md`
    // several times, and at `staged` each read is a git start.
    texts: std::cell::RefCell<BTreeMap<std::path::PathBuf, String>>,
    // The git common directory, where a lane wait's repair entries are read ([`super::lane::all`]).
    pub(super) common: std::path::PathBuf,
    // The lane's batches, in the cell the reading read over shares ([`l7r_lane::lane_wake::Reading::batches_cell`]).
    batches: std::rc::Rc<std::cell::OnceCell<Vec<l7r_lane::lane_log::Batch>>>,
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
    pub fn over(clone: &Path, read: &l7r_lane::lane_wake::Reading) -> Self {
        let (lane, pool) = read.logs();
        let all = read.hand_ins().to_vec();
        let refs = l7r_lane::task_refs::read(clone)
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
            on_develop: std::cell::OnceCell::new(),
            index: std::cell::OnceCell::new(),
            answered: std::cell::OnceCell::new(),
            dones: std::cell::OnceCell::new(),
            texts: std::cell::RefCell::default(),
            common: read.common().to_path_buf(),
            batches: read.batches_cell(),
        }
    }

    // The lane's batches ([`l7r_lane::lane_log::batches`]), formed at the first ask of this or the reading it was read over.
    pub(super) fn batches(&self) -> &[l7r_lane::lane_log::Batch] {
        self.batches
            .get_or_init(|| l7r_lane::lane_log::batches(&self.lane))
    }

    // The lane's log, as read once a ranking.
    pub(super) fn lane(&self) -> &[Value] {
        &self.lane
    }

    // The pool's log, as read once a ranking.
    pub(super) fn pool(&self) -> &[Value] {
        &self.pool
    }

    // Whether the repair `r` is answered: a `moot` line of the pool's log answers it ([`l7r_lane::lane_log::mooted`]), or a `done`
    // line answering it names a commit `develop` holds ([`l7r_lane::lane_log::answered_on_main`]) - their rules, over the pool's
    // log gathered once a ranking, since a pass of it for each ejected hand-in is a large part of a ranking's work.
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
                    .is_some_and(|cs| cs.iter().any(|c| self.on_develop(clone, c))))
    }

    // The pool log's `done` lines that name a task of the feature keyed `key`, all read once a ranking ([`Reads`]' `dones`).
    fn dones(&self, key: &str) -> &[Done] {
        let by = self.dones.get_or_init(|| {
            // the build halves' hand-in commits, their kinds folded from the briefs (the pool's reading keeps no brief line)
            let halves: BTreeSet<&str> = self
                .all
                .iter()
                .filter(|h| h.build_half)
                .map(|h| h.commit.as_str())
                .collect();
            let mut by: HashMap<String, Vec<Done>> = HashMap::new();
            for row in self.pool.iter().filter(|row| row["event"] == "done") {
                let half = row["commit"].as_str().is_some_and(|c| halves.contains(c));
                let detail = row["detail"].as_str().unwrap_or_default();
                let (feature, ids) = detail.split_once(' ').unwrap_or_default();
                // each task read by its own feature: `472 472:T26,470:T27` is 472's T26 and 470's T27, never a T27 of 472's
                let mut tasks: BTreeMap<&str, Vec<String>> = BTreeMap::new();
                let ids = list(ids);
                for (f, t) in ids.iter().map(|t| l7r_text::names::own(feature, t)) {
                    tasks.entry(f).or_default().push(t.to_owned());
                }
                let entry = row["entry"].as_u64().and_then(|k| usize::try_from(k).ok());
                for (f, tasks) in tasks {
                    by.entry(f.to_owned())
                        .or_default()
                        .push((tasks, entry, half));
                }
            }
            by
        });
        by.get(key).map_or(&[], Vec::as_slice)
    }

    // The lane's log indexed by commit, built once a ranking.
    fn mentions(&self) -> &l7r_lane::lane_log::Mentions {
        self.index
            .get_or_init(|| l7r_lane::lane_log::Mentions::new(&self.lane))
    }

    // The pool's hand-ins, as the reading read them ([`l7r_lane::lane_wake::Reading::hand_ins`]).
    pub(super) fn hand_ins(&self) -> &[l7r_lane::lane_log::HandIn] {
        &self.all
    }

    // The pool's hand-ins and fix-ups ([`l7r_lane::lane_log::hand_ins_and_fix_ups`]) from the reading's fold of the pool's done
    // lines ([`l7r_lane::lane_wake::Reading::done_lines`]), for the owed tick.
    pub(super) fn fix_ups(&self) -> Vec<l7r_lane::lane_log::HandIn> {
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

    // [`done_text`] of the feature directory `dir`, read once a ranking, kept beside the spec files under its path.
    pub fn done(&self, dir: &Path) -> String {
        let at = dir.join(l7r_records::features::tasks::DONE);
        if let Some(t) = self.texts.borrow().get(&at) {
            return t.clone();
        }
        let text = done_text(dir);
        self.texts.borrow_mut().insert(at, text.clone());
        text
    }

    // Reads `tasks.md`, `plan.md` and the archived tasks of each of the feature directories `dirs` (of one clone) not yet read, at
    // `staged` in a few `git cat-file --batch` calls whatever the number of features ([`l7r_records::features::spec_dir::blobs`]), so a
    // later [`Reads::spec`] or [`Reads::done`] of them starts no git. Elsewhere nothing: the clone's own files are read as asked, no
    // git started.
    pub fn preload(&self, dirs: &[std::path::PathBuf]) {
        let Some(first) = dirs.first() else {
            return;
        };
        let clone = &l7r_records::features::spec_dir::tree_of(first).0;
        if !super::memo::knob_is(clone, l7r_lane_facts::knobs::HAND_IN_BASE, "staged") {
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
        // each feature's archived tasks beside its tasks.md, `done_text_at`'s two reads made once for every feature: the flat file
        // and the archive's index here, then the parts the indexes name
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
        let mut read = l7r_records::features::spec_dir::blobs(clone, STAGING, &rels);
        let names: Vec<&str> = asked.iter().map(|(_, r)| r.as_str()).collect();
        let own_texts = l7r_records::features::spec_dir::handed(&mut read, &names);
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
            let text = l7r_records::features::tasks::joined(
                &l7r_records::features::archive::text(&both, done),
                &task_view::lines(own, false),
            );
            texts.insert(at.clone(), text);
        }
        drop((texts, read, more));
        self.preload_parts(clone, dirs);
    }

    // The parts of each of `dirs`' rolled-over `tasks.md` and `plan.md` ([`l7r_records::features::archive::tasks_parts`],
    // [`l7r_records::features::archive::plan_parts`]) not yet read, read at `staging` by one `git cat-file --batch` a round - a round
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
            let mut read = l7r_records::features::spec_dir::blobs(clone, STAGING, &rels);
            let own = l7r_records::features::spec_dir::handed(&mut read, &rels);
            let texts = own.into_iter().map(Option::unwrap_or_default);
            let ats = asked.iter().map(|(at, _)| at.clone());
            self.texts.borrow_mut().extend(ats.zip(texts));
        }
    }

    // Whether `develop` holds `c`, a commit of a `done` line answering a repair: every such commit asked in one
    // [`held_by`] the first time, none where no board asks.
    fn on_develop(&self, clone: &Path, c: &str) -> bool {
        self.on_develop
            .get_or_init(|| {
                let asked: Vec<&str> = self
                    .pool
                    .iter()
                    .filter(|l| l["event"] == "done" && l["repair_of"].as_str().is_some())
                    .filter_map(|l| l["commit"].as_str())
                    .collect();
                held_by(clone, &asked, l7r_os::work_base::of(clone))
            })
            .contains(c)
    }
}

// THOSE OF `commits` THAT `rev` HOLDS (an ancestor of it, or it), as `git merge-base --is-ancestor` reads each, in two git calls
// whatever their count: `rev-list --no-walk` names the commits the clone has (a name it cannot read is held by nothing, as
// `--is-ancestor` refuses it), then `rev-list` of those commits `--not` the rev names the ones `rev` lacks. A `rev` git cannot read
// holds none: `--ignore-missing` drops it, so every commit reads as lacking. Each is returned as it was asked.
pub(super) fn held_by(clone: &Path, commits: &[&str], rev: &str) -> BTreeSet<String> {
    held_by_each(clone, &[(rev, commits.to_vec())])
        .pop()
        .unwrap_or_default()
}

// [`held_by`] for several revs, each with its own commits, in one more git call a rev: the commits the clone has are named by ONE
// `rev-list --no-walk` over every rev's asks, then one `rev-list` a rev names those it lacks. Each rev's held set in `asks`' order.
pub(super) fn held_by_each(clone: &Path, asks: &[(&str, Vec<&str>)]) -> Vec<BTreeSet<String>> {
    let run = |head: &[&str], tail: &[&str]| {
        let args: Vec<&str> = head.iter().chain(tail).copied().collect();
        git_ok(clone, &args).unwrap_or_default()
    };
    let mut seen: HashSet<&str> = HashSet::new();
    let all = asks.iter().flat_map(|(_, cs)| cs.iter().copied());
    let every: Vec<&str> = all.filter(|c| !c.is_empty() && seen.insert(c)).collect();
    let known = if every.is_empty() {
        String::new()
    } else {
        run(&["rev-list", "--no-walk", "--ignore-missing"], &every)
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
            let lacks = run(
                &["rev-list", "--ignore-missing", "--not", rev, "--not"],
                &mine.iter().copied().collect::<Vec<_>>(),
            );
            let lacks: BTreeSet<&str> = lacks.lines().collect();
            // in order, the ones a name opens stand together from where the name itself would
            let held: BTreeSet<&str> = mine.into_iter().filter(|k| !lacks.contains(k)).collect();
            let of = |c: &str| held.range(c..).next().is_some_and(|k| k.starts_with(c));
            let kept = asked.into_iter().filter(|c| of(c));
            kept.map(str::to_owned).collect()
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
    // a ticked box is in `tasks.md` until the tick archives it to `tasks-done.md`, where nearly every landed task is; tasks.md read
    // whole, a rolled-over one's parts too, and once, since at `staged` each read is a git start
    let open_md =
        l7r_records::features::archive::tasks_parts::full_with(&|n| Some(reads.spec(dir, n)));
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
    let (mut dones, mut named): (BTreeMap<String, usize>, Vec<_>) = (BTreeMap::new(), Vec::new());
    let mut halves: BTreeMap<String, usize> = BTreeMap::new();
    for (tasks, entry, half) in reads.dones(&key) {
        match entry.filter(|k| *k > 0) {
            Some(k) => named.push((tasks.clone(), k)),
            None => {
                for t in tasks {
                    if *half {
                        *halves.entry(t.clone()).or_default() += 1;
                    }
                    *dones.entry(t.clone()).or_default() += 1;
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
        jobs_max: Some(l7r_lane_facts::knobs::jobs_max_at(clone)),
        promoted: ticked.clone(), // the one record where hand-ins do not go to `staging`; the board reads develop's where they do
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
        gm_asked: BTreeMap::new(),
        lane: BTreeMap::new(),
        days: BTreeMap::new(),
        elsewhere: BTreeMap::new(),
    }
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

// PROCESS: TASK_TICK_BRANCH.waits_read_develop
// A WAIT READS ITS TASK'S BOX ON `develop`: the tasks of the feature at `dir` whose boxes [`super::branches::DEVELOP`] holds ticked,
// in its `tasks.md` (its rolled-over parts too) or its archive - at `hand-in-base` `staged`, where the queue's other reads are
// `staging`'s ([`spec_text`]); elsewhere `ticked`, the clone's own files being the one record. Read only where `waits` (some entry
// of the queue names a `waits=`): ONE `git cat-file --batch` for `tasks.md`, the archive's index and its flat file, one more for the
// parts they name; none where nothing is waited on (then empty). A `develop` git cannot read holds no box, so no wait is met
// by its box (the safe side). WHY: a hand-in ticks its box on `staging`, so a wait read there would be met before the correctness
// tier promoted the work; the open boxes the queue offers stay `staging`'s, so a task handed in is not offered again.
pub(super) fn promoted(
    clone: &Path,
    dir: &Path,
    ticked: &BTreeSet<String>,
    waits: bool,
) -> BTreeSet<String> {
    if !super::memo::knob_is(clone, l7r_lane_facts::knobs::HAND_IN_BASE, "staged") {
        return ticked.clone();
    }
    if !waits {
        return BTreeSet::new();
    }
    let what = format!("promoted of {}", l7r_records::features::spec_dir::name(dir));
    let read = |at: &str| promoted_text(clone, at, dir);
    // asked of every queue at each ranking, and moved only as `develop` is
    ticked_in(&l7r_records::features::tasks::listed::of_root(
        clone,
        super::branches::DEVELOP,
        &what,
        read,
    ))
}

// The text [`promoted`] reads its boxes in, `develop` read at `at`.
fn promoted_text(clone: &Path, at: &str, dir: &Path) -> String {
    let open = l7r_records::features::tasks::OPEN;
    let (done, index) = (
        l7r_records::features::tasks::DONE,
        l7r_records::features::archive::INDEX,
    );
    let spec = l7r_records::features::spec_dir::name(dir);
    let at_develop = |rels: &[String]| {
        let rels: Vec<String> = rels.iter().map(|r| format!("{spec}/{r}")).collect();
        l7r_records::features::spec_dir::blobs(clone, at, &rels)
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
    let files = task_view::of_named(clone, at, &spec);
    let filed = task_view::lines(&files, false);
    open_md + "\n" + &l7r_records::features::archive::text(&both, done) + "\n" + &filed
}

// A WAIT ENDS ON THE START BASE, NOT AT THE HAND-IN: of `waited` (the tasks some entry's `waits=` names whose box is not ticked where a
// wait reads it), each whose LAST `done` line of the pool's log carrying a commit - a repair's after the change it repairs - names a
// commit that is not an ancestor of origin/main ([`super::branches::MAIN`]), or of `develop` where `develop` says the start base is
// `develop` ([`develop_start`]), with that commit. WHY: the done ref goes at the carry onto `staging`, so by the refs alone a task would be
// offered while the work it waits on still stood in the lane. Each task's feature read by [`l7r_text::names::own`] (`9 T1,451:T3` is
// 451's T3). A commit the clone lacks, or a base it cannot read, is not on it: the line waits (the safe side), naming the commit.
// Every waited commit is asked in one [`held_by`]; no git call where nothing is waited on.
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
            let (f, t) = l7r_text::names::own(feature, &t);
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

// IS A BUILDER'S TREE STARTED AT `develop`'s TIP (the knob `start-base`)? Then a wait is met by a commit `develop` holds, and by no
// commit origin/main alone holds: the handout stands at `develop`'s tip, nothing of main merged in, so `develop` alone says what the
// tree a builder starts from holds - the test `make builder-brief`'s handout applies. Read against origin/main, each link of a
// chained feature would wait hours for a lane landing. An entry whose handout starts at `staging`'s tip
// ([`super::staging_start::staging_start`]) has its wait met on `staging` too ([`staging_met`]); any other entry's commit on `staging`
// alone still waits. A knob the record cannot give reads as `origin`, the stricter.
pub(super) fn develop_start(clone: &Path) -> bool {
    super::memo::knob_is(clone, l7r_lane::tiers::START_BASE, "develop")
}

// THE WAITS A `staging` START MEETS: at `start-base` `develop` (`develop`), each entry some of whose waited-on tasks' `unlanded` done
// commits `staging` holds, and whose handout starts at `staging`'s tip ([`super::staging_start::staging_start`] gives a reason), by its
// line, with those tasks: the tree it starts from holds them, the test `make builder-brief` applies. Every other entry's
// staging-only commit still waits. One git reading of `staging` where anything is unlanded, a `staging_start` only for an entry
// waiting on such a commit.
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

// Where the queue reads a feature's `tasks.md` and `plan.md` at `hand-in-base` `staged`: where the brief reads a task's line.
pub const STAGING: &str = l7r_text::names::STAGING;

// THE QUEUE'S READING OF A SPEC FILE: `name` of the feature directory `dir` - at `hand-in-base` `staged` as [`STAGING`] holds it,
// where the coordinator files (`make file-staged`) and the brief reads; else the clone's own file. The knob is read from the clone's
// switch record (no git call); "" where the file or the rev holds nothing. WHY [`STAGING`] and not `develop`: a task filed onto
// `staging` and not yet promoted can be briefed, so read from `develop` the policy would not offer it; `staging` holds every line
// `develop` does.
#[must_use]
pub fn spec_text(dir: &Path, name: &str) -> String {
    let clone = &l7r_records::features::spec_dir::tree_of(dir).0;
    let staged = super::memo::knob_is(clone, l7r_lane_facts::knobs::HAND_IN_BASE, "staged");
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

// THE QUEUE'S READING OF A FEATURE'S ARCHIVED TASKS: `tasks-done.md` of `dir`, its parts too, from where [`spec_text`] reads
// `tasks.md` - at `staged` as [`STAGING`] holds it, else the clone's own ([`l7r_records::features::tasks::done_text`]). WHY THE SAME
// PLACE: between a landing's tick on `staging` and the coordinator's tree taking it, a ticked box read from `staging`'s tasks.md and
// the clone's tasks-done.md stands in neither, and a wait on it reads as a task with no box.
#[must_use]
pub fn done_text(dir: &Path) -> String {
    let clone = &l7r_records::features::spec_dir::tree_of(dir).0;
    let staged = super::memo::knob_is(clone, l7r_lane_facts::knobs::HAND_IN_BASE, "staged");
    if !staged {
        return l7r_records::features::tasks::done_text(dir).unwrap_or_default();
    }
    l7r_records::features::tasks::done_text_at(
        clone,
        STAGING,
        &l7r_records::features::spec_dir::name(dir),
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
    let clone = &l7r_records::features::spec_dir::tree_of(first).0;
    let staged = super::memo::knob_is(clone, l7r_lane_facts::knobs::HAND_IN_BASE, "staged");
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
    // a rolled-over tasks.md read whole, the parts it lists in one more call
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
    // spawned through the helper that tries a failed start again
    let o = l7r_os::spawn::output(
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

// THE EJECTED HAND-INS AS THE QUEUE READS THEM: the feature's tasks whose newest hand-in is ejected (with its repair), and the boxes
// each ejected hand-in of the feature filed, waiting on its task until that task is ticked or a later hand-in of it (the repair's),
// not itself ejected, is an ancestor of `develop` - "on `develop`" read by ancestry, the hand-in commit being the one `staging` took
// and `develop` moved to; with no `develop` (the origin setting) the repair's landing ticks the task. One `git show` for each
// ejected hand-in still waiting, beside the batched ancestry reads; none where the lane's log names no ejection.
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
    // each hand-in with its tasks of this feature, each read by its own feature: a repair spanning features (`462 T621,464:T82`) is
    // 464's T82's hand-in, so it answers that ejection; a hand-in with none is not ours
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
    // a hand-in whose repair `make repair-moot` answered - its change already on origin/main - is ejected no more; nor one whose
    // repair's done commit is on origin/main, an integrate repair's, which hands nothing in to the lane.
    // The lane's lines naming a commit are read through the index, never the whole log for each hand-in; its key is a commit's
    // first seven characters, which every hand-in's commit has
    let index = reads.mentions();
    let moot = |c: &str| {
        index
            .lines(c, lane)
            .rev()
            .find(|l| l["event"] == "eject" && l["change"].as_str() == Some(c))
            .and_then(|l| l["repair"].as_str())
            .is_some_and(|r| reads.answered(clone, r))
    };
    // a task's newest hand-in is the last of `ours` naming it (`ours` holds every hand-in naming a task of this feature, in the
    // pool's order), found in one pass here: a search of the pool's hand-ins for each task and hand-in is slow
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
    // where a hand-in files a task: the list, its parts and the tasks' own files
    let place = l7r_records::features::lookup::place_of(dir).1;
    let filed_at = if l7r_records::features::lookup::is_home_dir(dir) {
        l7r_records::features::task_diff::STANDALONE_FILES.map(str::to_owned)
    } else {
        ["tasks.md", "tasks/"].map(|f| format!("{place}/{f}"))
    };
    // each ejected hand-in with its first unticked task and that task's newest hand-in; then whether `develop` holds each newest
    // that could answer it, asked in one [`held_by`]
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
        let mut args = vec!["show", "--no-renames", "--format=", &h.commit, "--"];
        args.extend(filed_at.iter().map(String::as_str));
        let diff = git_ok(clone, &args).unwrap_or_default();
        for f in filed_in(&l7r_records::features::task_diff::as_lines(&diff))
            .into_iter()
            .filter(|f| !tasks.contains(f))
        {
            filed.entry(f).or_insert_with(|| task.clone());
        }
    }
    (ejected, filed)
}

// THE OPEN PERFORMANCE TASKS OF THE READY ENTRIES: a task whose open box carries the `[perf]` tag after its id, or whose plan section
// opens with the checklist `make task-add PERF=1` writes - `perf::performance`, the one test `make task-start` and the Stop hook's
// next task also ask. Work that measures where the time goes is known by that tag, never by an entry's kind: a `measurement` entry
// may measure a correctness question. Asked of READY entries only, the plan read once, so a Stop pays for no other box.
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
        // the whole plan, its rolled-over parts too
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
