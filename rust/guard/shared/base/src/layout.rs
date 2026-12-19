// THE ONE RESOLVER OF THE REPOSITORY'S LAYOUT (feature 463 T002, plan D2; FR-004, FR-008). Every place a guard or a gate crate derives
// where something is - the main checkout, the git common directory, the coordinator's tree, the switch record's home, the tree the
// carry runs in, and where a tree of a role is made - asks this module, so the move from the session clone to the develop branch
// layout is one file's answer and not some 150 files' `split("/.clones/")`, `common.parent()`, `format!("{name}-b{n}")` and
// `<clone>-land` (T001's inventory, `specs/463-develop-branch-layout/migration.md`). The guard and the gate both read it: the gate
// already depends on `l7r_base`, and the guard reaches no gate crate.
//
// BOTH SHAPES, until step 11 deletes the old arm here (FR-008: the pipeline keeps landing while the units of steps 2 to 4 switch):
//
// - [`Shape::Clone`], today's: the session clone `/diagram/.clones/<name>` holds the git common directory (`<clone>/.git`), its
//   trees stand beside it as `<clone>-<role>` (`-b1`, `-land`, `-check`), and the mirror `/diagram` is the main checkout.
// - [`Shape::Layout`], the new one: `/diagram/.git` is the common directory, `/diagram` the main checkout, and every tree is
//   `/diagram/.worktrees/<role>`, the coordinator's among them.
//
// WHICH SHAPE IS THE REGISTRY'S WORD, never a name (D3): the shape is [`Shape::Layout`] exactly where the pool's registry
// (`<common>/builder-pool.json`) holds a tree under the reserved holder [`COORDINATOR`](crate::builder_pool::COORDINATOR). No such
// hold is written before step 8 - step 7 (`make layout-move STEP=trees`) registers the new trees free, the coordinator's among them,
// and the cutover writes the holders (463 T122) - so until then every answer is today's: the coordinator's tree falls back to the
// common directory's parent - the clone. Label: the algorithmically easier route (the record is silent; one read of a file every reader already reads).
//
// Everything here is read from files alone - `.git` a directory, or a worktree's `.git` file naming its git directory, whose
// `commondir` names the common one - so a hook or a gate's path spawns no git (as `Session::main` and `tiers::common_of` walk today).
// GUARD_EDIT_OK: feature 463 T002 - adding an operation, the one layout resolver every later unit of steps 2 to 4 switches to

use std::path::{Path, PathBuf};

use crate::builder_pool;

// The directory under the main checkout that holds every tree of the new layout.
pub const WORKTREES: &str = ".worktrees";

// The directory the session clones stand in, today's shape.
pub const CLONES: &str = ".clones";

// The records that are a TREE's own, never the repository's: each lives in the git directory of the tree that wrote it (`<root>/.git`,
// or the `.git/worktrees/<id>` a linked tree's `.git` file names), read there through [`own_git_dir`]. `claims-searched.json` is
// the claims crate's searches, keyed by claims every tree shares (463 T82); `maps-state.json` is `pool/src/maps.rs`'s last run
// (449 T252: two checkouts never share one, or a builder's `make maps` would set the coordinator's scope);
// `verification-state.json` is `tree/src/state.rs`'s last green gate, a record of THAT tree's content. The move-in (migration.md's
// per-tree bucket) puts each into [`Layout::home_of`]'s answer, the coordinator's own git directory, never the common one (463 T91).
pub const TREE_RECORDS: &[&str] = &[
    "claims-searched.json",
    "maps-state.json",
    "verification-state.json",
];

// THE PARKED-PENDING MARKER (feature 463 T118, plan D2): the file the cutover (`make layout-move STEP=cutover`, step 8) writes in
// the OLD clone's git common directory (`<clone>/.git/<PARKED_PENDING>`), its text a JSON object naming the coordinator's tree
// (`coordinator`) and the time (`since`). Its standing is the clone's parking pending: 463 T121's guard refuses an edit there,
// naming that tree; step 12 parks the clone. One name both crates read, so neither spells the path.
// GUARD_EDIT_OK: feature 463 T118 - adding an operation, the parked clone's marker path both crates read
pub const PARKED_PENDING: &str = "layout-parked-pending";

// The research claims sheet's name (feature 376): ONE sheet every session and tree shares, the main checkout's (463 T92, D1).
pub const CLAIMS_SHEET: &str = "RESEARCH-CLAIMS.md";

// The research claims sheet seen from `at` (any path in any tree): [`Layout::claims_sheet`], else - no repository above - today's
// fixed sheet, `/diagram/.clones/RESEARCH-CLAIMS.md` (the one every reader named before 463 T92).
#[must_use]
pub fn claims_sheet(at: &Path) -> PathBuf {
    Layout::of(at).map_or_else(
        || Path::new("/diagram").join(CLONES).join(CLAIMS_SHEET),
        |l| l.claims_sheet(),
    )
}

// Which layout a repository stands in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    // Today's: the session clone holds the common directory; its trees are `<clone>-<role>` beside it.
    Clone,
    // The develop branch layout: the main checkout holds the common directory; its trees are `<checkout>/.worktrees/<role>`.
    Layout,
}

// A repository's layout, read once from its git common directory and its registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout {
    common: PathBuf,
    coordinator: Option<PathBuf>,
}

impl Layout {
    // The layout of the tree holding `path` (any directory of any tree, or the path of a file in one); None where no `.git` stands
    // above it, or a `.git` file names no `gitdir:`.
    #[must_use]
    pub fn of(path: &Path) -> Option<Self> {
        common_dir(path).map(|c| Self::from_common(&c))
    }

    // The layout of the repository whose git common directory is `common` - the form for a caller that already holds it.
    #[must_use]
    pub fn from_common(common: &Path) -> Self {
        let coordinator = builder_pool::read_all(common)
            .into_iter()
            .find(builder_pool::Tree::coordinator)
            .map(|t| t.tree);
        Self {
            common: common.to_path_buf(),
            coordinator,
        }
    }

    // The new layout of the repository whose git common directory is `common`, its coordinator's tree `coordinator`, the registry
    // not read: for the cutover and its restore (463 step 8), which move the state in BEFORE the registry names that tree (it is
    // written last, since it switches the resolver, 463 T122), so every moved-in entry's home is [`Self::home_of`]'s answer for the
    // layout it moves into, never a rule spelled by hand (463 T97).
    // GUARD_EDIT_OK: feature 463 T97 - adding an operation, the layout the move-in asks home_of of before the registry names it
    #[must_use]
    pub fn moving_in(common: &Path, coordinator: &Path) -> Self {
        Self {
            common: common.to_path_buf(),
            coordinator: Some(coordinator.to_path_buf()),
        }
    }

    // Which shape: [`Shape::Layout`] where the registry names the coordinator's tree, else [`Shape::Clone`].
    #[must_use]
    pub fn shape(&self) -> Shape {
        if self.coordinator.is_some() {
            Shape::Layout
        } else {
            Shape::Clone
        }
    }

    // The git common directory: `<clone>/.git` today, `/diagram/.git` in the new layout.
    #[must_use]
    pub fn common(&self) -> &Path {
        &self.common
    }

    // The main checkout, the mirror: today the common directory's parent cut at `/.clones/` (`/diagram` for the clone
    // `/diagram/.clones/<name>`; the parent itself where it stands in no `.clones/`, a scratch world's); in the new layout the
    // common directory's parent.
    #[must_use]
    pub fn main_checkout(&self) -> PathBuf {
        let parent = self.owner();
        match self.shape() {
            Shape::Layout => parent,
            Shape::Clone => {
                let text = parent.to_string_lossy();
                match text.split_once(&format!("/{CLONES}/")) {
                    Some((mirror, _)) => PathBuf::from(mirror),
                    None => parent.clone(),
                }
            }
        }
    }

    // The coordinator's tree: the registry's entry under [`COORDINATOR`](builder_pool::COORDINATOR), else the common directory's
    // parent - today's clone (D3).
    #[must_use]
    pub fn coordinator(&self) -> PathBuf {
        self.coordinator.clone().unwrap_or_else(|| self.owner())
    }

    // Where the switch record (`docs/settings/switches.json`) lives: the coordinator's tree (D2) - today's clone, the same answer
    // `tiers::clone_of` gives today.
    #[must_use]
    pub fn switch_home(&self) -> PathBuf {
        self.coordinator()
    }

    // The tree a carry runs in, where today's rule says "only in the clone": the coordinator's tree.
    #[must_use]
    pub fn carry_tree(&self) -> PathBuf {
        self.coordinator()
    }

    // Where the tree of `role` is made: `<clone>-<role>` beside the clone today, `<checkout>/.worktrees/<role>` in the new layout.
    // A role is the tree's own word - `land`, `check`, `b1` (a builder's, `b<N>`), `pages`, `coordinator`.
    #[must_use]
    pub fn role_tree(&self, role: &str) -> PathBuf {
        match self.shape() {
            Shape::Layout => self.main_checkout().join(WORKTREES).join(role),
            Shape::Clone => {
                let clone = self.owner();
                let name = clone.file_name().unwrap_or_default().to_string_lossy();
                let beside = clone.parent().unwrap_or(&clone);
                beside.join(format!("{name}-{role}"))
            }
        }
    }

    // Where an entry of today's clone's git directory goes at step 9's move-in (463 T91): a [`TREE_RECORDS`] record into the
    // coordinator's own git directory, where its readers look from the coordinator's tree; every other entry into the common one.
    // Today both answers are the clone's `.git`.
    #[must_use]
    pub fn home_of(&self, entry: &str) -> PathBuf {
        if TREE_RECORDS.contains(&entry) {
            own_git_dir(&self.coordinator())
        } else {
            self.common.clone()
        }
    }

    // The directory the trees stand in under the main checkout, where the entries every tree shares stand beside them (D1):
    // `<mirror>/.clones` today, `<checkout>/.worktrees` in the new layout.
    #[must_use]
    pub fn trees_dir(&self) -> PathBuf {
        let dir = match self.shape() {
            Shape::Layout => WORKTREES,
            Shape::Clone => CLONES,
        };
        self.main_checkout().join(dir)
    }

    // The research claims sheet (its lock is `<sheet>.lock` beside it): the main checkout's file, in [`Self::trees_dir`] (463 T92,
    // D1). Neither a tree's own git dir nor the common dir: the sheet is every session's at once, and today's clones each hold
    // a common dir of their own, so only the main checkout is shared in both shapes.
    #[must_use]
    pub fn claims_sheet(&self) -> PathBuf {
        self.trees_dir().join(CLAIMS_SHEET)
    }

    // The common directory's parent: the repository's own working tree (the clone today, `/diagram` in the new layout).
    fn owner(&self) -> PathBuf {
        self.common.parent().unwrap_or(&self.common).to_path_buf()
    }
}

// The git common directory of the tree holding `path`, from the files alone: the nearest `.git` above the path's real form - a
// directory is the answer; a file names its git directory (`gitdir:`, relative to the file or absolute), whose `commondir`
// (relative to it, `../..`) names the common one, or, with no `commondir`, is the answer. None where no `.git` stands above, or a
// `.git` file names no `gitdir:`. The answer is canonical where it exists; a `commondir` naming nothing is joined onto the git
// directory's real form, so it reads `<clone>/g/nowhere`, never `<tree>/../g/nowhere` (475 T01).
#[must_use]
pub fn common_dir(path: &Path) -> Option<PathBuf> {
    let start = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let found = start
        .ancestors()
        .map(|a| a.join(".git"))
        .find(|g| g.exists())?;
    if found.is_dir() {
        return Some(found);
    }
    let named = named_by(&found)?;
    let dir = named.canonicalize().unwrap_or(named);
    let common = match std::fs::read_to_string(dir.join("commondir")) {
        Ok(common) => dir.join(common.trim()),
        Err(_) => dir,
    };
    Some(common.canonicalize().unwrap_or(common))
}

// The git directory of exactly the tree whose top is `tree` - its OWN, where a per-tree state file is kept: `tree/.git` where that
// is a directory (or stands nowhere), else the directory its `.git` file names (`gitdir:`, relative to the tree or absolute) -
// `<common>/worktrees/<id>` for a linked worktree, the coordinator's `/diagram/.git/worktrees/coordinator` in the new layout. Never
// an ancestor's and never the common directory: a scratch tree with no git of its own answers inside itself (feature 463 T82; the
// reader of `claims-searched.json` and migration.md's step 8 move both ask it).
#[must_use]
pub fn own_git_dir(tree: &Path) -> PathBuf {
    let dot = tree.join(".git");
    named_by(&dot).unwrap_or(dot)
}

// The git directory a worktree's `.git` FILE names (`gitdir:`), joined onto the file's directory; None where `dot` is no such file.
fn named_by(dot: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(dot).ok()?;
    let named = Path::new(text.trim().strip_prefix("gitdir:")?.trim());
    Some(dot.parent()?.join(named))
}

// GUARD_EDIT_OK: feature 475 T01 - the common directory of a `.git` file is the layout resolver's
// The git dir a worktree shares with its clone (`common_git_dir`): `<clone>/.git` today, `/diagram/.git` from any tree under
// `/diagram/.worktrees/` in the new layout - both shapes, since it follows the tree's own `.git` file and `commondir` (463 T007, the
// test `the_common_dir_and_the_log_resolve_from_every_tree`, 476 T07). A `.git` file is read by [`common_dir`], the one
// resolver (475 T01, once it normalized a `commondir` naming nothing, the case `the_edges_of_a_value_and_a_path` pins); anything
// else keeps `<root>/.git` and never walks up past a root with no `.git`, as that walk would.
#[must_use]
pub fn common_git_dir(root: &Path) -> PathBuf {
    let g = root.join(".git");
    let names_one = std::fs::read_to_string(&g).is_ok_and(|t| {
        t.trim()
            .strip_prefix("gitdir:")
            .is_some_and(|d| !d.is_empty())
    });
    if !names_one {
        return g;
    }
    common_dir(root).unwrap_or(g)
}

// A feature's event log (`event_log.log_path`): under `L7R_EVENTS_DIR`, else the clone's common git dir; `_unassigned` for no feature.
#[must_use]
pub fn log_path(root: &Path, feature: &str) -> PathBuf {
    log_path_in(root, feature, &crate::env::opt)
}

// [`log_path`] with its environment given (feature 451 T38: a gate crate passes the reader its root carries, `l7r_base::env::Rooted`).
#[must_use]
pub fn log_path_in(root: &Path, feature: &str, env: &dyn Fn(&str) -> Option<String>) -> PathBuf {
    let base = env("L7R_EVENTS_DIR")
        .filter(|d| !d.is_empty())
        .map_or_else(|| common_git_dir(root).join("l7r-events"), PathBuf::from);
    base.join(format!(
        "{}.jsonl",
        if feature.is_empty() {
            "_unassigned"
        } else {
            feature
        }
    ))
}

#[cfg(test)]
mod tests;
