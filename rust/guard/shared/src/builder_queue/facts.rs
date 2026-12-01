//! The facts a queue's states are computed from (split out of `builder_queue.rs` at the 1,000-line bar, 2026-11-29).

// GUARD_EDIT_OK: feature 464 T61 - a new operation: the queue reads develop's tasks.md and plan.md at hand-in-base staged

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::Value;

use super::{is_task, list, Entry, Facts, State, DONE_REFS, LOG};
use crate::builder_pool::Tree;

/// A feature directory's key: the number its name opens with.
pub(super) fn key_of(dir: &Path) -> String {
    let name = dir.file_name().unwrap_or_default().to_string_lossy();
    name.chars().take_while(char::is_ascii_digit).collect()
}

/// The facts of the feature at `dir` in `clone`, whose git common directory is `common` and whose pool is `trees`.
#[must_use]
pub fn facts(clone: &Path, common: &Path, dir: &Path, trees: &[Tree]) -> Facts {
    let key = key_of(dir);
    // a ticked box is in `tasks.md` until the tick archives it to `tasks-done.md` (449 T142), where nearly every landed task is
    // at `staged`, `staging`'s copy (464 T154, [`spec_text`])
    // tasks.md read once (472 T08: at `staged` each read is a `git show`, and this one was asked twice)
    let open_md = spec_text(dir, "tasks.md");
    let tasks = open_md.clone() + "\n" + &crate::speckit::tasks::done_text(dir).unwrap_or_default();
    let ticked = tasks
        .lines()
        .map(str::trim_start)
        .filter_map(|l| {
            l.strip_prefix("- [x] ")
                .or_else(|| l.strip_prefix("- [X] "))
        })
        .filter_map(|l| l.split_whitespace().next())
        .map(str::to_owned)
        .collect();
    let open = open_md
        .lines()
        .filter_map(|l| l.trim_start().strip_prefix("- [ ] "))
        .filter_map(|l| {
            let (id, rest) = l.split_once(' ').unwrap_or((l, ""));
            is_task(id).then(|| (id.to_owned(), rest.to_owned()))
        })
        .collect();
    let (mut dones, mut named): (BTreeMap<String, usize>, Vec<_>) = (BTreeMap::new(), Vec::new());
    let log = std::fs::read_to_string(common.join(LOG)).unwrap_or_default();
    for row in log
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
    {
        let detail = row["detail"].as_str().unwrap_or_default();
        let (feature, ids) = detail.split_once(' ').unwrap_or_default();
        let tasks = list(ids);
        if row["event"] != "done" || feature != key || tasks.is_empty() {
            continue;
        }
        let entry = row["entry"].as_u64().and_then(|k| usize::try_from(k).ok());
        match entry.filter(|k| *k > 0) {
            Some(k) => named.push((tasks, k)),
            None => {
                for t in tasks {
                    *dones.entry(t).or_default() += 1;
                }
            }
        }
    }
    let refs = std::process::Command::new("git")
        .arg("-C")
        .arg(clone)
        .args(["for-each-ref", "--format=%(refname)", DONE_REFS])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default();
    let ours = format!("{DONE_REFS}{key}-");
    let uncarried = refs
        .lines()
        .filter_map(|r| r.strip_prefix(&ours))
        .map(str::to_owned)
        .collect();
    let (ejected, filed) = ejections(clone, common, dir, &key, &ticked);
    Facts {
        key,
        ticked,
        held: trees.iter().filter(|t| !t.free()).cloned().collect(),
        dones,
        named,
        uncarried,
        ejected,
        filed,
        open,
        perf: BTreeSet::new(),
    }
}

/// The tasks an added line of a commit's diff opens as a box (`+- [ ] T<n> ...`) that no removed line held: the boxes a change
/// filed, never one it edited.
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

/// Where the queue reads a feature's `tasks.md` and `plan.md` at `hand-in-base` `staged`: where the brief reads a task's line
/// (464 T144, T154).
pub const STAGING: &str = super::policy::on_main::STAGING;

/// THE QUEUE'S READING OF A SPEC FILE: `name` of the feature directory `dir` (`<clone>/specs/<feature>`) - at `hand-in-base`
/// `staged` as [`STAGING`] holds it, where the coordinator files (`make file-staged`) and the brief reads (464 T144); else the
/// clone's own file. The knob is read from the clone's switch record (no git call); "" where the file or the rev holds nothing.
/// WHY [`STAGING`] (464 T154): 464 T61 read `develop`, so a task filed onto `staging` and not yet promoted was briefable but not
/// offered - the brief and the policy disagreed (lane-43's tier review, f77); `staging` holds every line `develop` does.
#[must_use]
pub fn spec_text(dir: &Path, name: &str) -> String {
    let clone = dir.parent().and_then(Path::parent).unwrap_or(dir);
    let staged =
        crate::tiers::value(clone, crate::tiers::HAND_IN_BASE).is_ok_and(|v| v == "staged");
    if !staged {
        return std::fs::read_to_string(dir.join(name)).unwrap_or_default();
    }
    let feature = dir.file_name().unwrap_or_default().to_string_lossy();
    git_ok(
        clone,
        &["show", &format!("{STAGING}:specs/{feature}/{name}")],
    )
    .unwrap_or_default()
}

pub(super) fn git_ok(clone: &Path, args: &[&str]) -> Option<String> {
    let o = std::process::Command::new("git")
        .arg("-C")
        .arg(clone)
        .args(args)
        .output()
        .ok()?;
    o.status
        .success()
        .then(|| String::from_utf8_lossy(&o.stdout).into_owned())
}

/// D21 STEP 3'S RULES (ii) AND (iii) FOR THE QUEUE (461 T136): the feature's tasks whose newest hand-in is ejected (with its repair),
/// and the boxes each ejected hand-in of the feature filed, waiting on its task until that task is ticked or a later hand-in of it
/// (the repair's), not itself ejected, is an ancestor of `develop` - "on `develop`" read by ancestry, the hand-in commit being the
/// one `staging` took (D17) and `develop` moved to; with no `develop` (the origin setting) the repair's landing ticks the task. The
/// lane's and the pool's logs read once; a git call an ejected hand-in, and none where the lane's log names no ejection.
pub(super) fn ejections(
    clone: &Path,
    common: &Path,
    dir: &Path,
    key: &str,
    ticked: &BTreeSet<String>,
) -> (BTreeMap<String, String>, BTreeMap<String, String>) {
    let (mut ejected, mut filed) = (BTreeMap::new(), BTreeMap::new());
    let lane = crate::lane_log::lines_of(&crate::lane_log::write::path(common));
    if !lane.iter().any(|l| l["event"] == "eject") {
        return (ejected, filed);
    }
    let pool = crate::lane_log::lines_of(&common.join(LOG));
    let all = crate::lane_log::hand_ins(&pool);
    // each hand-in with its tasks of this feature, each read by its own feature (464 T129 f71): a repair spanning features
    // (`462 T621,464:T82`) is 464's T82's hand-in, so it answers that ejection; a hand-in with none is not ours
    let mine = |h: &crate::lane_log::HandIn| -> Vec<String> {
        h.owned()
            .into_iter()
            .filter(|(f, _)| f == key)
            .map(|(_, t)| t)
            .collect()
    };
    let ours: Vec<(&crate::lane_log::HandIn, Vec<String>)> = all
        .iter()
        .map(|h| (h, mine(h)))
        .filter(|(_, ts)| !ts.is_empty())
        .collect();
    // 464 T97: a hand-in whose repair `make repair-moot` answered - its change already on origin/main - is ejected no more; nor
    // (465 T04) one whose repair's done commit is on origin/main, an integrate repair's, which hands nothing in to the lane
    let on_main = |c: &str| {
        git_ok(
            clone,
            &["merge-base", "--is-ancestor", c, "refs/remotes/origin/main"],
        )
        .is_some()
    };
    let moot = |c: &str| {
        lane.iter()
            .rev()
            .find(|l| l["event"] == "eject" && l["change"].as_str() == Some(c))
            .and_then(|l| l["repair"].as_str())
            .is_some_and(|r| {
                crate::lane_log::mooted(&pool, r).is_some()
                    || crate::lane_log::answered_on_main(&pool, r, on_main)
            })
    };
    for (_, tasks) in &ours {
        for t in tasks {
            if let Some((e, repair)) = crate::lane_log::ejected_task(&all, &lane, key, t) {
                if !moot(&e.commit) {
                    ejected.insert(t.clone(), repair);
                }
            }
        }
    }
    let name = dir.file_name().unwrap_or_default().to_string_lossy();
    let tasks_md = format!("specs/{name}/tasks.md");
    for (h, tasks) in ours
        .iter()
        .filter(|(h, _)| crate::lane_log::ejected(&h.commit, &lane) && !moot(&h.commit))
    {
        let Some(task) = tasks.iter().find(|t| !ticked.contains(*t)) else {
            continue;
        };
        let newest = ours
            .iter()
            .rev()
            .find(|(_, ts)| ts.contains(task))
            .map_or(h.commit.as_str(), |(o, _)| o.commit.as_str());
        let answered = newest != h.commit
            && !crate::lane_log::ejected(newest, &lane)
            && git_ok(
                clone,
                &["merge-base", "--is-ancestor", newest, "refs/heads/develop"],
            )
            .is_some();
        if answered {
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

/// THE OPEN PERFORMANCE TASKS OF THE READY ENTRIES (FR-013): a task whose open box carries the `[perf]` tag after its id, or whose
/// plan section opens with the checklist `make task-add PERF=1` writes - `set_down_hooks::performance`, the one test `make
/// task-start` and the Stop hook's next task already ask. FR-013's measurement clause (work that measures where the time goes)
/// is read through that tag, which such tasks carry (T08-T11, T22, T53), never from an entry's kind: a `measurement` entry may
/// measure a correctness question. Asked of READY entries only, the plan read once, so a Stop pays for no other box.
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
        let text = plan.get_or_insert_with(|| {
            std::fs::read_to_string(dir.join("plan.md")).unwrap_or_default()
        });
        if crate::guards::set_down_hooks::performance(t, title, text) {
            out.insert(t.clone());
        }
    }
    out
}
