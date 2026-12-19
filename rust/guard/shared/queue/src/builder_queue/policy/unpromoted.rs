// A TASK WHOSE LINE ITS TREE'S START LACKS (468 T186): at `start-base` `develop` a handout's tree starts at `develop`'s tip, but the
// ranking reads a task's line where it is filed (`staging` at `hand-in-base` `staged`, 464 T154) - so on 2026-12-05 12:40Z `make
// builder-next` offered 468 T184 and 463 T163, filed onto `staging` by `make file-staged`, and 13:2xZ 463 T164, written by 463
// T033's hand-in 0adcdaa3ff, and the first two were briefed into trees at `develop` 830279cbed lacking their lines, then released
// and briefed again by hand. Such work is passed over ([`held_back`]) with its wait named ([`wait`]) until the correctness tier
// promotes `staging` onto `develop`, unless its tree starts at `staging`'s tip (468 T49, [`super::super::staging_start`]), which
// holds its line. A lane repair is never held: its entry is the lane's own, briefed with where to read its line.
// GUARD_EDIT_OK: feature 468 T186 - a new operation: work whose line develop lacks, at start-base develop, passed over with its wait

use std::collections::BTreeSet;
use std::path::Path;

use super::super::facts::git_ok;
use super::super::staging_start::{staging_start, subject_tasks, task_line, DEVELOP, STAGING};
use super::passed::Passed;
use super::{Ground, Source, Work};

// Each piece of `out` (not a lane repair) one of whose tasks' lines `develop` lacks, at `start-base` `develop` with `develop`
// standing, dropped and said in `passed` with its wait - unless its tree starts at `staging`'s tip ([`staging_start`]).
pub(super) fn held_back(out: &mut Vec<Work>, g: &Ground, passed: &mut Vec<Passed>) {
    let common = super::super::common_of(g.clone);
    if !matches!(
        l7r_lane::tiers::start_base(&common),
        Ok(l7r_lane::tiers::Start::Develop)
    ) {
        return;
    }
    // no develop: the handout refuses on its own (`builder_tree/base.rs`), so nothing is held back here for it
    if git_ok(
        g.clone,
        &[
            "rev-parse",
            "-q",
            "--verify",
            &format!("{DEVELOP}^{{commit}}"),
        ],
    )
    .is_none()
    {
        return;
    }
    let mut keys: Vec<&str> = out
        .iter()
        .filter(|w| !matches!(w.source, Source::Repair(_)))
        .map(|w| w.key.as_str())
        .collect();
    keys.sort_unstable();
    keys.dedup();
    let mut develop = l7r_records::features::tasks::TextsAt::new(g.clone, DEVELOP);
    develop.prefetch(&keys);
    let staged = Staged::read(g.clone);
    let mut kept = Vec::with_capacity(out.len());
    for w in out.drain(..) {
        if matches!(w.source, Source::Repair(_)) {
            kept.push(w);
            continue;
        }
        let on = develop.get(&w.key);
        let lacking = w.tasks.iter().find(|t| task_line(on, t).is_none()).cloned();
        // 477 T155: a line develop holds that names a target only staging holds waits for that hand-in's promotion
        let why = match lacking {
            Some(t) => (staging_start(g.clone, &w.key, &w.tasks).is_none())
                .then(|| wait(g.clone, &w.key, &t)),
            None => w.tasks.iter().find_map(|t| {
                let line = task_line(on, t)?;
                staged.wait(g.clone, &w.key, &w.tasks, &line)
            }),
        };
        match why {
            Some(why) => passed.push(Passed {
                name: w.name(),
                why,
            }),
            None => kept.push(w),
        }
    }
    *out = kept;
}

// The Makefile's targets at `rev` in `clone`, none where it cannot be read.
// Read once while a ranking's memo stands ([`super::super::memo`], 477 T257): a pool-idle Stop showed each rev's Makefile four
// times (`known` twice, [`Staged::read`] twice; a git shim on PATH, 2026-12-09).
// GUARD_EDIT_OK: feature 477 T257 - the Makefile's targets at a rev read once a ranking's memo
fn targets_at(clone: &Path, rev: &str) -> BTreeSet<String> {
    super::super::memo::kept("makefile-targets", &clone.join(rev), || {
        l7r_lane::builder_brief::targets(
            &git_ok(clone, &["show", &format!("{rev}:Makefile")]).unwrap_or_default(),
        )
    })
}

// THE TARGETS A TASK'S LINE MAY NAME AS BUILT (477 T155), by which its kind is sized ([`l7r_lane::builder_brief::mechanism`]): the
// clone's Makefile's and, where a tree starts at `develop` (`develop`, the knob `start-base`'s), `develop`'s and `staging`'s too.
// WHY: on 2026-12-07 477 T154 (`make file-pages`, on `develop`) and T152 (`make lane-eject`, on `staging`) were sized a new
// mechanism, two builders, for the clone's Makefile lacking targets already handed in.
#[must_use]
pub fn known(clone: &Path, develop: bool) -> BTreeSet<String> {
    let mut known = l7r_lane::builder_brief::targets(
        &std::fs::read_to_string(clone.join("Makefile")).unwrap_or_default(),
    );
    if develop {
        known.extend(targets_at(clone, DEVELOP));
        known.extend(targets_at(clone, STAGING));
    }
    known
}

// [`known`] at the clone's own `start-base`.
#[must_use]
pub fn known_here(clone: &Path) -> BTreeSet<String> {
    let common = super::super::common_of(clone);
    let develop = matches!(
        l7r_lane::tiers::start_base(&common),
        Ok(l7r_lane::tiers::Start::Develop)
    );
    known(clone, develop)
}

// THE TARGETS A HAND-IN PUT ON `staging` THAT `develop` LACKS (477 T155): `staging`'s Makefile's targets that neither `develop`'s
// nor the clone's holds - read once, mostly none.
#[derive(Debug, Default)]
pub struct Staged {
    only: BTreeSet<String>,
}

impl Staged {
    // The targets as `clone`'s refs stand.
    #[must_use]
    pub fn read(clone: &Path) -> Self {
        let mut only = targets_at(clone, STAGING);
        if only.is_empty() {
            return Self::default();
        }
        let here = known(clone, false);
        let develop = targets_at(clone, DEVELOP);
        only.retain(|t| !here.contains(t) && !develop.contains(t));
        Self { only }
    }

    // The first of `lines` (each a task id and its line) with a [`Staged::wait`], its id and wait: the brief's refusal.
    #[must_use]
    pub fn first(
        &self,
        clone: &Path,
        key: &str,
        tasks: &[String],
        lines: &[(&String, String)],
    ) -> Option<(String, String)> {
        lines
            .iter()
            .find_map(|(t, l)| Some(((*t).clone(), self.wait(clone, key, tasks, l)?)))
    }

    // The wait of `line` (a task of `tasks`, feature `key`), whose tree would start at `develop`, where it names a target only
    // `staging` holds: the hand-in that put it there (the oldest commit of `develop..staging` adding its rule), and the
    // promotion it waits for; none where it names none, or its tree starts at `staging`'s tip ([`staging_start`]).
    #[must_use]
    pub fn wait(&self, clone: &Path, key: &str, tasks: &[String], line: &str) -> Option<String> {
        let t = l7r_lane::builder_brief::named_targets(line).find(|t| self.only.contains(*t))?;
        if staging_start(clone, key, tasks).is_some() {
            return None;
        }
        let range = format!("{DEVELOP}..{STAGING}");
        let added = format!("^{t}:");
        let log = git_ok(
            clone,
            &[
                "log",
                "--format=%H%x09%s",
                "-G",
                &added,
                &range,
                "--",
                "Makefile",
            ],
        )
        .unwrap_or_default();
        let by = log
            .lines()
            .last()
            .and_then(|l| l.split_once('\t'))
            .map(|(sha, subject)| {
                let short = sha.get(..10).unwrap_or(sha);
                match subject_tasks(subject).first() {
                    Some((f, n)) => format!(" - handed in by {f} {n}'s hand-in {short}"),
                    None => format!(" - put there by {short} ({subject})"),
                }
            });
        Some(format!(
            "its line names `make {t}`, on staging, not yet on develop, where its tree would start{}; it waits for the correctness tier to promote staging (477 T155)",
            by.unwrap_or_default()
        ))
    }
}

// The wait of task `task` of feature `key`, whose line `develop` lacks: on `staging`, filed or written by a hand-in (the commit of
// `develop..staging` that added the line, by its subject's form), else not yet on `staging` either.
#[must_use]
pub fn wait(clone: &Path, key: &str, task: &str) -> String {
    const TAIL: &str = "it waits for the correctness tier to promote staging (468 T186)";
    let on_staging = l7r_records::features::tasks::all_text_at(clone, STAGING, key);
    if task_line(&on_staging, task).is_none() {
        return "its line is not yet on develop, where its tree would start, nor on staging - it waits for its filing or hand-in to reach staging, then for the correctness tier to promote staging (468 T186)".to_owned();
    }
    let dir = super::dir_of(clone, key)
        .and_then(|d| d.file_name().map(|n| n.to_string_lossy().into_owned()))
        .unwrap_or_default();
    let range = format!("{DEVELOP}..{STAGING}");
    let added = format!("^- \\[.\\] {task} ");
    let path = format!("specs/{dir}/tasks.md");
    // GUARD_EDIT_OK: 477 T330 a line a roll-over moved into a part is followed there too
    let parts = format!(
        "specs/{dir}/{}/",
        l7r_records::features::archive::tasks_parts::DIR
    );
    let log = git_ok(
        clone,
        &[
            "log",
            "--format=%H%x09%s",
            "-G",
            &added,
            &range,
            "--",
            &path,
            &parts,
        ],
    )
    .unwrap_or_default();
    // the oldest commit of the range touching the line: the one that added it
    let by = log
        .lines()
        .last()
        .and_then(|l| l.split_once('\t'))
        .map(|(sha, subject)| {
            let short = sha.get(..10).unwrap_or(sha);
            match subject_tasks(subject).first() {
                Some((f, t)) => format!(" - written by {f} {t}'s hand-in {short}"),
                None => format!(" - filed by {short} ({subject})"),
            }
        });
    format!(
        "its line is on staging, not yet on develop, where its tree would start{}; {TAIL}",
        by.unwrap_or_default()
    )
}
