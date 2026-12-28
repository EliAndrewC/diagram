// The one resolver of the repository's layout. A guard or a gate crate that needs to know where something is - the main checkout,
// the git common directory, the coordinator's tree, the switch record's home, the tree a carry runs in, where a tree of some role
// is made - should ask this module and not cut a path up by a rule of its own.
//
// A repository stands in one of two shapes:
//
// - [`Shape::Layout`], this project's: the main checkout holds the git common directory (`<checkout>/.git`), and every tree is
//   `<checkout>/.worktrees/<role>`, the coordinator's among them.
// - [`Shape::Clone`], the older one: a session clone `<mirror>/.clones/<name>` holds the common directory, its trees stand beside
//   it as `<clone>-<role>` (`-b1`, `-land`, `-check`), and the mirror is the main checkout. A repository with no pool, a test's
//   scratch world among them, reads as this one.
//
// The registry decides which, never a name: the shape is [`Shape::Layout`] exactly where the pool's registry
// (`<common>/builder-pool.json`) holds a tree under the reserved holder [`COORDINATOR`](crate::builder_pool::COORDINATOR). A tree
// that is only named `coordinator` there, held by nobody, does not count: `make layout-move` registers the new trees free first
// and reserves them last, and until then every answer must stay the old clone's.
//
// Everything here is read from files alone - `.git` a directory, or a worktree's `.git` file naming its git directory, whose
// `commondir` names the common one - so a hook or a gate's path starts no git.

use std::path::{Path, PathBuf};

use crate::builder_pool;

// The directory under the main checkout that holds every tree in [`Shape::Layout`].
pub const WORKTREES: &str = ".worktrees";

// The directory the session clones stand in, in [`Shape::Clone`].
pub const CLONES: &str = ".clones";

// The records that are a tree's own, never the repository's: each lives in the git directory of the tree that wrote it
// (`<root>/.git`, or the `.git/worktrees/<id>` that a linked tree's `.git` file names) and is read there through [`own_git_dir`].
// `claims-searched.json` is the claims crate's kept searches. `maps-state.json` is the last run of
// `rust/gate/crates/pool/src/maps.rs`; were it shared, a builder's `make maps` would set the coordinator's scope.
// `verification-state.json` is the last green gate of `rust/gate/crates/tree/src/state.rs`, a record of that one tree's content.
// The move into the new layout puts each where [`Layout::home_of`] says.
pub const TREE_RECORDS: &[&str] = &[
    "claims-searched.json",
    "maps-state.json",
    "verification-state.json",
];

// The file that the cutover (`make layout-move STEP=cutover`) writes in the old clone's git common directory, its text a JSON
// object naming the coordinator's tree (`coordinator`) and the time (`since`). While it stands, `clone_sync_hooks` refuses an
// edit in that clone and names the tree to work in. The guard and the gate both read the name from here, so neither spells the
// path.
pub const PARKED_PENDING: &str = "layout-parked-pending";

// The name of the research claims sheet, the one sheet that every session and tree shares.
pub const CLAIMS_SHEET: &str = "RESEARCH-CLAIMS.md";

// The research claims sheet seen from `at` (any path in any tree): [`Layout::claims_sheet`], or, with no repository above, the
// fixed path `/diagram/.worktrees/RESEARCH-CLAIMS.md`.
#[must_use]
pub fn claims_sheet(at: &Path) -> PathBuf {
    Layout::of(at).map_or_else(
        || Path::new("/diagram").join(WORKTREES).join(CLAIMS_SHEET),
        |l| l.claims_sheet(),
    )
}

// Which layout a repository stands in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    // A session clone holds the common directory; its trees are `<clone>-<role>` beside it.
    Clone,
    // The main checkout holds the common directory; its trees are `<checkout>/.worktrees/<role>`.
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

    // The project that `path` stands in: the nearest repository above it, its own among them, that is in [`Shape::Layout`]. A scratch
    // repository inside a tree names no coordinator, so the walk goes on past it to the project around it. None where no
    // repository above is in that shape.
    #[must_use]
    pub fn project_of(path: &Path) -> Option<Self> {
        let start = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        start
            .ancestors()
            .filter(|a| a.join(".git").exists())
            .filter_map(Self::of)
            .find(|l| l.shape() == Shape::Layout)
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

    // The layout of a repository that is being moved into [`Shape::Layout`]: its git common directory `common`, its coordinator's
    // tree `coordinator`, the registry not read. The cutover and its restore move the state in before the registry names that
    // tree, because that entry switches every reader over and so is written last; this gives them [`Self::home_of`]'s answers for
    // the layout they move into.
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

    // The git common directory: `<checkout>/.git`, or `<clone>/.git` in [`Shape::Clone`].
    #[must_use]
    pub fn common(&self) -> &Path {
        &self.common
    }

    // The main checkout: the common directory's parent. In [`Shape::Clone`] that parent is cut at `/.clones/`, which gives the
    // mirror, and stands as it is where it is in no `.clones/`.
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
    // parent, the session clone.
    #[must_use]
    pub fn coordinator(&self) -> PathBuf {
        self.coordinator.clone().unwrap_or_else(|| self.owner())
    }

    // Where the switch record (`.settings/switches.toml`) lives: the coordinator's tree.
    #[must_use]
    pub fn switch_home(&self) -> PathBuf {
        self.coordinator()
    }

    // The one tree a carry may run in: the coordinator's.
    #[must_use]
    pub fn carry_tree(&self) -> PathBuf {
        self.coordinator()
    }

    // Where the tree of `role` is made: `<checkout>/.worktrees/<role>`, or `<clone>-<role>` beside the clone in [`Shape::Clone`].
    // A role is the tree's own word: `land`, `check`, `b1` (a builder's, `b<N>`), `pages`, `coordinator`.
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

    // Where an entry of the old clone's git directory goes when it is moved into this layout: a [`TREE_RECORDS`] record into the
    // coordinator's own git directory, where its readers look from the coordinator's tree; every other entry into the common one.
    // In [`Shape::Clone`] both are the clone's `.git`.
    #[must_use]
    pub fn home_of(&self, entry: &str) -> PathBuf {
        if TREE_RECORDS.contains(&entry) {
            own_git_dir(&self.coordinator())
        } else {
            self.common.clone()
        }
    }

    // The directory the trees stand in under the main checkout, with the entries that every tree shares beside them:
    // `<checkout>/.worktrees`, or `<mirror>/.clones` in [`Shape::Clone`].
    #[must_use]
    pub fn trees_dir(&self) -> PathBuf {
        let dir = match self.shape() {
            Shape::Layout => WORKTREES,
            Shape::Clone => CLONES,
        };
        self.main_checkout().join(dir)
    }

    // The research claims sheet (its lock is `<sheet>.lock` beside it), in [`Self::trees_dir`]. It is in neither a tree's own git
    // directory nor the common one: every session writes this sheet at once, and in [`Shape::Clone`] each clone has a common
    // directory of its own, so only the main checkout is shared in both shapes.
    #[must_use]
    pub fn claims_sheet(&self) -> PathBuf {
        self.trees_dir().join(CLAIMS_SHEET)
    }

    // The common directory's parent: the main checkout, or the session clone in [`Shape::Clone`].
    fn owner(&self) -> PathBuf {
        self.common.parent().unwrap_or(&self.common).to_path_buf()
    }
}

// The git common directory of the tree holding `path`, from the files alone: the nearest `.git` above the path's real form. A
// directory is the answer. A file names its git directory (`gitdir:`, relative to the file or absolute), whose `commondir`
// (relative to it, `../..`) names the common one, or, with no `commondir`, is the answer. None where no `.git` stands above, or a
// `.git` file names no `gitdir:`. The answer is canonical where it exists; a `commondir` that names nothing is joined onto the
// git directory's real form, so the answer holds no `..` of the tree's.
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
    Some(match named.canonicalize() {
        Ok(dir) => common_of(dir),
        Err(_) => named,
    })
}

// The common git directory that `dir`, a git directory by its real path, names in its `commondir`; `dir` itself where it has none.
fn common_of(dir: PathBuf) -> PathBuf {
    let Ok(named) = std::fs::read_to_string(dir.join("commondir")) else {
        return dir;
    };
    // as git writes it for a linked worktree: two above a real path is a real path, and asks the disk nothing
    if let Some(up) = dir.ancestors().nth(2).filter(|_| named.trim() == "../..") {
        return up.to_path_buf();
    }
    let common = dir.join(named.trim());
    common.canonicalize().unwrap_or(common)
}

// The git directory of exactly the tree whose top is `tree`, its own, where a per-tree state file is kept: `tree/.git` where that
// is a directory or stands nowhere, else the directory its `.git` file names (`gitdir:`, relative to the tree or absolute), which
// is `<common>/worktrees/<id>` for a linked worktree. Never an ancestor's and never the common directory of a linked tree: a
// scratch tree with no git of its own is answered with a path inside itself.
#[must_use]
pub fn own_git_dir(tree: &Path) -> PathBuf {
    let dot = tree.join(".git");
    named_by(&dot).unwrap_or(dot)
}

// [`own_git_dir`] where the files alone settle it: `tree` has a `.git` of its own, and what it is or names holds a `HEAD`, as every git
// directory does. Canonical, as `git rev-parse --absolute-git-dir` prints it. None for anything else, which is left to git and its words.
#[must_use]
pub fn settled_git_dir(tree: &Path) -> Option<PathBuf> {
    let dir = own_git_dir(tree).canonicalize().ok()?;
    dir.join("HEAD").exists().then_some(dir)
}

// The git directory a worktree's `.git` FILE names (`gitdir:`), joined onto the file's directory; None where `dot` is no such file.
fn named_by(dot: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(dot).ok()?;
    let named = Path::new(text.trim().strip_prefix("gitdir:")?.trim());
    Some(dot.parent()?.join(named))
}

// The git directory that every tree of the repository shares, asked of a tree's root. A `.git` file that names a git directory is
// read by [`common_dir`]; anything else gives `<root>/.git`, and a root with no `.git` is never answered with an ancestor's, as
// [`common_dir`]'s walk upward would.
#[must_use]
pub fn common_git_dir(root: &Path) -> PathBuf {
    let g = root.join(".git");
    let Some(named) = named_by(&g).filter(|n| n.as_path() != root.join("")) else {
        return g;
    };
    match named.canonicalize() {
        Ok(dir) => common_of(dir),
        Err(_) => common_dir(root).unwrap_or(g),
    }
}

// A feature's event log: under `L7R_EVENTS_DIR`, else under the git common directory; `_unassigned` for no feature.
#[must_use]
pub fn log_path(root: &Path, feature: &str) -> PathBuf {
    log_path_in(root, feature, &crate::env::opt)
}

// [`log_path`] with its environment given: a gate crate passes the reader its root carries ([`crate::env::Rooted`]).
#[must_use]
pub fn log_path_in(root: &Path, feature: &str, env: &dyn Fn(&str) -> Option<String>) -> PathBuf {
    log_in(&events_dir(&|| common_git_dir(root), env), feature)
}

// The directory of the event logs: `L7R_EVENTS_DIR`, else under the git common directory, which `common` is asked for only then.
#[must_use]
pub fn events_dir(common: &dyn Fn() -> PathBuf, env: &dyn Fn(&str) -> Option<String>) -> PathBuf {
    env("L7R_EVENTS_DIR")
        .filter(|d| !d.is_empty())
        .map_or_else(|| common().join("l7r-events"), PathBuf::from)
}

// The log of `feature` in the directory of the event logs.
#[must_use]
pub fn log_in(events: &Path, feature: &str) -> PathBuf {
    events.join(format!(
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
