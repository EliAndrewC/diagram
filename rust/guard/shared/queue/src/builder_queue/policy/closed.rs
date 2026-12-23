// AN OPEN BOX IN A CLOSED FEATURE (470 T153, found 2026-12-05): 467 T60 [bugfix] and T61, filed into 467 after its spec's Status read
// `Done 2026-12-04`, and 464 T179 and T180 (`Done 2026-12-01`), sat open where nothing offered them and nothing named them - the class
// walk drops a feature its Status closes (`readings::active`'s `closed_by_status`), the unqueued walk one whose Status opens
// Done, Superseded, Withdrawn, Deferred or Draft (`unqueued::ready`), and the passed-over list names only what a walk reached. Such a
// box is not offered - the Status is the spec's word that the feature's work is over, and a builder handed its box would build what
// the spec says is closed - but named here, passed over with its reason, so the session reopens the Status or ticks, withdraws or
// moves it ([`passed`]). `make task-add` says the same at the filing. Only a box filed after the close is named (470 T159): one the
// feature held when its Status closed it was left there on purpose, 181 such in 22 closed features on 2026-12-05 ([`at_close`]).
//
// WHO ASKS: `make builder-next` with no pick, beside the ranking's own passed-over list - not every ranking: it reads every closed
// feature's `tasks.md` (some 250 of 392 directories, 2026-12-05), a cost the pool-idle Stop, which ranks every turn, should not pay
// (a DECISION of T153).
// GUARD_EDIT_OK: feature 470 T153 - open boxes of features their spec Status closes, named passed over

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use super::{Passed, Ranking};

// Why a closed feature's open box is passed over, in one clause.
pub const WHY: &str = "its feature's spec Status closes it (Done, Superseded by or Withdrawn), so no walk offers it: reopen the Status (a spec amendment), or tick, withdraw or move the box";

// The open boxes of every feature under `clone/specs` whose spec's `**Status**:` closes it, the newest feature first and each in
// its `tasks.md` order, less any `r` already names - passed over, owed its tick or landing, held by a tree or on a queue line - each
// with [`WHY`]. The GM's review box is no task and is never named.
#[must_use]
pub fn passed(clone: &Path, r: &Ranking) -> Vec<Passed> {
    let mut dirs = l7r_records::features::spec_dir::all(clone);
    dirs.retain(|d| d.join("tasks.md").is_file());
    dirs.reverse();
    // GUARD_EDIT_OK: feature 477 T356 - each Status from the task index, read only where its feature moved
    let facts = super::super::task_index::spec_facts(&dirs);
    let closed: Vec<PathBuf> = dirs
        .into_iter()
        .zip(facts)
        .filter(|(_, f)| f.closed)
        .map(|(d, _)| d)
        .collect();
    let named: BTreeSet<String> = r
        .passed
        .iter()
        .map(|p| p.name.clone())
        .chain(r.owed.iter().map(super::on_main::Owed::name))
        .chain(
            r.held
                .iter()
                .flat_map(|t| t.tasks.iter().map(move |id| format!("{} {id}", t.feature))),
        )
        .chain(r.boards.iter().flat_map(|b| {
            b.entries
                .iter()
                .flat_map(move |e| e.tasks.iter().map(move |id| format!("{} {id}", b.key)))
        }))
        .collect();
    let tasks = super::super::facts::spec_texts(&closed, "tasks.md");
    let mut left: Vec<(String, String, Vec<String>)> = Vec::new();
    for (d, text) in closed.iter().zip(tasks) {
        let key = super::super::key_of(d);
        let (open, _) = super::boxes_by(&|n| {
            if n == "tasks.md" {
                text.clone()
            } else {
                String::new()
            }
        });
        let ids: Vec<String> = open
            .into_iter()
            .map(|(id, _)| id)
            .filter(|id| !named.contains(&format!("{key} {id}")))
            .collect();
        if !ids.is_empty() {
            let feature = d
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            left.push((key, feature, ids));
        }
    }
    let features: Vec<&str> = left.iter().map(|(_, f, _)| f.as_str()).collect();
    let held = at_close(clone, &features);
    let mut out = Vec::new();
    for (key, feature, ids) in &left {
        for id in ids {
            if !held.get(feature).is_some_and(|h| h.contains(id)) {
                out.push(Passed {
                    name: format!("{key} {id}"),
                    why: WHY.to_owned(),
                });
            }
        }
    }
    out
}

// THE BOXES A CLOSE LEFT BEHIND (470 T159, the tier review of lane-222, f287): for each of `features` (directory names under
// `specs/`), the task ids its `tasks.md` held, open or ticked, at the newest commit that changed its spec's `**Status**:` line - the
// close - on the rev the queue reads ([`super::super::facts::STAGING`] at `hand-in-base` `staged`, else `HEAD`). A box held then is
// work the close left behind on purpose (181 boxes in 22 closed features on 2026-12-05: 42 in 126, 36 in 405, 18 in 021), not a
// finding filed after it, so [`passed`] does not name it. A feature no commit closes has no entry and each of its open boxes is
// named: no close dates it (a DECISION of T159 - naming a box no close dates over hiding it, the defect 470 T153 mended). ONE
// `git log` over every feature's spec, then one `git cat-file --batch` a feature; asked only where an open box is left to name.
//
// KEPT BY GENERATION (477 T640): at `staged` each feature's boxes at its close are kept in [`KEPT`] under its directory's tree id
// at `staging` (the task index's generation, [`super::super::task_index`]), and the log walks only the features whose generation
// moved: the walk over every commit cost some 6 s of a `make builder-next` of 11 (2026-12-17, 30,581 commits on `staging`),
// whatever the features asked. A commit that changes the Status changes the directory, so a generation kept is a close unchanged.
fn at_close(clone: &Path, features: &[&str]) -> HashMap<String, BTreeSet<String>> {
    if features.is_empty() {
        return HashMap::new();
    }
    let staged = super::super::memo::knob_is(clone, l7r_lane::tiers::HAND_IN_BASE, "staged");
    if !staged {
        return closes(clone, "HEAD", features);
    }
    // with no `staging` the features come here none (`task_index::spec_facts` reads no spec there, so none closed); were one to,
    // the empty rev's log fails and no close dates its boxes, as a log at the missing `staging` did
    let (commit, gens) = super::super::task_index::generations(clone).unwrap_or_default();
    let file = super::super::common_of(clone).join(KEPT);
    let kept: Kept = std::fs::read_to_string(&file)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    let now = |f: &str| {
        gens.get(f)
            .filter(|g| kept.get(f).is_some_and(|(k, _)| k == *g))
    };
    let moved: Vec<&str> = features
        .iter()
        .copied()
        .filter(|f| now(f).is_none())
        .collect();
    let fresh = closes(clone, &commit, &moved);
    let mut next: Kept = kept
        .iter()
        .filter(|(f, (k, _))| gens.get(*f) == Some(k))
        .map(|(f, e)| (f.clone(), e.clone()))
        .collect();
    // a feature `staging` holds no directory of is kept nowhere
    for f in &moved {
        if let Some(g) = gens.get(*f) {
            next.insert((*f).to_owned(), (g.clone(), fresh.get(*f).cloned()));
        }
    }
    // a feature with no generation is not asked: `task_index::spec_facts` reads one `staging` lacks as no spec, so never closed
    let out = features
        .iter()
        .filter_map(|f| {
            let ids = next.get(*f).and_then(|(_, i)| i.clone());
            ids.map(|i| ((*f).to_owned(), i))
        })
        .collect();
    if next != kept {
        super::super::task_index::write(&file, &next);
    }
    out
}

// Where [`at_close`] keeps each feature's boxes at its close, under the git common directory: a feature's name to its generation
// and those boxes, none where no commit closes it. PROCESS: NONE - a cache's path, content-addressed as the task index is.
pub const KEPT: &str = "l7r-cache/at-close.json";

// The kept closes, by feature.
type Kept = std::collections::BTreeMap<String, (String, Option<BTreeSet<String>>)>;

// [`at_close`] read from git alone: ONE `git log` of `rev` over `features`' specs, then one `git cat-file --batch` a closed one.
fn closes(clone: &Path, rev: &str, features: &[&str]) -> HashMap<String, BTreeSet<String>> {
    let mut out = HashMap::new();
    if features.is_empty() {
        return out;
    }
    let specs: Vec<String> = features
        .iter()
        .flat_map(|f| l7r_records::features::spec_dir::places(f, "spec.md"))
        .collect();
    let mut args = vec![
        "log",
        rev,
        "--format=>%H",
        "--name-only",
        "-G^\\*\\*Status\\*\\*:",
        "--",
    ];
    args.extend(specs.iter().map(String::as_str));
    let log = super::super::facts::git_ok(clone, &args).unwrap_or_default();
    let mut closes: HashMap<String, String> = HashMap::new();
    let mut commit = "";
    for line in log.lines() {
        if let Some(sha) = line.strip_prefix('>') {
            commit = sha;
        } else if let Some((feature, "spec.md")) = l7r_records::features::spec_dir::feature_of(line)
        {
            closes
                .entry(feature.to_owned())
                .or_insert_with(|| commit.to_owned());
        }
    }
    for (feature, sha) in closes {
        let read =
            l7r_records::features::spec_dir::blobs(clone, &sha, &[format!("{feature}/tasks.md")]);
        let open = read.into_values().flatten().next().unwrap_or_default();
        // GUARD_EDIT_OK: 477 T330 a rolled-over tasks.md read whole, its parts at the closing commit
        let parts: Vec<String> = l7r_records::features::archive::tasks_parts::listed(&open)
            .iter()
            .map(|p| format!("{feature}/{p}"))
            .collect();
        let more = l7r_records::features::spec_dir::blobs(clone, &sha, &parts);
        let text = l7r_records::features::archive::tasks_parts::full_with(&|n| {
            if n == l7r_records::features::tasks::OPEN {
                Some(open.clone())
            } else {
                more.get(&format!("{feature}/{n}")).cloned().flatten()
            }
        });
        // a task that is a file of its own is one of them (498 T07)
        let files = l7r_records::features::task_view::of_named(clone, &sha, &feature);
        let text = l7r_records::features::task_view::added("tasks.md", text, &files);
        out.insert(feature, ids(&text));
    }
    out
}

// The task ids of `text`'s boxes, open or ticked.
fn ids(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter_map(|l| {
            let l = l.trim_start();
            l.strip_prefix("- [ ] ")
                .or_else(|| l.strip_prefix("- [x] "))
        })
        .filter_map(|l| l.split(' ').next())
        .filter(|id| l7r_base::py_text::is_task(id))
        .map(str::to_owned)
        .collect()
}
