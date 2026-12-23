// THE BUILDER POOL'S REGISTRY (feature 451 T285; the GM, 2026-11-26: "we should make it so that whatever tooling we use to create
// worktrees automatically enforces and performs the correct behavior without the opportunity for this kind of mistake in the
// future"). A builder's worktree is one of a clone's standing pool, handed out and released by `make builder-tree` and never made or
// removed by hand: on 2026-11-26 the coordinating session made a fresh worktree for each builder and deleted it and its build cache
// after the landing, so 21 of 22 code builders ran cold, a first closing-checks run of 14-30 minutes against about one minute warm
// (`docs/process/process-decisions.md`, "Two code builders at once").
//
// The registry is `<git common dir>/builder-pool.json`, `{"trees": [{"tree", "feature", "tasks", "since"}]}`: the pool's trees in
// the order made, each free (`tasks` empty) or held by the tasks named. MEMBERSHIP IS THE REGISTRY, NOT A NAME: a new tree is
// `<clone>-b<N>`, but the three trees of 2026-11-26 were adopted under their own names, because renaming a tree chills its cache
// (measured 2026-11-26: `git worktree move` and the cache directory moved with it, the tool build went from 0.11 s to 66.5 s and the
// guard's test build from 0.08 s to 41.7 s - cargo's fingerprints hold the workspace's absolute path; moved back, 68.3 s and
// 41.7 s again). The gate's `builder-tree` writes it (`rust/gate/crates/task_tree/src/builder_tree.rs`); the guard reads it
// (`rust/guard/run_state/src/guards/builder_pool_hooks.rs`).
//
// A tree's build cache is `<cache root>/<the tree's directory name>` (`scripts/gates/l7r-gate.sh`, `scripts/hooks/l7r-guard.sh`).
// GUARD_EDIT_OK: feature 451 T285 - a new operation, the builder pool's registry, which the gate writes and the new guard reads

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

// The registry's file, in the git common directory.
pub const FILE: &str = "builder-pool.json";
// The builder count the pool's cap is built on where the clone records none (499 T89: the cap is this plus [`SPARE`]). GUESS: the
// largest count of builders at once that was ever run (four, 2026-11-26's comment batches), each tree's cache about 9 GB; the count
// worth running is 451 T284's to measure.
// PROCESS: `MEASURED_MAX_BUILDERS`
pub const CAP: usize = 4;

// GUARD_EDIT_OK: feature 499 T89 - the pool's cap derived as the builder count plus its spare trees
// THE TREES PAST THE BUILDER COUNT (499 T89; the GM 2026-12-21 ~06:05Z: "the tree limit should effectively be the builder limit plus
// three ... two repairs and one fix-up running while all builders were active") where the clone records no `tree-spare`
// (`l7r_lane::tiers::TREE_SPARE`). At a cap of the builder count alone, a repair's or fix-up's tree stood past it and `task_tree`'s
// `shed.rs` dropped it with its build cache at its first release: b4 four times on 2026-12-21 (02:16, 05:22, 05:43, 05:56Z), 14 to 30
// minutes of compiling each. The GM's three, unmeasured; the disk floor (`L7R_DISK_FLOOR_GB`) stays the guard on the caches' space.
// PROCESS: GUESS
pub const SPARE: usize = 3;

// The pool's cap: `var` (`L7R_BUILDER_POOL`'s value) where it names a number, else the builder count `recorded` in the clone (`make
// builders-set`, 461 T161; `l7r_lane::tiers::builders_at`, read by the caller; else [`CAP`]) plus the `spare` trees it records
// (`l7r_lane::tiers::tree_spare_at`, read by the caller; else [`SPARE`]).
#[must_use]
pub fn cap(var: &str, recorded: Option<usize>, spare: Option<usize>) -> usize {
    var.parse()
        .unwrap_or_else(|_| recorded.unwrap_or(CAP) + spare.unwrap_or(SPARE))
}

// THE LANE'S RESERVED HOLDER (feature 461 T13, plan D1): the landing lane's tree, `<clone>-land`, is in the registry held by this one
// word as its task, no feature - so it is never free, no handout takes it, no landing frees it (a hold naming no feature), and the
// cache sweep keeps it (`scratch_sweep_hooks/sweep/evict.rs`, 451 T526). It is no builder's: [`read`] leaves it out, so every count
// of builders' trees - the queue's `alone` and idle rules, the sampler's - is a count of builders; [`read_all`] is the registry
// whole, for its one writer and the sweep.
// GUARD_EDIT_OK: feature 461 T13 - a new operation, the lane's tree in the pool's registry under a reserved holder
pub const LANE: &str = "lane";

// THE CORRECTNESS TIER'S RESERVED HOLDER (feature 461 T135, plan D20): its tree, `<clone>-check`, is made once by the pool
// (`builder-tree check`) and held by this one word as [`LANE`]'s is - never free, never handed out, outside the cap, kept by the
// sweep ([`read_all`]). [`Tree::reserved`] is either word; [`Tree::lane`] still names the lane's alone.
// GUARD_EDIT_OK: feature 461 T135 - a second reserved holder, the correctness tier's tree in the pool's registry
pub const CHECK: &str = "check";

// THE COORDINATOR'S RESERVED HOLDER (feature 463 T002, plan D3): the coordinator's tree, written once by step 8 as
// `/diagram/.worktrees/coordinator`, is held by this one word as [`LANE`]'s and [`CHECK`]'s are - never free, never handed out,
// outside the cap, kept by the sweep ([`read_all`]). Its entry is the layout's switch: `crate::layout` reads the new shape exactly
// where the registry holds one, and until then answers today's clone.
// GUARD_EDIT_OK: feature 463 T002 - a third reserved holder, the coordinator's tree in the pool's registry
pub const COORDINATOR: &str = "coordinator";

// THE TOOLS' ROLES (476 T92): the trees the layout makes for a tool, by their directory's name - the coordinator's, the lane's
// (`land`), the correctness tier's, the map reviews' (`review`), the page sessions' (`pages`) and the tooling landings'
// (`tooling`) - never a builder's, whoever the registry says holds one. WHY: 463 step 7's move named every tree it made FREE in
// the registry (`layout/trees.rs`'s `name_free`, 2026-12-02T16:35:39Z) and the cutover reserved only three, so `review` and
// `pages` stood as free builders' trees: `make builder-trees` counted 8 of 5, the pool-idle Stop offered `review` as free, and
// at 2026-12-06T18:59:58Z `make builder-brief` handed `review` to 476 T65.
// GUARD_EDIT_OK: feature 476 T92 - fixing the registry's reading of the tools' role trees as free builders' trees
pub const ROLES: [&str; 6] = [COORDINATOR, "land", CHECK, "review", "pages", "tooling"];

// THE PAGES TREES (501 T97; the GM 2026-12-22: "Why would we not have research sessions just use, like, their own, uh, work tree"): a
// research queue's own tree, taken at its start and given back at its end - `pages`, then `pages2`, `pages3`, as many as the knob
// `research-trees` says. NOT THE LIGHT TREES, weighed first: a light tree is held by a task and handed in by it, and a queue has
// neither; its guard refuses the tool builds a queue's checks make; and a queue there takes a documents builder's place.
// GUARD_EDIT_OK: feature 501 T97 - a new operation, the research queues' trees told by name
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

// THE LIGHT TREES (497 T07; the GM 2026-12-19: "builders set aside that do not have ... Rust build caches, because they do not and in
// fact cannot compile anything"): a second set of builders' trees beside the Rust ones, named `light<N>`, counted on their own
// ([`lights`]) and never against the Rust count, with no build cache. A light tree is a builder's - [`read`] holds it, so a hold is
// found by its task as any is - and what COUNTS Rust builders leaves it out by [`Tree::light`]. Told by its directory's name, as
// [`Tree::role`] is: the registry's entry has no field for it.
// GUARD_EDIT_OK: feature 497 T07 - a new operation, the light builders' trees in the pool's registry
pub const LIGHT_NAME: &str = "light";
// The light builders at once unless `L7R_BUILDERS_LIGHT` says otherwise: the 2 the set begins with, a GUESS (the GM asked for "more
// than one", no "extra six"). It was 0 until a light tree could not build (497 T09: the guard, the tools' wrappers, `l7r-gate
// rust`'s steps and the hand-in's check). At 0 no task is light, and every handout, count and line is as before the set.
// PROCESS: GUESS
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

// The light builders at once: `L7R_BUILDERS_LIGHT`, else [`LIGHT`]. No recorded or stepped count lowers it: a light builder compiles
// nothing, which is what the sampler steps the Rust count for.
#[must_use]
pub fn lights() -> usize {
    crate::env::count(&crate::env::var("L7R_BUILDERS_LIGHT"), None, LIGHT)
}

// THE HAND-IN'S BASE, the knob `HAND_IN_BASE` (feature 461 plan D3, "The base by phase"; T22): where `make builder-done` applies a
// builder's work, and so where work lands. `origin` - `origin/main` after a fetch, phase 2, THE DEFAULT since T22 - or `clone`, the
// clone's HEAD, phase 1's - or, since 461 T130 (plan D17), `staged`: `staging`'s tip, the three branches, readable here and
// refused where it is used until T131 to T142 build it. Its WORDS are read HERE ONLY ([`hand_in_base`]) and its VALUE from the
// clone's switch record only (`l7r_lane::tiers::hand_in_base`, plan D19: the knob `hand-in-base`), so the
// hand-in (`land/hand_in.rs`), its runner start (the binary's `land_or_hand_in`), the handout's D13 refusal and what counts as
// carried (`builder_tree.rs`, `builder_done.rs`), the lane's wake (T56) and the Stop rule (`lane_wake`, T64) never disagree:
// before T22 the land crate's unset was `clone` and the binary's was "not origin", one flip away from a hand-in on
// `origin/main` that started no runner (T12, "For T22"); until T130 each process read its own environment, where this name was
// the variable - now refused where a command is given it (`l7r_lane::tiers::env_refusal`). In the gate and the guard alike: the
// guard reaches no gate crate.
pub const HAND_IN_BASE: &str = "HAND_IN_BASE";

// Where a hand-in applies the work (the knob `hand-in-base`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Base {
    // `clone`: the clone's HEAD (phase 1: the coordinator carries and lands in its clone).
    Clone,
    // `origin`, or unset: `origin/main` after a fetch (phase 2: the lane lands).
    Origin,
    // `staged`: `staging`'s tip (461 plan D17; the hand-in onto it is built by T133).
    Staged,
}

// The hand-in base's value read: unset or empty is `origin` (461 T22); any word but the three is refused, naming them.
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

    // It is the correctness tier's tree: held by [`CHECK`] alone (461 T135).
    #[must_use]
    pub fn check(&self) -> bool {
        self.tasks.len() == 1 && self.tasks[0] == CHECK
    }

    // It is the coordinator's tree: held by [`COORDINATOR`] alone (463 T002).
    #[must_use]
    pub fn coordinator(&self) -> bool {
        self.tasks.len() == 1 && self.tasks[0] == COORDINATOR
    }

    // It is a tool's tree, no builder's: the lane's, the correctness tier's or the coordinator's ([`LANE`], [`CHECK`],
    // [`COORDINATOR`]), or one named for a tools' role ([`Tree::role`], 476 T92) whoever holds it.
    #[must_use]
    pub fn reserved(&self) -> bool {
        self.lane() || self.check() || self.coordinator() || self.role()
    }

    // It is a light builder's tree, `light<N>` ([`LIGHT_NAME`], 497 T07): no build cache, outside the Rust builders' count.
    #[must_use]
    pub fn light(&self) -> bool {
        is_light(&self.tree)
    }

    // Its directory is named for one of [`ROLES`], or a further pages tree ([`pages_role`]) - `<role>` under `.worktrees/`, `<clone>-<role>` beside an old clone - so it is
    // a tool's tree, never handed out, counted or offered as a builder's whatever the registry says of it (476 T92).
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

// The builders' trees of the clone whose git common directory is `common`, the reserved trees left out ([`LANE`], [`CHECK`]); empty
// where none was ever made or the file cannot be read.
#[must_use]
pub fn read(common: &Path) -> Vec<Tree> {
    let mut trees = read_all(common);
    trees.retain(|t| !t.reserved());
    trees
}

// The builder's tree that holds `feature`'s `task` (494 T63): `feature` its number or its directory's name, each held task read by its
// own feature ([`crate::names::own`]: a repair spanning features holds `489:T78`). None where no builder's tree holds it.
// GUARD_EDIT_OK: 494 T63 - a new operation: the tree whose plan section and rounds a plan review's trigger is judged on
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

// The registry whole, the lane's tree in its place: what its writer reads before it writes, and the sweep's kept trees.
#[must_use]
pub fn read_all(common: &Path) -> Vec<Tree> {
    let text = std::fs::read_to_string(common.join(FILE)).unwrap_or_default();
    let value: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    let text_of = |v: &Value| v.as_str().unwrap_or_default().to_owned();
    value["trees"]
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

// WHERE A HELD TREE STARTED (feature 461 T134, plan D18): the registry's entry for a held tree records its `start` - `develop` or
// `origin`, the clone's `start-base` at the handout - and its base's sha, so a hand-in follows the tree's start whatever the
// knob says later. Kept on the entry beside [`Tree`]'s fields rather than in it (the easier route: [`Tree`] is built by name at
// some forty sites across the crates); [`write`] keeps them while the entry's hold is the same, and drops them at its release.
// GUARD_EDIT_OK: feature 461 T134 - a new operation, the registry's record of a held tree's start and base
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Started {
    pub start: String,
    pub base: String,
}

// The ref a tree's own base is kept at until its release (plan D18): `refs/l7r/base/<feature>-<tasks>`, the tasks joined by `-`,
// another feature's under its own as the task branch names it ([`crate::names::branch_of`]). WHY (490 T69): `490-T65-489:T80`
// is no name git takes, so a repair spanning features had no base ref, though its handout said one was kept.
#[must_use]
pub fn base_ref(feature: &str, tasks: &[String]) -> String {
    let tasks: Vec<&str> = tasks.iter().map(String::as_str).collect();
    let branch = crate::names::branch_of(feature, &tasks);
    let name = branch.trim_start_matches("task/").replace('+', "-");
    format!("refs/l7r/base/{name}")
}

// The registry's entries as written.
fn entries(common: &Path) -> Vec<Value> {
    let text = std::fs::read_to_string(common.join(FILE)).unwrap_or_default();
    let value: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    value["trees"].as_array().cloned().unwrap_or_default()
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

// THE CRATES A HELD TREE'S BRIEF NAMED (470 T35, the tier review's f137 on 470 T27): `make builder-brief CRATE=` kept on the
// tree's entry as `crates`, beside [`Started`] and for its reason, so the overlap rule (`builder_queue::policy::held`) reads a held
// tree whose task lines name no path by them; none where the brief named none or no entry is the tree's.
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

// Every builder's pool tree of every clone under the clones directory (`<clones>/*/.git/builder-pool.json`), the lanes' left out
// ([`read`]): what the brief and workflow guards count.
#[must_use]
pub fn pools(clones: &Path) -> Vec<Tree> {
    across(clones, read)
}

// Every tree every clone's registry names, the lanes' in their places ([`read_all`]): what the removal guard protects (461 T45 - a
// hand removal of `<clone>-land` or its warm cache passed while it read [`pools`]).
// GUARD_EDIT_OK: feature 461 T45 - the removal guard reads the registry whole, so the lane's tree and cache are kept
// PROCESS: BUILDER_TREES_FROM_POOL.removed_by_pool
#[must_use]
pub fn pools_all(clones: &Path) -> Vec<Tree> {
    across(clones, read_all)
}

// `reader` over each git common directory once (feature 463 T004, FR-008): the main checkout's (`clones`' parent - the new
// layout's one registry, `/diagram/.git`; today the mirror's, which holds none), then each tree's under `clones` in name order,
// each resolved by [`layout::common_dir`](crate::layout::common_dir) - a worktree's `.git` is a file naming its clone's, which
// `d.join(".git")` read as an empty pool. A directory with no `.git` of its own is skipped, never resolved upward.
// GUARD_EDIT_OK: feature 463 T004 - the pools' walk resolves each tree's common directory by the layout resolver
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

    // 497 T07: a light tree is told by its name alone, held or free, and is a builder's tree, no tool's.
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
        assert_eq!(lights(), LIGHT);
    }

    // Asserts BUILDER_TREES_FROM_POOL.removed_by_pool.
    #[test]
    fn the_registry_round_trips_and_the_checkout_s_pool_is_found() {
        // the checkout holds the common directory, its trees under `.worktrees/`
        let dir = crate::tempdir::TempDir::new("builder-pool");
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
        // the correctness tier's tree (461 T135): reserved as the lane's is, out of the builders' reading, kept by the whole one
        let check = Tree {
            tasks: vec![CHECK.to_owned()],
            ..lane.clone()
        };
        write(&common, &[check.clone(), held.clone()]).unwrap();
        assert_eq!(read(&common), vec![held.clone()]);
        assert_eq!(read_all(&common), vec![check.clone(), held.clone()]);
        assert!(check.check() && check.reserved() && !check.lane() && lane.reserved());
        assert!(!held.reserved() && !free.reserved() && check.holder() == "check");
        // the coordinator's tree (463 T002): reserved as the lane's is, out of the builders' reading, kept by the whole one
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
        // 490 T69: another feature's task under its own feature, a name git takes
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
        let dir = crate::tempdir::TempDir::new("builder-pool-start");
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
        // 461 T134: a held tree's start, kept while the hold is the same, dropped once it is another's or free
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
        // 470 T35: the brief's crates, kept as the start is, a free tree refused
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

    // 501 T97: a research queue's tree is told by its name, the first with no number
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

    // GUARD_EDIT_OK: feature 476 T92 - the inserted test moved above the doc comment it had taken
    #[test]
    fn a_tree_named_for_a_tools_role_is_no_builder_s_free_or_held() {
        // 476 T92: 463 step 7 named `review` and `pages` free in the registry, and the handout and the pool-idle Stop read them as
        // builders' trees
        let dir = crate::tempdir::TempDir::new("builder-pool-role");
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

    // GUARD_EDIT_OK: feature 463 T004 - the pools' walk resolves each tree's common directory by the layout resolver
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
        let dir = crate::tempdir::TempDir::new("builder-pool-layouts");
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

    // 494 T63: the builder's tree that holds a task, by its feature's number or directory name; never a tool's tree or a free one.
    // GUARD_EDIT_OK: 494 T63 - the test of the new lookup
    #[test]
    fn a_held_task_names_its_builder_s_tree() {
        let dir = crate::tempdir::TempDir::new("builder-pool-holding");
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

    // GUARD_EDIT_OK: feature 461 T22 - a new operation, the one reading of HAND_IN_BASE, which the gate and the guard share
    #[test]
    fn the_hand_in_s_base_is_origin_unless_the_knob_says_clone() {
        // 461 T22: phase 2's base is the default, so a hand-in with the knob unset lands on origin/main and starts the runner
        for unset in [None, Some(""), Some("origin")] {
            assert_eq!(hand_in_base(unset), Ok(Base::Origin));
        }
        assert_eq!(hand_in_base(Some("clone")), Ok(Base::Clone));
        // 461 T130: the third value, and a refusal that names all three
        assert_eq!(hand_in_base(Some("staged")), Ok(Base::Staged));
        let err = hand_in_base(Some("elsewhere")).unwrap_err();
        assert!(
            err.contains("origin (origin/main")
                && err.contains("clone (the clone's HEAD")
                && err.contains("or staged (staging's tip")
                && err.contains("\"elsewhere\"")
        );
    }

    // 499 T89: past the variable, the cap is the builder count plus the spare trees, each the recorded one else its default.
    #[test]
    fn the_cap_is_the_variable_s_else_the_recorded_count_else_the_default() {
        assert_eq!(cap("6", Some(2), Some(5)), 6);
        assert_eq!(cap("x", Some(2), None), 2 + SPARE);
        assert_eq!(cap("", Some(6), Some(0)), 6);
        assert_eq!(cap("", None, None), CAP + SPARE);
        assert_eq!(CAP + SPARE, 7);
    }
}
