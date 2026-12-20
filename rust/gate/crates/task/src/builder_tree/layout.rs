// `l7r-gate builder-tree layout check [<step>]` (`make layout-check [STEP=]`; feature 463 T115, step 6's unit M1a, plan D6): THE
// MIGRATION'S CHECK, which WRITES NOTHING. For the next step it prints every precondition with its state and, where it does not
// stand, its fix; every action `make layout-move STEP=<step>` would take; and FR-007's four places as they stand (the lane's log,
// the pool's trees, the build caches keyed by a tree's name, the hand-ins in flight - migration.md's "The inventory"). Exit 0
// where every precondition stands ("clean", step 7's precondition reads it so), 1 where one does not, 2 for a word it does not
// take.
//
// Built here for `trees` (step 7, unit V1): the trees `.worktrees/{coordinator,b1..b6,check,land,review,pages}` off the main
// checkout the resolver names (`l7r_base::layout`, `/diagram` from the clone), detached at the checkout's `origin/main`. Its
// preconditions, step 7's in the task line: S1's `.gitignore` line on `main`; H3's sweep rule on `main` (463 T013 ticked there -
// the drafter's evidence, the box the process ticks at a landing, not a reading of the sweep's code); the record's line for each
// tree's expected cold builds and disk (D4) on `main`'s `migration.md` - read as a line naming `.worktrees/<role>` with the word
// `cold`, a figure in minutes and a figure of disk (a number with a size unit), a form this check fixes and its fix states; and nothing but the layout's own trees standing at those paths, so the move
// makes each at a free path or leaves one it made before. Everything is read from `origin/main` of the main checkout, where step
// 7's trees start. The cutover's list is `cutover.rs`'s (T118, step 8); the park's is `park.rs`'s (T120, step 12).
//
// [`grounds`] and [`actions`] are the move's own reading (T116): its refusal is the grounds that do not stand, in this form.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_base::builder_pool;
use l7r_base::layout::WORKTREES;
use l7r_gate_core::Reply;
use l7r_records::features::lookup;

use super::{refused, Env, Pool};
use crate::{git_out, reply};

// The feature whose migration this is: its record and its task boxes, read on `origin/main` wherever it stands there (498 T04).
const FEATURE: &str = "463-develop-branch-layout";
// The trees step 7 makes, by role (the task line of 463 T116, step 7's unit V1 job (1)).
pub(crate) const ROLES: &[&str] = &[
    "coordinator",
    "b1",
    "b2",
    "b3",
    "b4",
    "b5",
    "b6",
    "check",
    "land",
    "review",
    "pages",
];
// Where the trees start and the preconditions are read: the main checkout's remote-tracking `main`.
const MAIN: &str = "origin/main";
// Unit H3's task, the sweep keeping the trees the checkout's registry names.
const H3: &str = "T013";
const USAGE: &str = "builder-tree: usage: l7r-gate builder-tree layout check|move|restore [trees|cutover|park] (make layout-check, layout-move, layout-restore [STEP=<step>]) - STEP is trees, cutover or park (463 D6)\n";

// The migration's steps this command knows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Step {
    // Step 7: the new trees made, additive.
    Trees,
    // Step 8: the cutover (463 T118, `cutover.rs`).
    Cutover,
    // Step 12: the clone and its old trees parked (463 T120, `park.rs`).
    Park,
}

impl Step {
    // The step a word names; the refusal's text where it names none built, or none at all. No word is `trees`, the first step.
    pub(crate) fn of(word: &str) -> Result<Self, String> {
        match word {
            "" | "trees" => Ok(Step::Trees),
            "cutover" => Ok(Step::Cutover),
            "park" => Ok(Step::Park),
            _ => Err(USAGE.to_owned()),
        }
    }

    // The step's word, as `STEP=` takes it.
    pub(crate) fn word(self) -> &'static str {
        match self {
            Step::Trees => "trees",
            Step::Cutover => "cutover",
            Step::Park => "park",
        }
    }

    // The migration's step it is (plan.md, "The steps").
    pub(crate) fn label(self) -> &'static str {
        match self {
            Step::Trees => "463 step 7",
            Step::Cutover => "463 step 8",
            Step::Park => "463 step 12",
        }
    }
}

// A precondition: what it is (or, standing, what was found) and, where it does not stand, its fix.
pub(crate) struct Ground {
    pub(crate) said: String,
    pub(crate) fix: Option<String>,
}

impl Ground {
    fn ok(said: String) -> Self {
        Self { said, fix: None }
    }
    fn not(said: String, fix: String) -> Self {
        Self {
            said,
            fix: Some(fix),
        }
    }
}

// What a step reads: the main checkout the trees are made off, the clone's common directory, the build caches' root.
pub(crate) struct World {
    pub(crate) checkout: PathBuf,
    pub(crate) common: PathBuf,
    pub(crate) cache: PathBuf,
}

impl World {
    pub(crate) fn of(p: &Pool, env: &Env) -> Self {
        Self {
            checkout: p.layout.main_checkout(),
            common: p.common.clone(),
            cache: env.cache.clone(),
        }
    }

    // Where the tree of `role` is made in the new layout: `<checkout>/.worktrees/<role>`.
    pub(crate) fn tree(&self, role: &str) -> PathBuf {
        self.checkout.join(WORKTREES).join(role)
    }

    // `git -C <checkout> <args>`'s stdout where it exited 0.
    fn git(&self, args: &[&str]) -> Option<String> {
        git_in(&self.checkout, args)
    }

    // The feature's directory at `origin/main`, from the root; today's path where the lookup finds it nowhere there.
    fn feature_dir(&self) -> String {
        let at = lookup::At::Rev(&self.checkout, MAIN);
        lookup::feature(at, FEATURE).map_or_else(
            |_| {
                lookup::old_path(FEATURE, "")
                    .trim_end_matches('/')
                    .to_owned()
            },
            |f| f.path,
        )
    }

    // A file's text at `origin/main` of the checkout; None where it is not there.
    fn on_main(&self, path: &str) -> Option<String> {
        self.git(&["show", &format!("{MAIN}:{path}")])
    }

    // The checkout's worktrees, each path canonical.
    fn worktrees(&self) -> Vec<PathBuf> {
        self.git(&["worktree", "list", "--porcelain"])
            .unwrap_or_default()
            .lines()
            .filter_map(|l| l.strip_prefix("worktree "))
            .map(|p| canonical(Path::new(p)))
            .collect()
    }

    // The tree of `role` stands as a worktree of the checkout.
    fn made(&self, role: &str, trees: &[PathBuf]) -> bool {
        let at = self.tree(role);
        at.exists() && trees.contains(&canonical(&at))
    }
}

fn git_in(dir: &Path, args: &[&str]) -> Option<String> {
    let out = git_out(dir, args).ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

fn canonical(p: &Path) -> PathBuf {
    p.canonicalize().unwrap_or_else(|_| p.to_path_buf())
}

// `sha`'s first ten characters.
fn short(sha: &str) -> &str {
    sha.get(..10).unwrap_or(sha)
}

// EVERY PRECONDITION of `step` with its state, in order.
pub(crate) fn grounds(step: Step, w: &World) -> Vec<Ground> {
    match step {
        Step::Trees => trees_grounds(w),
        Step::Cutover => cutover::grounds(w),
        Step::Park => park::grounds(w),
    }
}

fn trees_grounds(w: &World) -> Vec<Ground> {
    let mut out = Vec::new();
    let main = w.git(&["rev-parse", "--verify", "-q", &format!("{MAIN}^{{commit}}")]);
    match &main {
        Some(sha) => out.push(Ground::ok(format!(
            "{MAIN} of {} is {}",
            w.checkout.display(),
            short(sha.trim())
        ))),
        None => out.push(Ground::not(
            format!("{MAIN} names no commit in {}", w.checkout.display()),
            format!(
                "git -C {} fetch origin (scripts/sync-with-main.sh sync-in mirrors it)",
                w.checkout.display()
            ),
        )),
    }
    let ignored = w.on_main(".gitignore").is_some_and(|t| {
        t.lines().any(|l| {
            matches!(
                l.trim(),
                ".worktrees/" | "/.worktrees/" | ".worktrees" | "/.worktrees"
            )
        })
    });
    out.push(if ignored {
        Ground::ok(format!(
            "{MAIN}'s .gitignore ignores `.worktrees/` (463 T069, unit S1)"
        ))
    } else {
        Ground::not(
            format!("{MAIN}'s .gitignore has no `.worktrees/` line"),
            "463 T069 (unit S1) adds it beside the `.clones/` line - land it on main, then fetch"
                .to_owned(),
        )
    });
    let tick = format!("- [x] {H3} ");
    let home = w.feature_dir();
    let ticked = ["tasks-done.md", "tasks.md"].iter().any(|f| {
        w.on_main(&format!("{home}/{f}"))
            .is_some_and(|t| t.lines().any(|l| l.starts_with(&tick)))
    });
    out.push(if ticked {
        Ground::ok(format!("463 {H3} (unit H3, the sweep's rule) is ticked on {MAIN}"))
    } else {
        Ground::not(
            format!("463 {H3} (unit H3, the sweep keeping the trees the checkout's registry names) is not ticked on {MAIN}"),
            "it lands on main first, so the sweep takes no warm cache of step 7's trees before step 8".to_owned(),
        )
    });
    let record = w
        .on_main(&format!("{home}/migration.md"))
        .unwrap_or_default();
    let missing: Vec<&str> = ROLES
        .iter()
        .copied()
        .filter(|r| !record.lines().any(|l| names(l, r) && stated(l)))
        .collect();
    out.push(if missing.is_empty() {
        Ground::ok(format!("the migration record on {MAIN} states every tree's expected cold builds and disk (D4)"))
    } else {
        Ground::not(
            format!("the migration record on {MAIN} states no expected cold builds and disk (D4) for {} of the {} trees", missing.len(), ROLES.len()),
            format!("add to {home}/migration.md, on main, a line a tree naming `.worktrees/<role>` with the word `cold`, its expected cold builds' minutes (`<n> min`) and its cache's disk (`<n> GB`, or another size unit) - missing: {}", missing.join(", ")),
        )
    });
    let trees = w.worktrees();
    let strangers: Vec<PathBuf> = ROLES
        .iter()
        .map(|r| w.tree(r))
        .filter(|t| t.exists() && !trees.contains(&canonical(t)))
        .collect();
    if strangers.is_empty() {
        out.push(Ground::ok(format!(
            "nothing but the layout's own trees stands under {}",
            w.checkout.join(WORKTREES).display()
        )));
    }
    for t in strangers {
        out.push(Ground::not(
            format!(
                "{} stands and is no worktree of {}",
                t.display(),
                w.checkout.display()
            ),
            "move it aside - the step makes its trees only at free paths".to_owned(),
        ));
    }
    out
}

// `line` names `.worktrees/<role>`, the role's name ending there.
fn names(line: &str, role: &str) -> bool {
    let key = format!("{WORKTREES}/{role}");
    line.match_indices(&key).any(|(i, _)| {
        !line[i + key.len()..]
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    })
}

// `line` states D4's figures: the word `cold`, a number in minutes (`1.1 min`) and a number with a size unit (`16 GB`).
fn stated(line: &str) -> bool {
    let (mut minutes, mut disk) = (false, false);
    let mut rest = line;
    while let Some(i) = rest.find(|c: char| c.is_ascii_digit()) {
        let after = rest[i..].trim_start_matches(|c: char| c.is_ascii_digit() || c == '.');
        let unit: String = after
            .trim_start()
            .chars()
            .take_while(char::is_ascii_alphabetic)
            .collect();
        minutes |= unit.starts_with("min");
        disk |= SIZE_UNITS.iter().any(|u| unit.eq_ignore_ascii_case(u));
        rest = after;
    }
    line.contains("cold") && minutes && disk
}

// The size units a disk figure takes.
const SIZE_UNITS: &[&str] = &["KB", "MB", "GB", "TB", "KiB", "MiB", "GiB", "TiB"];

// EVERY ACTION `make layout-move STEP=<step>` would take, in order.
pub(crate) fn actions(step: Step, w: &World) -> Vec<String> {
    match step {
        Step::Trees => trees_actions(w),
        Step::Cutover => cutover::actions(w),
        Step::Park => park::actions(w),
    }
}

fn trees_actions(w: &World) -> Vec<String> {
    let main = w
        .git(&["rev-parse", "--short=10", MAIN])
        .map_or_else(|| "no commit".to_owned(), |s| s.trim().to_owned());
    let trees = w.worktrees();
    let mut out: Vec<String> = ROLES
        .iter()
        .map(|r| {
            let at = w.tree(r);
            if w.made(r, &trees) {
                format!("{} stands already - left as it is", at.display())
            } else {
                format!(
                    "make {}: git -C {} worktree add --detach {} {MAIN} ({main}); its build cache {} cold until step 7 warms it",
                    at.display(),
                    w.checkout.display(),
                    at.display(),
                    w.cache.join(r).display()
                )
            }
        })
        .collect();
    out.push(format!(
        "name the trees in {}, the checkout's registry",
        w.checkout.join(".git").join("builder-pool.json").display()
    ));
    out.push(format!(
        "write a `layout` line on the lane's log, {}",
        lane_dir(w).join("lane.jsonl").display()
    ));
    out
}

fn lane_dir(w: &World) -> PathBuf {
    w.common.join(l7r_base::names::LANE_DIR)
}

// FR-007'S FOUR PLACES as they stand, a line each (migration.md, "The inventory").
pub(crate) fn places(w: &World) -> Vec<String> {
    vec![lane_log(w), pool(w), caches(w), hand_ins(w)]
}

// The lane's log as plan.md's table "FR-007's four places" names it, in its order; `attempts/` is walked file by file.
const LANE_FILES: &[&str] = &[
    "lane.jsonl",
    "repairs.jsonl",
    "findings.jsonl",
    "attempts/",
    "read-mark",
    "backup-push.json",
];

// Place 1: each file of the lane's log the table names, a line each, its rows and its SHA-256's first 16 characters - what the
// cutover's copy is checked by; a file not there is `absent`.
fn lane_log(w: &World) -> String {
    let dir = lane_dir(w);
    let mut out = format!("1 the lane's log, {}:", dir.display());
    for name in LANE_FILES {
        let path = dir.join(name);
        if let Some(sub) = name.strip_suffix('/') {
            let Ok(entries) = std::fs::read_dir(&path) else {
                let _ = write!(out, "\n    {name} absent");
                continue;
            };
            let mut files: Vec<PathBuf> = entries
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.is_file())
                .collect();
            files.sort();
            let _ = write!(out, "\n    {name} {} files", files.len());
            for f in files {
                let each = f.file_name().unwrap_or_default().to_string_lossy();
                let _ = write!(out, "\n    {}", summed(&format!("{sub}/{each}"), &f));
            }
        } else if path.is_file() {
            let _ = write!(out, "\n    {}", summed(name, &path));
        } else {
            let _ = write!(out, "\n    {name} absent");
        }
    }
    out
}

// `<name> <n> rows sha256 <first 16>` of the file at `path`; an empty file `<name> 0 rows`.
fn summed(name: &str, path: &Path) -> String {
    let body = std::fs::read(path).unwrap_or_default();
    if body.is_empty() {
        return format!("{name} 0 rows");
    }
    let rows = body.split(|b| *b == b'\n').count() - 1;
    let sum = l7r_base::sha256::hex(&body);
    format!("{name} {rows} rows sha256 {}", &sum[..16])
}

// The registries places 2 and 3 read, each with its owner's name: the clone's (its common directory) and, where it is another
// file, the main checkout's (`<checkout>/.git`), which names step 7's trees (463 T138: the check listed the clone's alone).
fn registries(w: &World) -> Vec<(&'static str, PathBuf)> {
    let checkout = w.checkout.join(".git");
    let mut out = vec![("clone", w.common.clone())];
    if canonical(&checkout) != canonical(&w.common) {
        out.push(("checkout", checkout));
    }
    out
}

// A place's text: one registry's `<head> (<n> in the registry): <each>`, as before step 7; two, a line each under the head.
fn per_registry(
    head: &str,
    w: &World,
    two_head: impl Fn(usize) -> String,
    each: impl Fn(&[builder_pool::Tree]) -> Vec<String>,
    label: impl Fn(&str, &Path, usize) -> String,
) -> String {
    let regs: Vec<(&str, PathBuf, Vec<builder_pool::Tree>)> = registries(w)
        .into_iter()
        .map(|(who, common)| {
            let trees = builder_pool::read_all(&common);
            (who, common, trees)
        })
        .collect();
    let listed = |trees: &[builder_pool::Tree]| {
        let all = each(trees);
        if all.is_empty() {
            "none".to_owned()
        } else {
            all.join("; ")
        }
    };
    if let [(_, _, trees)] = regs.as_slice() {
        return format!("{head}{}", listed(trees));
    }
    let total = regs.iter().map(|(_, _, t)| t.len()).sum();
    let mut out = two_head(total);
    for (who, common, trees) in &regs {
        let _ = write!(
            out,
            "\n    {}: {}",
            label(who, common, trees.len()),
            listed(trees)
        );
    }
    out
}

// Place 2: each tree of the clone's registry, and of the checkout's where it is another, its holder, and whether it stands.
fn pool(w: &World) -> String {
    let n = builder_pool::read_all(&w.common).len();
    per_registry(
        &format!("2 the pool's trees ({n} in the registry): "),
        w,
        |total| format!("2 the pool's trees, {total} in 2 registries:"),
        |trees| {
            trees
                .iter()
                .map(|t| {
                    let at = if t.tree.is_dir() {
                        "stands"
                    } else {
                        "GONE from disk"
                    };
                    format!("{}: {}, {at}", t.tree.display(), t.holder())
                })
                .collect()
        },
        |who, common, n| {
            format!(
                "the {who}'s, {} ({n})",
                common.join(builder_pool::FILE).display()
            )
        },
    )
}

// Place 3: each registry tree's build cache (the clone's and the checkout's, as place 2), keyed by the tree's directory name -
// present or none (its size is `make builder-trees`').
fn caches(w: &World) -> String {
    per_registry(
        "3 the build caches: ",
        w,
        |_| "3 the build caches:".to_owned(),
        |trees| {
            trees
                .iter()
                .map(|t| {
                    let cache = w.cache.join(t.tree.file_name().unwrap_or_default());
                    let state = if cache.is_dir() { "present" } else { "none" };
                    format!("{}: {state}", cache.display())
                })
                .collect()
        },
        |who, _, _| format!("the {who}'s trees'"),
    )
}

// Place 4: the refs under `refs/l7r` counted by kind, and the three branches' tips.
fn hand_ins(w: &World) -> String {
    let refs = git_in(
        &w.common,
        &["for-each-ref", "--format=%(refname)", "refs/l7r"],
    )
    .unwrap_or_default();
    let mut kinds: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for r in refs.lines() {
        let kind = r
            .trim_start_matches("refs/l7r/")
            .split('/')
            .next()
            .unwrap_or_default();
        *kinds.entry(kind.to_owned()).or_default() += 1;
    }
    let counted: Vec<String> = kinds.iter().map(|(k, n)| format!("{k} {n}")).collect();
    let branches: Vec<String> = ["staging", "develop", "main"]
        .iter()
        .map(|b| {
            let tip = git_in(
                &w.common,
                &["rev-parse", "--verify", "-q", &format!("refs/heads/{b}")],
            )
            .map_or_else(|| "none".to_owned(), |s| short(s.trim()).to_owned());
            format!("{b} {tip}")
        })
        .collect();
    format!(
        "4 the hand-ins in flight: refs/l7r {}; {}",
        if counted.is_empty() {
            "none".to_owned()
        } else {
            counted.join(", ")
        },
        branches.join(", ")
    )
}

// `layout check [<step>]` for the pool `p` (the module's doc).
pub(crate) fn check(p: &Pool, word: &str, env: &Env) -> Reply {
    let step = match Step::of(word) {
        Ok(s) => s,
        Err(why) => return refused(why),
    };
    let w = World::of(p, env);
    let gs = grounds(step, &w);
    let not = gs.iter().filter(|g| g.fix.is_some()).count();
    let mut out = format!(
        "layout-check: step {} ({}) - {} of {} preconditions stand; nothing written (D6)\npreconditions:\n",
        step.word(),
        step.label(),
        gs.len() - not,
        gs.len()
    );
    for g in &gs {
        match &g.fix {
            None => {
                let _ = writeln!(out, "  ok   {}", g.said);
            }
            Some(fix) => {
                let _ = writeln!(out, "  NOT  {} - {fix}", g.said);
            }
        }
    }
    let _ = writeln!(
        out,
        "actions make layout-move STEP={} would take:",
        step.word()
    );
    for a in actions(step, &w) {
        let _ = writeln!(out, "  - {a}");
    }
    out.push_str("FR-007's four places as they stand:\n");
    for pl in places(&w) {
        let _ = writeln!(out, "  {pl}");
    }
    let err = if not == 0 {
        String::new()
    } else {
        format!(
            "layout-check: {not} precondition{} of step {} do{} not stand - each line marked NOT names its fix\n",
            if not == 1 { "" } else { "s" },
            step.word(),
            if not == 1 { "es" } else { "" }
        )
    };
    reply(out, err, i32::from(not != 0))
}

// `layout <verb> ...` (the module's doc): `check`; the move and its restore for `trees` (463 T116, `trees.rs`); the move for
// `cutover` (463 T118, `cutover.rs`) and its restore (463 T119, `cutover/restore.rs`); the move and its restore for `park` (463
// T120, `park.rs`).
pub(crate) fn run(p: &Pool, args: &[String], env: &Env) -> Reply {
    let arg = |i: usize| args.get(i).map_or("", String::as_str);
    match arg(0) {
        "check" => check(p, arg(1), env),
        "move" if Step::of(arg(1)) == Ok(Step::Cutover) => cutover::r#move(p, env),
        "move" if Step::of(arg(1)) == Ok(Step::Park) => park::r#move(p, env),
        "move" => trees::r#move(p, arg(1), env),
        "restore" if Step::of(arg(1)) == Ok(Step::Cutover) => cutover::restore::restore(p, env),
        "restore" if Step::of(arg(1)) == Ok(Step::Park) => park::restore(p, env),
        "restore" => trees::restore(p, arg(1), env),
        _ => refused(USAGE.to_owned()),
    }
}

mod cutover;
mod park;
mod trees;

#[cfg(test)]
mod tests;
