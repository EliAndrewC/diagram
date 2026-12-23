// A TASK LEFT OPEN UNDER THE TICKED HOST IT WAS BUILT INSIDE (494 T79), a line of `make owed` beside the list's own items: `develop` holds
// the host ticked, its plan section says `Built here: T<n> - <what>`, and T<n>'s box is open there. Its hand-in ticks such a task itself
// (the land crate's `hand_in/section_built.rs`); this names one it did not, made before that or with a line added after its review. WHY:
// 496 T25 stood so for 5 h 26 min on 2026-12-19, and 490 T99 beside it, with nothing to say so.
//
// Read from `develop`, where a box says a task is done. One `staging` holds ticked already is passed over: its tick is filed and
// reaches `develop` at the next promotion. Nothing is read where no `develop` stands.
// PROCESS: TASK_TICK_BRANCH.done_on_develop
// GUARD_EDIT_OK: feature 494 T79 - a new reading for make owed; nothing is refused by it

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use l7r_base::plan_text::{built_here, task_sections};
use l7r_base::tool::ask;
use l7r_records::features::tasks::{line_id, ticked_ids, TextsAt};

const DEVELOP: &str = "refs/heads/develop";
const STAGING: &str = "refs/heads/staging";
// Where a feature's plan sections stand: plan.md and its parts, and the archived ones.
const PLANS: [&str; 4] = [
    "plan.md",
    "plan/*.md",
    "plan-done.md",
    "archive/plan-done/*.md",
];

// Git's stdout in `clone`; "" where it fails or finds nothing.
fn git(clone: &Path, args: &[&str]) -> String {
    ask(clone, "git", args, "").out
}

// Each such task as its line, by feature and task.
pub(super) fn lines(clone: &Path) -> Vec<String> {
    let plans = PLANS
        .map(l7r_records::features::spec_dir::pathspecs)
        .concat();
    let mut grep = vec!["grep", "-lE", "Built here(\\*\\*)?: T[0-9]", DEVELOP, "--"];
    grep.extend(plans.iter().map(String::as_str));
    let found = git(clone, &grep);
    // the files by feature key: `refs/heads/develop:specs/496-x/plan.md` is 496's
    let mut files: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for at in found.lines() {
        let path = at.split_once(':').map_or(at, |(_, path)| path);
        let (spec, _) = l7r_records::features::spec_dir::feature_of(path).unwrap_or_default();
        let key = spec.split('-').next().unwrap_or_default();
        files.entry(key).or_default().push(at);
    }
    let keys: Vec<&str> = files.keys().copied().collect();
    let (mut develop, mut staging) = (TextsAt::new(clone, DEVELOP), TextsAt::new(clone, STAGING));
    develop.prefetch(&keys);
    let mut out = BTreeSet::new();
    for (key, files) in &files {
        let text = develop.get(key);
        let ticked = ticked_ids(text);
        let open: BTreeSet<&str> = text
            .lines()
            .filter_map(line_id)
            .filter(|t| !ticked.contains(*t))
            .collect();
        // a feature with every box ticked owes none, its sections unread
        if open.is_empty() {
            continue;
        }
        for file in files {
            for (host, section) in task_sections(&git(clone, &["show", file])) {
                if !ticked.contains(&host) {
                    continue;
                }
                for (_, task, _) in built_here(&section) {
                    if open.contains(task.as_str()) && !ticked_ids(staging.get(key)).contains(&task)
                    {
                        out.insert((*key, task, host.clone()));
                    }
                }
            }
        }
    }
    out.into_iter()
        .map(|(key, task, host)| format!("{key} {task} was built inside {host}, ticked on develop, and its box is open - tick it: make tick F={key} T={task} NOTE=\"built inside {host}\""))
        .collect()
}

#[cfg(test)]
mod tests;
