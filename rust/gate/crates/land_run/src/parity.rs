// The push's own holds, asked in the first pass so that a landing does not first meet them after its whole gate.
// `scripts/sync-with-main.sh`'s push refuses a clone whose history shares no commit with main's or holds a commit main's rewrite
// replaced (`refuse_unrelated_history`), and a feature in progress among every spec directory the delta touches and the one `.tooling/feature.json` names, where the first
// pass's own `hold` ([`super::ready`]) asks the landed features alone.
//
// The in-progress rule asks each directory what the push asks it, through the same readers: `open-features --holding` (the
// landing's in-process `holding`; an error is read as held, as the push does), then `open-features --closed-by-status`
// (`karo_records::features::closed_by_status`; an error is read as not closed), the pointer read by `json-field`
// (`karo_gate_core::logs::json_field`) and found by `find` (`karo_records::features::lookup::pointed`). Only the loop over the directories is a copy of the shell's. The landed features are left
// to `hold`, which asks them with the landing's ready ruling. The push lets one feature in progress through where the delta holds
// that feature's own `specs/` directory alone; this rule refuses it without asking for that case.
//
// The unrelated-history question is a second copy of the shell's git questions, in the shell's words, with the main checkout
// (the shell's `$MAIN`) named by the layout resolver. The shell function also serves `sync_in`, which runs no Rust before it, and
// one function both could call would have to be a new command of the gate.

use std::collections::HashSet;
use std::path::Path;

use karo_text::py_text::strip;

use super::{name_of, rel_of, Land};

// The records of main's history rewrites, a row an old commit id and its new one.
const RECORDS: &str = ".tooling/logs/history-rewrite-*";

impl Land {
    // The push's `refuse_unrelated_history`, after the pass's fetch: '' where HEAD or origin/main is missing, or they
    // share a commit and HEAD holds none that main's rewrite replaced.
    // PROCESS: UNRELATED_HISTORY_REFUSED.unrelated_tree_refused
    pub(super) fn unrelated_history(&self) -> Result<String, String> {
        // the fetch, once a landing (`delta_names`)
        self.delta_names()?;
        for rev in ["HEAD", "origin/main"] {
            if self
                .run(&["git", "rev-parse", "-q", "--verify", rev], &[])?
                .0
                != 0
            {
                return Ok(String::new());
            }
        }
        let shares = self
            .run(&["git", "merge-base", "HEAD", "origin/main"], &[])?
            .0
            == 0;
        let why = if shares {
            let held = self.replaced_commits()?;
            let Some(newest) = held.first() else {
                return Ok(String::new());
            };
            let n = held.len();
            format!("this tree is on the history that main's rewrite replaced ({n} of its commits, the newest {newest})")
        } else {
            "this tree's history shares no commit with main's".to_owned()
        };
        let root = self.root.display();
        // the main checkout, the shell's `$MAIN`: the common git directory's parent, by the layout resolver (HEAD was verified
        // above, so the root is a repository's)
        let main = karo_text::layout::Layout::of(&self.root)
            .map(|l| l.main_checkout())
            .unwrap_or_default();
        let main = main.display();
        // PROCESS: BUILDER_TREES_FROM_POOL.made_by_pool
        // PROCESS: BUILDER_TREES_FROM_POOL.removed_by_pool
        // PROCESS: WHO_MAY_WRITE_WHERE.pool_trees
        // PROCESS: UNRELATED_HISTORY_REFUSED.remade_never_merged
        // the remedy is a fresh worktree of the main checkout from origin/main, never a clone: every tree of the project is a
        // worktree
        Ok(format!("{why} - main's history was rewritten (feature 301's scrub, .tooling/logs/history-rewrite-301/). A pull would merge the old history back in. Remake it as a fresh worktree from origin/main, never a clone (docs/process/worktrees.md):
  git -C {main} worktree add --detach {root}.new origin/main  # BUILDER_TREE_OK: unrelated history remade
then cherry-pick into it any unpushed commits that record does not list (git -C {root} log --oneline HEAD --not --remotes) and retire {root} - a pool tree by make builder-tree-drop TREE={root} REASON=\"unrelated history\", then make builder-tree-adopt TREE={root}.new"))
    }

    // The commits of HEAD that a rewrite of main replaced, the newest first (the shell's `replaced_commits`). A rewrite that starts
    // partway keeps every earlier commit, so a tree left on the old history still has a merge base with main; its replaced commits
    // are the rows of the rewrite records whose two ids differ. The records are read from origin/main, since a tree on the old
    // history lacks them.
    fn replaced_commits(&self) -> Result<Vec<String>, String> {
        let (code, ours) = self.run(&["git", "rev-list", "origin/main..HEAD"], &[])?;
        if code != 0 {
            return Err(format!("could not list the tree's own commits: {ours}"));
        }
        if ours.is_empty() {
            return Ok(Vec::new());
        }
        let row = "^ +[0-9a-f]{40} [0-9a-f]{40}$";
        let at = ["origin/main", "--", RECORDS];
        let (code, rows) = self.run(&[&["git", "grep", "-h", "-E", row], &at[..]].concat(), &[])?;
        // 1: no record there
        if code > 1 {
            return Err(format!("could not read main's rewrite records: {rows}"));
        }
        let replaced: HashSet<&str> = rows
            .lines()
            .filter_map(|l| l.trim_start().split_once(' '))
            .filter(|(old, new)| old != new)
            .map(|(old, _)| old)
            .collect();
        let held = ours.lines().filter(|c| replaced.contains(c));
        Ok(held.map(str::to_owned).collect())
    }

    // The push's in-progress rule over every other spec directory the delta touches and the feature pointer: one refusal for each
    // held. `KARO_LAND_READY` and `KARO_LAND_TICKS` speak for the landed features alone, so another feature is refused though the
    // landing is ruled ready, and though the landing holds a task of the same id. `own` are the landed features' directories, the
    // first the one the refusal names: each is left to its own `hold`, which asks it with its tasks and the ready ruling.
    pub(super) fn others_in_progress(&self, own: &[&Path]) -> Result<Vec<String>, String> {
        let d = own[0];
        let own: Vec<String> = own.iter().map(|o| rel_of(&self.root, o)).collect();
        let mut dirs: Vec<String> = self
            .delta_names()?
            .iter()
            // the feature's directory, open or closed, or the standalone tasks' home
            .filter_map(|n| karo_records::features::lookup::holder_of(n))
            .collect();
        dirs.push(self.pointer());
        dirs.sort();
        dirs.dedup();
        let number = name_of(d);
        let number = number.split('-').next().unwrap_or_default();
        let mut out = Vec::new();
        for rel in dirs.iter().filter(|r| !r.is_empty() && !own.contains(r)) {
            let dir = self.root.join(rel);
            if !karo_records::features::spec_dir::has_tasks(&dir) {
                continue;
            }
            // asked with no tasks of the landing's, which are its own feature's: another feature's started task of the same id
            // still holds, as the push asks it under `SPECIFY_FEATURE`
            let held = self.inproc.holding(&dir.to_string_lossy(), "", &self.root);
            let said = strip(&(held.stdout + &held.stderr)).to_owned();
            if held.code == 0 && said.is_empty() {
                continue;
            }
            if karo_records::features::closed_by_status(&dir).unwrap_or(false) {
                continue;
            }
            out.push(format!("{rel} has a task IN PROGRESS and the push lands no feature in progress (feature 133): it holds {said} - land its task with its own make land, or move this landing's change to another clone; feature {number}'s landing waits"));
        }
        Ok(out)
    }

    // `.tooling/feature.json`'s `feature_directory`, '' for none - as the push reads it: its `json-field`, then its
    // `find`, so a pointer kept from before its feature's directory moved is read where the feature stands now.
    fn pointer(&self) -> String {
        let file = karo_os::tooling_home::pointer(&self.root);
        let got = karo_gate_core::logs::json_field(&[
            file.to_string_lossy().into_owned(),
            "feature_directory".to_owned(),
        ]);
        let dir = strip(&got.stdout);
        if dir == "-" {
            String::new()
        } else {
            karo_records::features::lookup::pointed(&self.root, dir)
        }
    }
}
