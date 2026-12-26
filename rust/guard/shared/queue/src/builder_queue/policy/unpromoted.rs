// WORK WHOSE LINE `develop` LACKS IS PASSED OVER. At `start-base` `develop` a handout's tree starts at `develop`'s tip, but the
// ranking reads a task's line where it is filed (`staging`, at `hand-in-base` `staged`). A task filed or written onto `staging`
// alone would be briefed into a tree that does not hold its line, so it is passed over ([`held_back`]) with its wait named
// ([`wait`]) until the correctness tier promotes `staging` onto `develop` - unless its tree starts at `staging`'s tip
// ([`super::super::staging_start`]), which holds its line. A lane repair is never held: its entry is the lane's own, and its brief
// says where to read its line.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::super::facts::git_ok;
use super::super::staging_start::{
    staging_start, subject_tasks, task_line, task_lines, DEVELOP, STAGING,
};
use super::super::tool_wait::ToolWaits;
use super::passed::Passed;
use super::{Ground, Source, Work};

// Drops from `out` each piece of work (not a lane repair) one of whose tasks' lines `develop` lacks, or names a target only
// `staging` has, and says it in `passed` with its wait - unless its tree starts at `staging`'s tip ([`staging_start`]). It does
// nothing where `start-base` is not `develop` or there is no `develop`.
pub(super) fn held_back(out: &mut Vec<Work>, g: &Ground, passed: &mut Vec<Passed>) {
    let common = super::super::common_of(g.clone);
    if !super::super::memo::shared_knob_is(&common, l7r_lane::tiers::START_BASE, "develop") {
        return;
    }
    // no develop: the handout refuses on its own (`builder_tree/base.rs`), so nothing is held back here for it
    if l7r_os::ref_tips::id(g.clone, DEVELOP).is_none() {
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
    let tools = ToolWaits::new(g.clone, &common);
    // each feature's lines by task, read once for all its work
    let mut lines = BTreeMap::new();
    let mut kept = Vec::with_capacity(out.len());
    for w in out.drain(..) {
        if matches!(w.source, Source::Repair(_)) {
            kept.push(w);
            continue;
        }
        let on = lines
            .entry(w.key.clone())
            .or_insert_with(|| task_lines(develop.get(&w.key)));
        let lacking = w.tasks.iter().find(|t| !on.contains_key(*t)).cloned();
        // a line `develop` holds that names a make target only `staging` holds waits for the promotion of the hand-in that put it
        // there
        let why = match lacking {
            Some(t) => (staging_start(g.clone, &w.key, &w.tasks).is_none())
                .then(|| wait(g.clone, &w.key, &t)),
            None => w.tasks.iter().find_map(|t| {
                let line = on.get(t)?;
                staged.wait(g.clone, &w.key, &w.tasks, line)
            }),
        };
        // where its tree starts at `staging`'s tip, light work still lacks a command only `staging` holds
        let why = why.or_else(|| tools.first(&staged, &w.key, &w.tasks, "").map(|(_, w)| w));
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

// The Makefile's targets at `rev` in `clone`, none where it cannot be read. Kept while a ranking's memo stands
// ([`super::super::memo`]), since one ranking asks for each rev's Makefile several times.
fn targets_at(clone: &Path, rev: &str) -> BTreeSet<String> {
    super::super::memo::kept("makefile-targets", &clone.join(rev), || {
        l7r_lane_facts::builder_brief::targets(
            &l7r_text::makefile::text_by(|path| {
                git_ok(clone, &["show", &format!("{rev}:{path}")]).ok_or(())
            })
            .unwrap_or_default(),
        )
    })
}

// THE TARGETS A TASK'S LINE MAY NAME AS BUILT, by which its kind is sized ([`l7r_lane_facts::builder_brief::mechanism`]): the clone's
// Makefile's and, where a tree starts at `develop` (`develop`, the knob `start-base`'s), `develop`'s and `staging`'s too. Read from
// the clone's Makefile alone, a task that names a target already handed in would be sized as a new mechanism, two builders' work.
#[must_use]
pub fn known(clone: &Path, develop: bool) -> BTreeSet<String> {
    let mut known = l7r_lane_facts::builder_brief::targets(
        &l7r_text::makefile::text(clone).unwrap_or_default(),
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
    let develop =
        super::super::memo::shared_knob_is(&common, l7r_lane::tiers::START_BASE, "develop");
    known(clone, develop)
}

// THE TARGETS A HAND-IN PUT ON `staging` THAT `develop` LACKS: those of `staging`'s Makefile that neither `develop`'s nor the
// clone's holds. Mostly there are none.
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

    // The first of `lines` (each a task id and its line) that has a [`Staged::wait`], as its id and that wait: the brief's refusal.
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
    // `staging` holds: the hand-in that put it there (the oldest commit of `develop..staging` adding its rule), and the promotion
    // it waits for. None where it names no such target, or its tree starts at `staging`'s tip ([`staging_start`]).
    #[must_use]
    pub fn wait(&self, clone: &Path, key: &str, tasks: &[String], line: &str) -> Option<String> {
        let why = self.named(clone, line)?;
        staging_start(clone, key, tasks).is_none().then_some(why)
    }

    // [`Staged::wait`] wherever the tree starts: a light tree at `staging`'s tip runs develop's tools all the same.
    #[must_use]
    pub fn named(&self, clone: &Path, line: &str) -> Option<String> {
        let t =
            l7r_lane_facts::builder_brief::named_targets(line).find(|t| self.only.contains(*t))?;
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
                "scripts/make",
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

// The wait of task `task` of feature `key`, whose line `develop` lacks: the line is on `staging`, filed or written by a hand-in
// (the commit of `develop..staging` that added the line, told apart by its subject's form), or not yet on `staging` either.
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
    // a line may stand in one of the parts a long tasks file is split into, so the parts are searched too
    let files = [
        l7r_records::features::tasks::OPEN,
        l7r_records::features::archive::tasks_parts::DIR,
    ]
    .map(|f| l7r_records::features::spec_dir::places(&dir, f))
    .concat();
    let mut args = vec!["log", "--format=%H%x09%s"];
    // a task that is a file of its own was added by the commit that added the file
    let own = l7r_records::features::task_view::of_named(clone, STAGING, &dir);
    if let Some(file) = l7r_records::features::task_view::holding(&own, task) {
        args.extend(["--diff-filter=A", &range, "--", &file.path]);
    } else {
        args.extend(["-G", &added, &range, "--"]);
        args.extend(files.iter().map(String::as_str));
    }
    let log = git_ok(clone, &args).unwrap_or_default();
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
