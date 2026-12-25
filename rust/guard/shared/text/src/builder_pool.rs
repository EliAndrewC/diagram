// The builder pool's registry. A builder's worktree is one of a standing pool, handed out and released by `make builder-tree` and
// never made or removed by hand: a fresh tree has no build cache, and its first closing checks take 14 to 30 minutes where a warm
// tree's take about one.
//
// The registry is `<git common dir>/builder-pool.json`, `{"trees": [{"tree", "feature", "tasks", "since"}]}`: the pool's trees in
// the order made, each free (`tasks` empty) or held by the tasks named. A held entry may also carry `start` and `base`
// ([`Started`]) and `crates` ([`crates_of`]). A tree belongs to the pool because the registry lists it, not because of its name,
// so a tree made elsewhere can be adopted without a rename. A rename would chill its cache, since cargo's fingerprints hold the
// workspace's absolute path. The gate's `builder-tree` writes the registry (`rust/gate/crates/task_tree/src/builder_tree.rs`);
// the guards read it (`rust/guard/run_state/src/guards/builder_pool_hooks.rs`).
//
// A tree's build cache is `<cache root>/<the tree's directory name>` (`scripts/gates/l7r-gate.sh`, `scripts/hooks/l7r-guard.sh`).

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::{json, Value};

use crate::kept_text::{kept, Last};

// The registry's file, in the git common directory.
pub const FILE: &str = "builder-pool.json";
// The builder count that the pool's cap is built on where the clone records none (the cap is this plus [`SPARE`]). A GUESS: the
// most builders that had been run at once when it was set, each tree's cache taking about 9 GB.
// PROCESS: MEASURED_MAX_BUILDERS.cap_follows_count
pub const CAP: usize = 4;

// The trees past the builder count, where the clone records no `tree-spare` (`l7r_lane::tiers::TREE_SPARE`): room for two repairs
// and one fix-up while every builder is at work. At a cap of the builder count alone, a repair's or fix-up's tree stands past it,
// and `rust/gate/crates/task_tree/src/builder_tree/shed.rs` drops it with its build cache at its first release, which costs the
// next one 14 to 30 minutes of compiling. The three is the GM's figure, unmeasured; the disk floor (`L7R_DISK_FLOOR_GB`) is what
// guards the space the caches take.
// PROCESS: BUILDER_TREES_FROM_POOL.shed_past_count
pub const SPARE: usize = 3;

// The pool's cap: the builder count `recorded` in the clone (`make builders-set`; else [`CAP`]) plus the `spare` trees it records
// (else [`SPARE`]). The caller reads both records (`l7r_lane::tiers::builders_at`, `tree_spare_at`). No environment variable moves it:
// one shell's exported count would stand over the recorded one for every program it starts.
// PROCESS: MEASURED_MAX_BUILDERS.cap_follows_count
#[must_use]
pub fn cap(recorded: Option<usize>, spare: Option<usize>) -> usize {
    recorded.unwrap_or(CAP) + spare.unwrap_or(SPARE)
}

// The landing lane's reserved holder: the lane's tree stands in the registry held by this one word as its task, with no feature.
// So it is never free, no handout takes it, no landing frees it and the cache sweep keeps it
// (`rust/guard/upkeep/src/guards/scratch_sweep_hooks/sweep/evict.rs`). It is no builder's: [`read`] leaves it out, so that every
// count of trees taken from there is a count of builders; [`read_all`] is the registry whole, for whoever writes it or needs a
// tool's tree.
pub const LANE: &str = "lane";

// The correctness tier's reserved holder: its tree is made once by the pool (`builder-tree check`) and held by this one word as
// the lane's is by [`LANE`] - never free, never handed out, outside the cap, kept by the sweep.
pub const CHECK: &str = "check";

// The coordinator's reserved holder: the coordinator's tree is held by this one word as the lane's is by [`LANE`]. Its entry also
// decides the repository's layout: `crate::layout` reads the worktree layout exactly where the registry holds one.
pub const COORDINATOR: &str = "coordinator";

// The trees made for a tool, by their directory's name: the coordinator's, the lane's (`land`), the correctness tier's, the map
// reviews' (`review`), the page sessions' (`pages`) and the tooling landings' (`tooling`). None is ever a builder's, whatever the
// registry says of it: only three of them have a reserved holder, and the others stand in the registry as free, so a reading by
// holder alone would hand `review` to a builder.
pub const ROLES: [&str; 6] = [COORDINATOR, "land", CHECK, "review", "pages", "tooling"];

// A research queue's own tree, taken at its start and given back at its end: `pages`, then `pages2`, `pages3`, as many as the
// knob `research-trees` says. A light tree would not do in its place: it is held by a task and handed in by it, and a queue has
// neither; a light tree also refuses the tool builds that a queue's checks make; and a queue there would take a documents
// builder's place.
pub const PAGES_NAME: &str = "pages";

// The pages role the tree at `path` is made for, by its directory's name: `pages`, or `pages<N>` from 2 up, or either after an old
// clone's `<clone>-`; None for any other.
#[must_use]
pub fn pages_role(path: &Path) -> Option<String> {
    let name = path.file_name()?.to_string_lossy().into_owned();
    let role = name.rsplit_once('-').map_or(&*name, |(_, role)| role);
    let n = role.strip_prefix(PAGES_NAME)?;
    let numbered = !n.starts_with(['0', '+']) && n.parse::<usize>().is_ok_and(|n| n > 1);
    (n.is_empty() || numbered).then(|| role.to_owned())
}

// The role of the `n`th pages tree, from 1: `pages`, `pages2`, `pages3`.
#[must_use]
pub fn pages_nth(n: usize) -> String {
    if n < 2 {
        PAGES_NAME.to_owned()
    } else {
        format!("{PAGES_NAME}{n}")
    }
}

// The light trees: a second set of builders' trees beside the Rust ones, named `light<N>`, for tasks that compile nothing. They
// have no build cache and are counted on their own (`l7r_lane::tiers::lights`), never against the Rust count. A light tree is a builder's:
// [`read`] gives it, so its hold is found by its task as any other is, and whatever counts Rust builders leaves it out by
// [`Tree::light`]. It is known by its directory's name, as [`Tree::role`]'s are, because the registry's entry has no field for
// it.
pub const LIGHT_NAME: &str = "light";
// The light builders at once where the clone records no `builders-light`. A GUESS: more than one was wanted, and two is the least
// that is. At 0 no task is light, and every handout, count and line is as if there were no such set.
// PROCESS: MEASURED_MAX_BUILDERS.light_counted_apart
pub const LIGHT: usize = 2;

// Whether the tree at `path` is a light builder's, by its directory's name: `light<N>`, or `<clone>-light<N>` beside an old clone
// (`Layout::role_tree`).
#[must_use]
pub fn is_light(path: &Path) -> bool {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let role = name.rsplit_once('-').map_or(&*name, |(_, role)| role);
    role.strip_prefix(LIGHT_NAME)
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

// The name of an environment variable that is refused where a command is given it (`l7r_lane::tiers::env_refusal`), because the
// hand-in's base is a setting of the whole clone: the knob `hand-in-base` in its switch record, which says where `make
// builder-done` applies a builder's work and so where that work lands. The hand-in, the start of its runner, the handout, the
// lane's wake and the Stop rule all read it through `l7r_lane_facts::knobs::hand_in_base`, which reads the word by [`hand_in_base`], so
// that they never disagree. Were each to have a default of its own, work could be handed in where no runner starts to land it.
// The reading of the word is here because the guard and the gate share it, and the guard reaches no gate crate.
pub const HAND_IN_BASE: &str = "HAND_IN_BASE";

// Where a hand-in applies the work (the knob `hand-in-base`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Base {
    // `clone`: the clone's HEAD; the coordinator carries and lands in its clone.
    Clone,
    // `origin`, or unset: `origin/main` after a fetch; the lane lands.
    Origin,
    // `staged`: `staging`'s tip, from which work goes on to `develop` and then `main`.
    Staged,
}

// The hand-in base's value read: unset or empty is `origin`; any word but the three is refused.
//
// # Errors
// A value that is none of `origin`, `clone` and `staged`, in words that name all three.
pub fn hand_in_base(value: Option<&str>) -> Result<Base, String> {
    match value.unwrap_or_default() {
        "" | "origin" => Ok(Base::Origin),
        "clone" => Ok(Base::Clone),
        "staged" => Ok(Base::Staged),
        other => Err(format!("the hand-in base (hand-in-base) is origin (origin/main after a fetch, phase 2, the default), clone (the clone's HEAD, phase 1) or staged (staging's tip, the three branches), not {other:?}")),
    }
}

// One pool tree: where it is, and the feature and tasks holding it since `since` (free since then where `tasks` is empty).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Tree {
    pub tree: PathBuf,
    pub feature: String,
    pub tasks: Vec<String>,
    pub since: String,
}

impl Tree {
    // No task holds it.
    #[must_use]
    pub fn free(&self) -> bool {
        self.tasks.is_empty()
    }

    // It is the landing lane's tree: held by [`LANE`] alone.
    #[must_use]
    pub fn lane(&self) -> bool {
        self.tasks.len() == 1 && self.tasks[0] == LANE
    }

    // It is the correctness tier's tree: held by [`CHECK`] alone.
    #[must_use]
    pub fn check(&self) -> bool {
        self.tasks.len() == 1 && self.tasks[0] == CHECK
    }

    // It is the coordinator's tree: held by [`COORDINATOR`] alone.
    #[must_use]
    pub fn coordinator(&self) -> bool {
        self.tasks.len() == 1 && self.tasks[0] == COORDINATOR
    }

    // It is a tool's tree, no builder's: the lane's, the correctness tier's or the coordinator's ([`LANE`], [`CHECK`],
    // [`COORDINATOR`]), or one named for a tool's role ([`Tree::role`]) whoever holds it.
    #[must_use]
    pub fn reserved(&self) -> bool {
        self.lane() || self.check() || self.coordinator() || self.role()
    }

    // It is a light builder's tree, `light<N>` ([`LIGHT_NAME`]): no build cache, outside the Rust builders' count.
    #[must_use]
    pub fn light(&self) -> bool {
        is_light(&self.tree)
    }

    // Its directory is named for one of [`ROLES`], or it is a further pages tree ([`pages_role`]): `<role>` under `.worktrees/`,
    // `<clone>-<role>` beside an old clone. So it is a tool's tree, never handed out, counted or offered as a builder's whatever
    // the registry says of it.
    #[must_use]
    pub fn role(&self) -> bool {
        let name = self.tree.file_name().unwrap_or_default().to_string_lossy();
        ROLES
            .iter()
            .any(|r| *name == **r || name.ends_with(&format!("-{r}")))
            || pages_role(&self.tree).is_some()
    }

    // Who holds it, as a reader names it: `451 T285`, `T285` with no feature, `lane`, `free`.
    #[must_use]
    pub fn holder(&self) -> String {
        if self.free() {
            "free".to_owned()
        } else {
            format!("{} {}", self.feature, self.tasks.join(","))
                .trim()
                .to_owned()
        }
    }
}

// The builders' trees of the clone whose git common directory is `common`, the tools' trees left out ([`Tree::reserved`]); empty
// where none was ever made or the file cannot be read.
#[must_use]
pub fn read(common: &Path) -> Vec<Tree> {
    let mut trees = read_all(common);
    trees.retain(|t| !t.reserved());
    trees
}

// The builder's tree that holds `feature`'s `task`, `feature` being its number or its directory's name. Each held task is read by
// its own feature ([`crate::names::own`]), since a repair that spans features holds tasks such as `489:T78`. None where no
// builder's tree holds it.
#[must_use]
pub fn holding(common: &Path, feature: &str, task: &str) -> Option<PathBuf> {
    let number = |f: &str| f.split('-').next().unwrap_or_default().to_owned();
    let holds = |t: &Tree| {
        t.tasks.iter().any(|held| {
            let (f, id) = crate::names::own(&t.feature, held);
            id == task && number(f) == number(feature)
        })
    };
    read(common).into_iter().find(holds).map(|t| t.tree)
}

thread_local! {
    // The registry's last text and its parse ([`crate::kept_text`]): each reading of a clone's layout asks the registry.
    static LAST: Last<Value> = const { RefCell::new(None) };
}

// The registry's file parsed; null where there is none or it does not parse.
fn registry(common: &Path) -> Arc<Value> {
    let text = std::fs::read_to_string(common.join(FILE)).unwrap_or_default();
    LAST.with(|last| kept(last, text, |t| serde_json::from_str(t).ok()))
        .unwrap_or_default()
}

// The registry whole, the tools' trees in their places.
#[must_use]
pub fn read_all(common: &Path) -> Vec<Tree> {
    let text_of = |v: &Value| v.as_str().unwrap_or_default().to_owned();
    registry(common)["trees"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|t| Tree {
                    tree: PathBuf::from(text_of(&t["tree"])),
                    feature: text_of(&t["feature"]),
                    tasks: t["tasks"]
                        .as_array()
                        .map(|l| l.iter().map(text_of).collect())
                        .unwrap_or_default(),
                    since: text_of(&t["since"]),
                })
                .collect()
        })
        .unwrap_or_default()
}

// Where a held tree started: the registry's entry for a held tree records its `start`, the clone's `start-base` at the handout,
// and its base's commit, so that a hand-in follows the start its tree had, whatever the knob says later. It is kept on the entry
// beside [`Tree`]'s fields and not in them, because [`Tree`] is built field by field in many places that know nothing of it;
// [`write`] keeps it while the entry's hold is the same, and drops it at the release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Started {
    pub start: String,
    pub base: String,
}

// The ref a tree's own base is kept at until its release: `refs/l7r/base/<feature>-<tasks>`, the tasks joined by `-`. Another
// feature's task is written under its own feature, as the task branch names it ([`crate::names::branch_of`]), because git takes
// no ref name with a `:` in it.
#[must_use]
pub fn base_ref(feature: &str, tasks: &[String]) -> String {
    let tasks: Vec<&str> = tasks.iter().map(String::as_str).collect();
    let branch = crate::names::branch_of(feature, &tasks);
    let name = branch.trim_start_matches("task/").replace('+', "-");
    format!("refs/l7r/base/{name}")
}

// The registry's entries as written.
fn entries(common: &Path) -> Vec<Value> {
    registry(common)["trees"]
        .as_array()
        .cloned()
        .unwrap_or_default()
}

// The entry `e` is the tree `tree`'s.
fn is_of(e: &Value, tree: &Path) -> bool {
    e["tree"].as_str().map(Path::new) == Some(tree)
}

// The start the registry records for the held tree `tree`, none where it records none.
#[must_use]
pub fn started(common: &Path, tree: &Path) -> Option<Started> {
    let entry = entries(common).into_iter().find(|e| is_of(e, tree))?;
    Some(Started {
        start: entry["start"].as_str()?.to_owned(),
        base: entry["base"].as_str()?.to_owned(),
    })
}

// `started` recorded on the registry's entry for the held tree `tree`, the rest of the pool as it stands. The caller holds the
// registry's turn.
//
// # Errors
// No held entry for `tree`; the file cannot be written.
pub fn set_started(common: &Path, tree: &Path, started: &Started) -> Result<(), String> {
    let mut list = entries(common);
    let held =
        |e: &&mut Value| is_of(e, tree) && e["tasks"].as_array().is_some_and(|t| !t.is_empty());
    let Some(entry) = list.iter_mut().find(held) else {
        return Err(format!(
            "{} is held in no entry of the pool",
            tree.display()
        ));
    };
    entry["start"] = json!(started.start);
    entry["base"] = json!(started.base);
    put(common, &list)
}

// The crates a held tree's brief named (`make builder-brief CRATE=`), kept on the tree's entry as `crates` and not as a field of
// [`Tree`], as [`Started`] is. The overlap rule (`builder_queue::policy::held`) reads them for a held tree whose task lines name
// no path. Empty where the brief named none or no entry is the tree's.
#[must_use]
pub fn crates_of(common: &Path, tree: &Path) -> Vec<String> {
    entries(common)
        .into_iter()
        .find(|e| is_of(e, tree))
        .and_then(|e| e["crates"].as_array().cloned())
        .map(|a| {
            a.iter()
                .filter_map(|c| c.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

// `crates` kept on the held tree `tree`'s entry ([`crates_of`]), none clearing them. The caller holds the registry's turn.
//
// # Errors
// No held entry for `tree`; the file cannot be written.
pub fn set_crates(common: &Path, tree: &Path, crates: &[String]) -> Result<(), String> {
    let mut list = entries(common);
    let held =
        |e: &&mut Value| is_of(e, tree) && e["tasks"].as_array().is_some_and(|t| !t.is_empty());
    let Some(entry) = list.iter_mut().find(held) else {
        return Err(format!(
            "{} is held in no entry of the pool",
            tree.display()
        ));
    };
    entry["crates"] = json!(crates);
    put(common, &list)
}

// The pool written whole, through a file beside it, so a reader never sees half of one; a held entry's [`Started`] and its brief's
// crates ([`crates_of`]) kept while its hold is the one they were recorded for.
//
// # Errors
// The file cannot be written or moved into place.
pub fn write(common: &Path, trees: &[Tree]) -> Result<(), String> {
    let was = entries(common);
    let list: Vec<Value> = trees
        .iter()
        .map(|t| {
            let mut entry =
                json!({"tree": t.tree, "feature": t.feature, "tasks": t.tasks, "since": t.since});
            let same = was.iter().find(|e| {
                is_of(e, &t.tree)
                    && e["feature"] == t.feature.as_str()
                    && e["tasks"] == json!(t.tasks)
            });
            if let Some(e) = same.filter(|_| !t.free()) {
                for key in ["start", "base", "crates"] {
                    if e[key].is_string() || e[key].is_array() {
                        entry[key] = e[key].clone();
                    }
                }
            }
            entry
        })
        .collect();
    put(common, &list)
}

// The registry's entries written whole, through a file beside it.
fn put(common: &Path, list: &[Value]) -> Result<(), String> {
    let text = format!("{:#}\n", json!({ "trees": list }));
    let path = common.join(FILE);
    let tmp = common.join(format!("{FILE}.tmp"));
    std::fs::write(&tmp, text)
        .and_then(|()| std::fs::rename(&tmp, &path))
        .map_err(|e| format!("{}: {e}", path.display()))
}

// Every builder's pool tree of every repository found from the clones directory ([`across`]), the tools' trees left out
// ([`read`]): what the brief and workflow guards count.
#[must_use]
pub fn pools(clones: &Path) -> Vec<Tree> {
    across(clones, read)
}

// Every tree that those registries name, the tools' in their places ([`read_all`]): what the removal guard protects, or a hand
// removal of the lane's tree or its warm cache would pass.
// PROCESS: BUILDER_TREES_FROM_POOL.removed_by_pool
#[must_use]
pub fn pools_all(clones: &Path) -> Vec<Tree> {
    across(clones, read_all)
}

// `reader` over each git common directory once: that of the checkout holding `clones`, then that of each tree under `clones` in
// name order. Each is resolved by [`layout::common_dir`](crate::layout::common_dir), because a worktree's `.git` is a file that
// names its clone's, and `<tree>/.git` read as a directory would give an empty pool. A directory with no `.git` of its own is
// skipped, never resolved upward.
fn across(clones: &Path, reader: fn(&Path) -> Vec<Tree>) -> Vec<Tree> {
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(clones)
        .map(|d| d.filter_map(Result::ok).map(|e| e.path()).collect())
        .unwrap_or_default();
    dirs.sort();
    let mut commons: Vec<PathBuf> = Vec::new();
    for dir in clones
        .parent()
        .into_iter()
        .chain(dirs.iter().map(PathBuf::as_path))
    {
        let common = dir
            .join(".git")
            .exists()
            .then(|| crate::layout::common_dir(dir))
            .flatten();
        if let Some(common) = common.filter(|c| !commons.contains(c)) {
            commons.push(common);
        }
    }
    commons.iter().flat_map(|c| reader(c)).collect()
}

// The build cache of `tree` under the cache's root: named for the tree's directory.
#[must_use]
pub fn cache(root: &Path, tree: &Path) -> PathBuf {
    root.join(tree.file_name().unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Catches a registry parsed again for the text it was just parsed from, and a kept one that answers for a changed, a broken or a
    // missing file.
    #[test]
    fn the_registry_is_parsed_once_for_each_text_it_holds() {
        let t = l7r_os::tempdir::TempDir::new("pool-kept");
        let put = |text: &str| std::fs::write(t.path().join(FILE), text).unwrap();
        let named = || -> Vec<PathBuf> { read_all(t.path()).into_iter().map(|t| t.tree).collect() };
        put(r#"{"trees": [{"tree": "/b1"}]}"#);
        assert!(Arc::ptr_eq(&registry(t.path()), &registry(t.path())));
        assert_eq!(named(), [PathBuf::from("/b1")]);
        put(r#"{"trees": [{"tree": "/b2"}]}"#);
        assert_eq!(named(), [PathBuf::from("/b2")]);
        assert_eq!(entries(t.path()).len(), 1);
        put("{");
        assert!(named().is_empty());
        std::fs::remove_file(t.path().join(FILE)).unwrap();
        assert!(named().is_empty() && entries(t.path()).is_empty());
    }

    // A light tree is known by its name alone, held or free, and is a builder's tree, no tool's.
    #[test]
    fn a_light_tree_is_named_so_and_is_no_tool_s() {
        let named = |n: &str| Tree {
            tree: PathBuf::from("/d/.worktrees").join(n),
            feature: String::new(),
            tasks: Vec::new(),
            since: String::new(),
        };
        assert!(named("light1").light() && named("light12").light());
        assert!(named("repo-light2").light());
        for other in ["b1", "light", "lightly", "light1x", "land"] {
            assert!(!named(other).light(), "{other}");
        }
        assert!(!named("light1").reserved());
    }

    // Asserts BUILDER_TREES_FROM_POOL.removed_by_pool.
    #[test]
    fn the_registry_round_trips_and_the_checkout_s_pool_is_found() {
        // the checkout holds the common directory, its trees under `.worktrees/`
        let dir = l7r_os::tempdir::TempDir::new("builder-pool");
        let common = dir.join(".git");
        std::fs::create_dir_all(&common).unwrap();
        let clones = dir.join(".clones");
        assert!(read(&common).is_empty());
        let held = Tree {
            tree: dir.join(".worktrees/b1"),
            feature: "451".to_owned(),
            tasks: vec!["T285".to_owned(), "T286".to_owned()],
            since: "2026-11-26T00:00:00Z".to_owned(),
        };
        let free = Tree {
            tree: dir.join(".worktrees/b2"),
            feature: String::new(),
            tasks: Vec::new(),
            since: String::new(),
        };
        let bare = Tree {
            feature: String::new(),
            ..held.clone()
        };
        write(&common, &[held.clone(), free.clone()]).unwrap();
        assert_eq!(read(&common), vec![held.clone(), free.clone()]);
        assert_eq!(pools(&clones), vec![held.clone(), free.clone()]);
        assert!(pools(&dir.join("none/.clones")).is_empty());
        assert!(free.free() && !held.free());
        assert_eq!(
            (held.holder(), free.holder(), bare.holder()),
            (
                "451 T285,T286".to_owned(),
                "free".to_owned(),
                "T285,T286".to_owned()
            )
        );
        assert_eq!(cache(Path::new("/c"), &held.tree), PathBuf::from("/c/b1"));
        // the lane's tree: in the registry whole, out of the builders' reading, named by its holder
        let lane = Tree {
            tree: dir.join(".worktrees/land"),
            feature: String::new(),
            tasks: vec![LANE.to_owned()],
            since: String::new(),
        };
        write(&common, &[lane.clone(), held.clone()]).unwrap();
        assert_eq!(read_all(&common), vec![lane.clone(), held.clone()]);
        assert_eq!(read(&common), vec![held.clone()]);
        assert_eq!(pools(&clones), vec![held.clone()]);
        assert_eq!(pools_all(&clones), vec![lane.clone(), held.clone()]);
        assert!(lane.lane() && !held.lane() && !free.lane() && lane.holder() == "lane");
        // the correctness tier's tree: reserved as the lane's is, out of the builders' reading, kept by the whole one
        let check = Tree {
            tasks: vec![CHECK.to_owned()],
            ..lane.clone()
        };
        write(&common, &[check.clone(), held.clone()]).unwrap();
        assert_eq!(read(&common), vec![held.clone()]);
        assert_eq!(read_all(&common), vec![check.clone(), held.clone()]);
        assert!(check.check() && check.reserved() && !check.lane() && lane.reserved());
        assert!(!held.reserved() && !free.reserved() && check.holder() == "check");
        // the coordinator's tree: reserved as the lane's is, out of the builders' reading, kept by the whole one
        let coordinator = Tree {
            tasks: vec![COORDINATOR.to_owned()],
            ..lane.clone()
        };
        write(&common, &[coordinator.clone(), held.clone()]).unwrap();
        assert_eq!(read(&common), vec![held.clone()]);
        assert_eq!(read_all(&common), vec![coordinator.clone(), held.clone()]);
        assert!(coordinator.coordinator() && coordinator.reserved() && !coordinator.lane());
        assert!(!coordinator.check() && !lane.coordinator() && !held.coordinator());
        assert_eq!(coordinator.holder(), "coordinator");
        assert_eq!(
            base_ref("461", &["T1".to_owned(), "T2".to_owned()]),
            "refs/l7r/base/461-T1-T2"
        );
        // another feature's task is written under its own feature, a name git takes
        let spanning = base_ref("490", &["T65".to_owned(), "489:T80".to_owned()]);
        assert_eq!(spanning, "refs/l7r/base/490-T65-489-T80");
        let alone = base_ref("490", &["489:T80".to_owned()]);
        assert_eq!(alone, "refs/l7r/base/489-T80");
        // a registry that cannot be written says where
        let err = write(&dir.join("gone"), &[]).unwrap_err();
        assert!(err.contains("builder-pool.json"), "{err}");
        // one that is not the registry's shape is an empty pool
        std::fs::write(common.join(FILE), "{\"trees\": 3}").unwrap();
        assert!(read(&common).is_empty());
    }

    #[test]
    fn a_held_tree_s_start_and_crates_last_while_its_hold_does() {
        let dir = l7r_os::tempdir::TempDir::new("builder-pool-start");
        let common = dir.join(".git");
        std::fs::create_dir_all(&common).unwrap();
        let held = Tree {
            tree: dir.join(".worktrees/b1"),
            feature: "451".to_owned(),
            tasks: vec!["T285".to_owned(), "T286".to_owned()],
            since: "2026-11-26T00:00:00Z".to_owned(),
        };
        let free = Tree {
            tree: dir.join(".worktrees/b2"),
            feature: String::new(),
            tasks: Vec::new(),
            since: String::new(),
        };
        // a held tree's start is kept while the hold is the same, and dropped once it is another's or free
        write(&common, &[held.clone(), free.clone()]).unwrap();
        let at = Started {
            start: "develop".to_owned(),
            base: "abc".to_owned(),
        };
        assert!(set_started(&common, &free.tree, &at).is_err());
        assert_eq!(started(&common, &held.tree), None);
        set_started(&common, &held.tree, &at).unwrap();
        assert_eq!(started(&common, &held.tree), Some(at.clone()));
        write(&common, &[held.clone(), free.clone()]).unwrap();
        assert_eq!(started(&common, &held.tree), Some(at.clone()));
        // the brief's crates are kept as the start is, and a free tree is refused
        let crates = vec!["rust/guard/shared".to_owned()];
        assert!(set_crates(&common, &free.tree, &crates).is_err());
        assert!(crates_of(&common, &held.tree).is_empty());
        set_crates(&common, &held.tree, &crates).unwrap();
        write(&common, &[held.clone(), free.clone()]).unwrap();
        assert_eq!(crates_of(&common, &held.tree), crates);
        let other = Tree {
            tasks: vec!["T9".to_owned()],
            ..held.clone()
        };
        write(&common, &[other, free.clone()]).unwrap();
        assert_eq!(started(&common, &held.tree), None);
        assert!(crates_of(&common, &held.tree).is_empty());
    }

    // A research queue's tree is known by its name, the first with no number.
    #[test]
    fn a_pages_tree_is_named_so() {
        let role = |name: &str| pages_role(&Path::new("/r/.worktrees").join(name));
        for (name, said) in [
            ("pages", "pages"),
            ("pages2", "pages2"),
            ("pages12", "pages12"),
            ("repo-pages3", "pages3"),
        ] {
            assert_eq!(role(name).as_deref(), Some(said));
        }
        for other in [
            "pages0", "pages1", "pages02", "pagesx", "pages+2", "page", "b1",
        ] {
            assert_eq!(role(other), None, "{other}");
        }
        assert_eq!(pages_role(Path::new("/")), None);
        assert_eq!([1, 2, 3].map(pages_nth), ["pages", "pages2", "pages3"]);
    }

    #[test]
    fn a_tree_named_for_a_tools_role_is_no_builder_s_free_or_held() {
        // the registry can name a tool's tree as free, as `make layout-move` does, and the handout and the pool-idle Stop must
        // not then read it as a builder's
        let dir = l7r_os::tempdir::TempDir::new("builder-pool-role");
        let common = dir.join(".git");
        std::fs::create_dir_all(&common).unwrap();
        let free = |name: &str| Tree {
            tree: dir.join(".worktrees").join(name),
            feature: String::new(),
            tasks: Vec::new(),
            since: String::new(),
        };
        let builder = free("b1");
        let roles = ["review", "pages", "tooling", "pages2"].map(free);
        let mut all = roles.to_vec();
        all.push(builder.clone());
        write(&common, &all).unwrap();
        assert_eq!(read(&common), vec![builder.clone()]);
        assert!(roles.iter().all(|r| r.role() && r.reserved()));
        // the clone's shape names a role's tree `<clone>-<role>`; a name that merely holds a role's word is a builder's
        let old = Tree {
            tree: dir.join("diagram-backlog-review"),
            ..builder.clone()
        };
        let near = Tree {
            tree: dir.join(".worktrees/reviewer"),
            ..builder.clone()
        };
        assert!(old.role() && !near.role() && !builder.role() && !builder.reserved());
        assert!(!Tree {
            tree: PathBuf::new(),
            ..builder
        }
        .role());
    }

    // A worktree's `.git` file: `gitdir:` naming its git directory under `common`, whose `commondir` names `common`.
    fn worktree(tree: &Path, common: &Path) {
        let git = common.join("worktrees").join(tree.file_name().unwrap());
        std::fs::create_dir_all(&git).unwrap();
        std::fs::write(git.join("commondir"), "../..\n").unwrap();
        std::fs::create_dir_all(tree).unwrap();
        std::fs::write(tree.join(".git"), format!("gitdir: {}\n", git.display())).unwrap();
    }

    // Asserts BUILDER_TREES_FROM_POOL.removed_by_pool.
    #[test]
    fn the_pools_are_read_once_from_the_checkout_s_registry() {
        let held = |tree: PathBuf| Tree {
            tree,
            feature: "463".to_owned(),
            tasks: vec!["T004".to_owned()],
            since: "2026-12-01T00:00:00Z".to_owned(),
        };
        // the main checkout holds the common directory, its trees under `.worktrees/`; `.clones/` keeps only entries with no `.git`
        let dir = l7r_os::tempdir::TempDir::new("builder-pool-layouts");
        let main = dir.join("new");
        let common = main.join(".git");
        std::fs::create_dir_all(main.join(".clones/.tools")).unwrap();
        std::fs::create_dir_all(&common).unwrap();
        worktree(&main.join(".worktrees/coordinator"), &common);
        worktree(&main.join(".worktrees/b1"), &common);
        let builder = held(main.join(".worktrees/b1"));
        let coordinator = Tree {
            tasks: vec![COORDINATOR.to_owned()],
            ..held(main.join(".worktrees/coordinator"))
        };
        write(&common, &[coordinator.clone(), builder.clone()]).unwrap();
        assert_eq!(pools(&main.join(".clones")), vec![builder.clone()]);
        assert_eq!(pools_all(&main.join(".clones")), vec![coordinator, builder]);
    }

    // The builder's tree that holds a task, by its feature's number or directory name; never a tool's tree or a free one.
    #[test]
    fn a_held_task_names_its_builder_s_tree() {
        let dir = l7r_os::tempdir::TempDir::new("builder-pool-holding");
        let tree = |name: &str, feature: &str, tasks: &[&str]| Tree {
            tree: PathBuf::from(format!("/m/.worktrees/{name}")),
            feature: feature.to_owned(),
            tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
            since: String::new(),
        };
        let trees = [
            tree("check", "489", &["T5"]),
            tree("b1", "489", &["T77", "T78"]),
            tree("b2", "494", &["T78", "490:T9"]),
            tree("b3", "489", &[]),
        ];
        write(&dir, &trees).unwrap();
        for (feature, task, held) in [
            ("489", "T78", Some("/m/.worktrees/b1")),
            ("489-next", "T78", Some("/m/.worktrees/b1")),
            ("494-lane", "T78", Some("/m/.worktrees/b2")),
            ("490-x", "T9", Some("/m/.worktrees/b2")),
            ("494", "T9", None),
            ("489", "T5", None),
            ("48", "T78", None),
            ("489", "T7", None),
        ] {
            let got = holding(&dir, feature, task);
            let want = held.map(PathBuf::from);
            assert_eq!(got, want, "{feature} {task}");
        }
    }

    #[test]
    fn the_hand_in_s_base_is_origin_unless_the_knob_says_clone() {
        // with the knob unset a hand-in lands on origin/main
        for unset in [None, Some(""), Some("origin")] {
            assert_eq!(hand_in_base(unset), Ok(Base::Origin));
        }
        assert_eq!(hand_in_base(Some("clone")), Ok(Base::Clone));
        // the third value, and a refusal that names all three
        assert_eq!(hand_in_base(Some("staged")), Ok(Base::Staged));
        let err = hand_in_base(Some("elsewhere")).unwrap_err();
        assert!(
            err.contains("origin (origin/main")
                && err.contains("clone (the clone's HEAD")
                && err.contains("or staged (staging's tip")
                && err.contains("\"elsewhere\"")
        );
    }

    // The cap is the builder count plus the spare trees, each the recorded one else its default.
    // Asserts MEASURED_MAX_BUILDERS.cap_follows_count and BUILDER_TREES_FROM_POOL.shed_past_count.
    #[test]
    fn the_cap_is_the_recorded_count_and_spare_trees_else_the_defaults() {
        assert_eq!(cap(Some(2), None), 2 + SPARE);
        assert_eq!(cap(Some(6), Some(0)), 6);
        assert_eq!(cap(None, None), CAP + SPARE);
        assert_eq!(CAP + SPARE, 7);
    }
}
