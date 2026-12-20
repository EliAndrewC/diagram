// THE PUSH'S OWN HOLDS, ASKED IN THE FIRST PASS (451 T413). WHY: `scripts/sync-with-main.sh`'s push refused two things the landing's
// first pass never asked, so a landing met them only after its whole gate (451 T307 part 2's parity table): a clone whose history
// shares no commit with main's (`refuse_unrelated_history`, feature 301), and a feature in progress among EVERY spec directory the
// delta touches and the one `.tooling/feature.json` names (feature 133's rule), where the first pass ([`super::ready`]'s `hold`)
// asked the landed feature alone.
//
// The in-progress rule asks each directory what the push asks it, through the same readers: `open-features --holding` (the landing's
// in-process `holding`, `l7r_records::features::holding_with`, handed the landing's tasks as the push's `L7R_LAND_TICKS` carries them, an
// error read as held - the push's `|| echo fail-closed`), then `open-features --closed-by-status` (`l7r_records::features::closed_by_status`,
// an error read as not closed), the pointer read by `json-field` (`l7r_gate_core::logs::json_field`). Only the loop over the
// directories is this file's copy of the shell's; the landed feature is left to `hold`, which asks it with the landing's ready ruling.
// A directory other than the landed one held is always the push's refusal: its exception is a delta of that feature's own `specs/`
// directory alone, and a landing's tick commit touches the landed one.
//
// The unrelated-history question is a second copy of the shell's two git questions, its words the shell's, the mirror (the shell's `$MAIN`) named by the layout resolver (463 T048): the shell function also
// serves `sync_in`, which runs no Rust before it, and one function both could call would be a new command of the gate.

use std::path::Path;

use l7r_base::py_text::strip;

use super::{name_of, rel_of, Land};

impl Land {
    // The push's `refuse_unrelated_history`, after the pass's fetch: '' where HEAD or origin/main is missing or they share a commit.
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
        if self
            .run(&["git", "merge-base", "HEAD", "origin/main"], &[])?
            .0
            == 0
        {
            return Ok(String::new());
        }
        let root = self.root.display();
        // the mirror, the shell's `$MAIN`, by the layout resolver (463 T048): the main checkout of the develop branch layout, the
        // common directory's parent (HEAD verified above, so the root is a repository's)
        let main = l7r_base::layout::Layout::of(&self.root)
            .map(|l| l.main_checkout())
            .unwrap_or_default();
        let main = main.display();
        // PROCESS: BUILDER_TREES_FROM_POOL.made_by_pool
        // PROCESS: BUILDER_TREES_FROM_POOL.removed_by_pool
        // PROCESS: WHO_MAY_WRITE_WHERE.pool_trees
        // the remedy a fresh worktree of the main checkout from origin/main, never a clone (476 T98: the develop branch layout's
        // trees are worktrees, and the old shape's `git clone {main} {root}.new` named a re-clone it has no place for)
        Ok(format!("this tree's history shares no commit with main's - main's history was rewritten (feature 301's scrub, docs/records/history-rewrite-301/). A pull would merge the old history back in. Remake it as a fresh worktree from origin/main, never a clone (docs/process/worktrees.md):
  git -C {main} worktree add --detach {root}.new origin/main  # BUILDER_TREE_OK: unrelated history remade
then cherry-pick into it any unpushed commits (git -C {root} log --oneline HEAD --not --remotes) and retire {root} - a pool tree by make builder-tree-drop TREE={root} REASON=\"unrelated history\", then make builder-tree-adopt TREE={root}.new"))
    }

    // The push's in-progress rule over every other spec directory the delta touches and the feature pointer: one refusal for each
    // held - a landing ruled ready too, since `L7R_LAND_READY` exempts the landed feature's hold alone (451 T432), and one ticking
    // a task of the same id, since `L7R_LAND_TICKS` are the landed feature's ticks alone (451 T479).
    // `own` are the landed features' directories, the first the one the refusal names: each is left to its own `hold` (a landing of
    // several features asks each group's, 461 T101), which asks it with its ticks and the ready ruling.
    pub(super) fn others_in_progress(&self, own: &[&Path]) -> Result<Vec<String>, String> {
        let d = own[0];
        let own: Vec<String> = own.iter().map(|o| rel_of(&self.root, o)).collect();
        let mut dirs: Vec<String> = self
            .delta_names()?
            .iter()
            // the feature's directory where the path has it, either layout (498 T03)
            .filter_map(|n| {
                let r = l7r_gate_core::spec_dir::read(n)?;
                let feature = matches!(r.unit, l7r_records::features::lookup::Unit::Feature(_));
                (feature && n.len() > r.home.len()).then(|| r.home.to_owned())
            })
            .collect();
        dirs.push(self.pointer());
        dirs.sort();
        dirs.dedup();
        let number = name_of(d);
        let number = number.split('-').next().unwrap_or_default();
        let mut out = Vec::new();
        for rel in dirs.iter().filter(|r| !r.is_empty() && !own.contains(r)) {
            let dir = self.root.join(rel);
            if !dir.join("tasks.md").is_file() {
                continue;
            }
            // the landing's ticks are its own feature's: another feature's started task of the same id still holds, as the push asks
            // it under `SPECIFY_FEATURE` (451 T479)
            let held = self.inproc.holding(&dir.to_string_lossy(), "", &self.root);
            let said = strip(&(held.stdout + &held.stderr)).to_owned();
            if held.code == 0 && said.is_empty() {
                continue;
            }
            if l7r_records::features::closed_by_status(&dir).unwrap_or(false) {
                continue;
            }
            out.push(format!("{rel} has a task IN PROGRESS and the push lands no feature in progress (feature 133): it holds {said} - land its task with its own make land, or move this landing's change to another clone; feature {number}'s landing waits"));
        }
        Ok(out)
    }

    // `.tooling/feature.json`'s `feature_directory`, its trailing slashes dropped, '' for none - as the push's `json-field` reads it.
    fn pointer(&self) -> String {
        let file = l7r_base::tooling_home::pointer(&self.root);
        let got = l7r_gate_core::logs::json_field(&[
            file.to_string_lossy().into_owned(),
            "feature_directory".to_owned(),
        ]);
        let dir = strip(&got.stdout).trim_end_matches('/');
        if dir == "-" {
            String::new()
        } else {
            dir.to_owned()
        }
    }
}
