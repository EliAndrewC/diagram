//! The cargo target cache's share of the sweep (feature 449 T102, FR-013; the GM 2026-11-11: "Fix those leaks as well"). Every tree
//! that builds gets its own `~/.cache/l7r-cargo-target/<tree name>/` (`scripts/gates/l7r-gate.sh`), and nothing removed one: a scratch
//! clone's or a worktree's outlived it, and inside a live clone's, cargo keeps one variant of a crate per path and flag set it was ever
//! built with (`deps/`, `incremental/`, `.fingerprint/`, `build/`), a source edit making none but a moved path or a changed flag making a
//! new one each time - 3,407 `l7r_fixture` variants, ~5.6 GB, in one clone's `debug/` (observed 2026-11-11, method: `ls | grep -c` and
//! `du -ch` on that target). 54 GB in 56 directories in all.
//!
//! Two rules: (a) a build directory named for no live tree - neither the mirror nor any clone under the clones directory - goes once
//! proven dead (below), with no idle wait since 451 T245 (a removed worktree's build directory goes with it); the mirror's and every
//! clone's are never removed whole (past the budget, a live tree's idle profiles go instead: `evict.rs`) (the guard hook runs the mirror's
//! kept binary); (b) inside every directory kept, each crate's variants of one KIND in a store beyond its newest sixteen (`KEPT`), or
//! four in a coverage directory (`KEPT_COVER`), go once each is idle past the threshold. Sixteen (451 T158; four before it): a crate's
//! live variants are not three - one landing's gate (12:10-12:16, 2026-11-22) touched 13 `l7r_mode_a` variants in the landing target's
//! `debug/incremental` (its lib, its binary, its test builds, each built and linted; method: the store's entries with an mtime in the
//! window, counted by name less hash), so four took live ones from a crate idle past the threshold; one wrongly taken costs only its
//! rebuild. Where the clones directory cannot be read, no build directory is removed whole.
//!
//! FOUR IN A COVERAGE DIRECTORY, BY KIND (473 T04, 462 T556): a `cover-<family>` directory builds one feature set a family (462
//! T325), so keep 4 freed 11.5 GB of the 27 `cover-*` directories (5.7 GB net of `prune.rs`) and lost no time - the same 27 units
//! compiled after a one-line edit as at 16 (`docs/records/measurements/2026-11-27/t278-variants/results.md`) - but only with a crate's units
//! grouped by their kind: grouped by name, a crate's library, build-script compile and build-script run shared a group, keep 3 took a
//! live `serde_json` run fingerprint and keep 2 cost 297.9 s and 62 units. A unit's kind is its fingerprint's (`prune::kind_of`,
//! T515's newest-of-kind), a `deps/` file's and a `build/` directory's read from the `.fingerprint/` entry of the same unit; an
//! `incremental/` directory names no unit, so a crate's are one group. Coverage directories now use at most 2 entries of a group in
//! a day (observed 2026-12-01, method: each group's entries used within 24 h of the profile's last use, by mtime and atime, in the
//! landing tree's `cover-gate`, `cover-mode_a`, `cover-guard` and `cover-embed`). A `debug/` profile keeps sixteen: the landing
//! tree's used 6 `lib-l7r_shared` units and 6 `l7r_shared` incremental directories within half an hour (observed 2026-12-01, the same
//! method), more than four.
//!
//! PROVEN DEAD (451 T158, the GM's condition, no loss of performance): a build directory goes whole only once no current code path
//! builds into its name and every tree its dep-info names is gone; one whose dep-info cannot be read is kept. "No worktree of that
//! name" was no proof: `rc` (11 GB) was a plain scratch clone's (`/tmp/t94/rc`), and `clone` is a name the hooks suites and a mirror
//! stand-in build into (`BUILT_INTO`; the model trial's `tree` and `main-tree` until 451 T523).
//!
//! NO BUILD DIRECTORY (451 T523): what at the cache's root is no build directory goes once idle past the threshold and held by none -
//! a loose file (27 `fixture-*.profraw`, `fixture-profraw-list` and `fixture.profdata`, 5.06 MB with the root's two cargo files, 2026-10-30, 444 T17's
//! Python-era coverage run, which no live code writes, and cargo's `.rustc_info.json` of a run that once built into the root itself;
//! observed 2026-11-27, method: `ls -la` and `du` of the cache root), and a shell of cargo's markers alone (`shell`) - but never the
//! root's own `CACHEDIR.TAG`, which marks the whole cache as one to backup tools. The loose files, and a stray profile at a coverage
//! directory's `target/` top, are `loose`'s since 462 T301 part 4, planned while a build runs too.
//!
//! THE LIVE TREES (451 T158): a tree's build directory is named for its basename, so a worktree made outside the clones directory
//! (`git -C <clone> worktree add /tmp/t33/wt`) builds into `wt`, shared by every tree of that name; a name any registered worktree of
//! the mirror or a clone still has is live, and so is `<clone>-land-tooling`, the tooling landing's guard build
//! (`scripts/land-tooling.sh`). A build directory a live process holds (its cwd, binary or an open file under it, cargo's build lock
//! among them) or whose run record (`rust-checks-run.json`, `l7r-gate rust`'s run lock, 451 T23) names a live member is kept whole,
//! nothing inside it removed.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::shared::layout;

use super::{children, newest, Config};

/// The newest variants of a crate's kind a store always keeps.
const KEPT: usize = 16;
/// The same in a coverage directory's store (a `cover-<family>` on its path, 473 T04).
const KEPT_COVER: usize = 4;
/// The stores where cargo keeps one entry a variant.
const STORES: [&str; 4] = ["deps", "incremental", ".fingerprint", "build"];
/// The names a current code path builds into whatever tree last used them (451 T158, by every `CARGO_TARGET_DIR` and `${TREE##*/}`
/// user, 2026-11-22): `clone`, the hooks suites' fixture clones that run the real wrapper (`clone/build.log` named
/// `/tmp/l7r-hooks-suite-pair-hooks.sh-*/clone`), a `git clone -q . $T/clone` standing in the mirror (451 T79) and a review
/// snapshot's side. `tree` and `main-tree`, the model trial's checkouts until 451 T523, are no longer: each arm's checkout has a name
/// of its own (`trials/src/measure/model_trial/case.rs`, `arm_checkout`), proven dead by its dep-info once its case is deleted.
/// `land-head` (468 T243), the lane's head start beside a review (the lane crate's `runner/run/fixup/head.rs`, `SIDE`): its worktree
/// is made anew and removed at each head start, so its tree is gone between them and the directory read dead and removed, and the
/// next head start's `make` built `l7r-gate` from nothing (the Makefile's goals line, `L7R_GATE_STALE_OK`, builds where no binary
/// is): lane-220's r264, 227 s of tool build after 178 s waiting for its wide slot, 405 of the head start's 476 s (2026-12-05
/// 23:48-23:56Z). Kept, the goals line runs the binary there is, and a build it owes starts warm.
pub(crate) const BUILT_INTO: [&str; 2] = ["clone", "land-head"];
/// A clone's landing trees beside it: `make land`'s worktree, the lane's (once the retired `scripts/land-alone.sh`'s, its target "built
/// once and kept"), the tooling landing's worktree (`scripts/land-tooling.sh`, the gate's build) and that landing's guard build.
const LANDING: [&str; 3] = ["-land", "-tooling", "-land-tooling"];
/// How deep under a build directory a store is looked for (`cover-gate/target/debug/deps` is four down).
const DEPTH: usize = 5;

/// What the cache's sweep removes, each with why.
pub(super) fn plan(
    c: &Config,
    cutoff: SystemTime,
    held: &[PathBuf],
    budget: Budget,
) -> Vec<(PathBuf, &'static str)> {
    let mut out = Vec::new();
    if !std::fs::symlink_metadata(&c.cargo).is_ok_and(|m| m.is_dir()) {
        return out;
    }
    let live = trees(c);
    let mut kept = Vec::new();
    for (target, name, meta) in children(&c.cargo) {
        if in_use(&target, held, &c.proc) {
            continue;
        }
        // WHAT AT THE ROOT IS NO BUILD DIRECTORY (451 T523), once idle: a shell of cargo's markers alone; a loose file is `loose`'s,
        // planned while a build runs too (462 T301 part 4)
        if !meta.is_dir() {
            continue;
        }
        if shell(&target, &name, live.as_deref()) {
            if super::idle(&target, cutoff) {
                out.push((target, LOOSE));
            }
            continue;
        }
        // no idle wait (451 T245: a removed worktree's build directory goes with it, at the next sweep, where the day's trials left
        // 13-14 GB each until removed by hand): proven dead, nothing builds into it again, and a build running in it is `in_use`
        if dead(&target, &name, live.as_deref()) {
            out.push((target, DEAD));
        } else {
            kept.push(target);
        }
    }
    // past the budget, an idle profile of a live tree's (451 T245, `evict.rs`), for what the dead ones leave short
    let dead: u64 = out.iter().map(|(p, _)| super::bytes(p)).sum();
    let profiles = super::evict::choose(c, budget.need.saturating_sub(dead), budget.idle, held);
    for target in kept {
        let mut stores = Vec::new();
        find_stores(&target, DEPTH, &mut stores);
        for store in stores {
            if !profiles.iter().any(|(p, _)| store.starts_with(p)) {
                let cover = store.strip_prefix(&target).is_ok_and(|rel| {
                    rel.components()
                        .any(|c| c.as_os_str().to_string_lossy().starts_with("cover-"))
                });
                let keep = if cover { KEPT_COVER } else { KEPT };
                out.extend(stale_variants(&store, cutoff, keep));
            }
        }
    }
    out.extend(profiles);
    out
}

/// Why a dead build directory goes; `take` lets it go while a build runs elsewhere, asking `still_dead` again (473 T03).
pub(super) const DEAD: &str =
    "a build directory proven dead (no code path builds into its name, every tree it was built from gone)";
/// Why a removed scratch worktree's build directory goes (451 T245), taken as a `DEAD` one is.
pub(super) const WITH_TREE: &str = "the build directory of the scratch worktree removed with it";

/// A REMOVED TREE'S CACHE, WHILE A BUILD RUNS ELSEWHERE (473 T03, 462 T301 part 2; the GM 2026-11-26: "we definitely don't want to
/// clean things up if it is going to cost us time later", restated as: evict only what no later run can reuse, a removed tree's cache
/// first). A build directory proven dead is what no later run reuses, yet it went only from the share that waits for no build to run
/// anywhere, which waited on 28 of 30 samples 2 s apart (462 T301 part 4, 2026-11-28): `wt` and `wt64`, a scratchpad worktree's tool
/// and test builds of 2026-12-01 02:56 and 06:27 local, 3.3 GB, still stood at 20:30 that day (observed 2026-12-01, method: `du` of the
/// cache and `make cache-clean DRY=1`, "a build runs"). So it is planned here too, a build elsewhere or not: one INTO it holds a path
/// under it (`in_use`, its `.cargo-lock` open), and `take` asks `still_dead` just before removal, so a tree of its name made since
/// the plan keeps it. A shell of cargo's markers stays in the build-gated plan (a build may start into one; 12 KB).
pub(super) fn gone(c: &Config, held: &[PathBuf]) -> Vec<(PathBuf, &'static str)> {
    let live = trees(c);
    children(&c.cargo)
        .into_iter()
        .filter(|(t, n, m)| m.is_dir() && !in_use(t, held, &c.proc) && dead(t, n, live.as_deref()))
        .map(|(t, _, _)| (t, DEAD))
        .collect()
}

/// At removal (473 T03): the build directory still proven dead and held by no live process; false where `/proc` could not be read.
pub(super) fn still_dead(c: &Config, target: &Path, held: Option<&[PathBuf]>) -> bool {
    let name = target.file_name().map(|n| n.to_string_lossy().into_owned());
    match (held, name) {
        (Some(held), Some(name)) => {
            !in_use(target, held, &c.proc) && dead(target, &name, trees(c).as_deref())
        }
        _ => false,
    }
}

/// Why a loose file goes (462 T301 part 4): `take` lets it go while a build runs.
pub(super) const STRAY: &str =
    "a loose file no build reads or writes (at the cache's root, or a profile at a coverage directory's target top)";

/// THE LOOSE FILES (462 T301 part 4), idle since `cutoff` (a held one is left out with every plan's, `items`), planned while a build runs as well as not - nothing builds
/// into either place, and the cache's share, which waits for no build to run, waited on 28 of 30 samples 2 s apart (measured
/// 2026-11-28 00:54Z, three builders in flight, `/proc/*/comm`), so T523's root files of 2026-10-30 stood: every file at the cache's
/// root but `CACHEDIR.TAG` (444 T17's Python-era `fixture-*.profraw`, `fixture-profraw-list`, `fixture.profdata`), and a `*.profraw`
/// at the top of a build directory's `cover-<family>/target/` (5 `rust-<pid>-<id>.profraw` of 2026-11-11, written under `cargo llvm-cov
/// show-env`'s `LLVM_PROFILE_FILE` before 449 T108 gave each crate's tests a `view/` of their own, which `run_one` removes; none since,
/// observed 2026-11-28, method: `find` over the cache for `*.profraw`).
pub(super) fn loose(c: &Config, cutoff: SystemTime) -> Vec<(PathBuf, &'static str)> {
    let mut found: Vec<PathBuf> = Vec::new();
    for (entry, name, meta) in children(&c.cargo) {
        if !meta.is_dir() {
            if name != MARKERS[1] {
                found.push(entry);
            }
            continue;
        }
        for (cover, family, m) in children(&entry) {
            if m.is_dir() && family.starts_with("cover-") {
                found.extend(
                    children(&cover.join("target"))
                        .into_iter()
                        .filter(|(_, n, m)| m.is_file() && n.ends_with(".profraw"))
                        .map(|(p, _, _)| p),
                );
            }
        }
    }
    found
        .into_iter()
        .filter(|p| super::idle(p, cutoff))
        .map(|p| (p, STRAY))
        .collect()
}

/// A build directory proven dead: no live tree has its name (None, the clones directory unread: none is), no code path builds into
/// it, and every tree its dep-info names is gone.
pub(super) fn dead(target: &Path, name: &str, live: Option<&[String]>) -> bool {
    live.is_some_and(|l| !l.iter().any(|n| n == name))
        && !BUILT_INTO.contains(&name)
        && built_from(target).is_some_and(|trees| trees.iter().all(|t| !t.exists()))
}

/// The files cargo writes at a target directory's root before it builds anything; a directory holding nothing else is a SHELL.
const MARKERS: [&str; 2] = [".rustc_info.json", "CACHEDIR.TAG"];
const LOOSE: &str =
    "no build directory at the cache's root (a loose file, or a shell of cargo's markers alone)";

/// A shell (451 T523): a directory of no live tree's name that holds nothing but cargo's markers, so nothing built is lost - `tree/`'s
/// 12 KB after its profile was evicted (2026-11-27 12:45Z). "No subdirectory" is no test: `diagram-research/` has none and holds a
/// kept guard binary. A build starting into a shell is safe whether or not the idle wait applies (past the budget the cutoff is now):
/// the cache's share is planned only while no build runs, `take` asks again before each removal, and a held path is `in_use`.
fn shell(target: &Path, name: &str, live: Option<&[String]>) -> bool {
    live.is_some_and(|l| !l.iter().any(|n| n == name))
        && std::fs::read_dir(target).is_ok_and(|d| {
            d.flatten().all(|e| {
                e.file_type().is_ok_and(|t| t.is_file())
                    && MARKERS.iter().any(|m| e.file_name() == *m)
            })
        })
}

/// What the cache's budget asks of a plan (451 T245): the bytes to free (0 within the budget), and the time before which a live tree's
/// profile counts idle.
#[derive(Clone, Copy)]
pub(crate) struct Budget {
    pub need: u64,
    pub idle: SystemTime,
}

/// The names of the trees whose build directories are never removed whole: the mirror's and every clone's, and in the develop branch
/// layout the landing trees' roles (463 T013); None where the clones directory cannot be read, in today's layout.
pub(super) fn trees(c: &Config) -> Option<Vec<String>> {
    // the develop branch layout (463 T013, FR-008), the layout resolver's word on the main checkout: its registered worktrees and its
    // landing trees' roles are the live trees, so a clones directory gone (or never made) reads as none, not as unread
    let layout = layout::Layout::of(&c.mirror).filter(|l| l.shape() == layout::Shape::Layout);
    let clones = match std::fs::read_dir(&c.clones) {
        Ok(d) => d.flatten().collect(),
        Err(_) if layout.is_some() => Vec::new(),
        Err(_) => return None,
    };
    let mut names: Vec<String> = clones
        .iter()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    let tooling: Vec<String> = names
        .iter()
        .flat_map(|n| LANDING.iter().map(move |s| format!("{n}{s}")))
        .collect();
    names.extend(tooling);
    // the same landing trees made at their roles under `.worktrees/` (`land`, `tooling`, `land-tooling`), whether or not on disk
    names.extend(layout.iter().flat_map(|l| {
        LANDING.iter().filter_map(|s| {
            l.role_tree(s.trim_start_matches('-'))
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
        })
    }));
    names.extend(
        c.mirror
            .file_name()
            .map(|n| n.to_string_lossy().into_owned()),
    );
    names.extend(
        worktrees(c)
            .into_iter()
            .filter_map(|w| w.tree.file_name().map(|n| n.to_string_lossy().into_owned())),
    );
    Some(names)
}

/// The trees a build directory was built from, read from its profiles' top dep-info (`<target>/<profile>/*.d` and one more level,
/// `cover-gate/target`'s, never a store): each source path's part before `/rust/`. None where none reads, so a build directory that
/// cannot be proven dead is kept (451 T158: `rc`, 11 GB, its tree `/tmp/t94/rc` a plain clone no worktree list names).
fn built_from(target: &Path) -> Option<Vec<PathBuf>> {
    let mut deps = Vec::new();
    dep_info(target, 3, &mut deps);
    let mut trees: Vec<PathBuf> = Vec::new();
    for d in deps {
        let text = std::fs::read_to_string(&d).unwrap_or_default();
        let sources = text.split_once(": ").map_or("", |(_, s)| s);
        for word in sources.split_whitespace() {
            if let Some((tree, _)) = word.split_once("/rust/") {
                let tree = PathBuf::from(tree);
                if tree.is_absolute() && !trees.contains(&tree) {
                    trees.push(tree);
                }
            }
        }
    }
    (!trees.is_empty()).then_some(trees)
}

fn dep_info(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    for (path, name, meta) in children(dir) {
        if meta.is_dir() && depth > 1 && !STORES.contains(&name.as_str()) {
            dep_info(&path, depth - 1, out);
        } else if meta.is_file() && path.extension().is_some_and(|e| e == "d") {
            out.push(path);
        }
    }
}

/// A registered worktree of the mirror or a clone whose tree still exists: the tree, the repository it belongs to, and its
/// administrative directory (`<repo>/.git/worktrees/<id>`).
pub(crate) struct Worktree {
    pub tree: PathBuf,
    pub repo: PathBuf,
    pub admin: PathBuf,
}

/// Every registered worktree of the mirror and of each clone (`.git/worktrees/*/gitdir`, its tree the `.git` file's directory), the
/// ones whose tree is gone left out (`git worktree prune`'s to drop).
pub(crate) fn worktrees(c: &Config) -> Vec<Worktree> {
    let repos = std::fs::read_dir(&c.clones)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .chain(std::iter::once(c.mirror.clone()));
    let mut out = Vec::new();
    for repo in repos {
        for (admin, _, _) in children(&repo.join(".git/worktrees")) {
            let gitdir = std::fs::read_to_string(admin.join("gitdir")).unwrap_or_default();
            let tree = Path::new(gitdir.trim()).parent().unwrap_or(Path::new(""));
            if tree.is_dir() {
                out.push(Worktree {
                    tree: tree.to_path_buf(),
                    repo: repo.clone(),
                    admin,
                });
            }
        }
    }
    out
}

/// A build directory something uses now: a live process holds a path under it, or a run record in it (`rust-checks-run.json`, at
/// most three down: the target's own and a coverage family's `view/<crate>`) names a member whose process still runs.
pub(super) fn in_use(target: &Path, held: &[PathBuf], proc: &Path) -> bool {
    held.iter().any(|h| h.starts_with(target)) || run_member_alive(target, 3, proc)
}

pub(super) fn run_member_alive(dir: &Path, depth: usize, proc: &Path) -> bool {
    let record = std::fs::read_to_string(dir.join("rust-checks-run.json")).unwrap_or_default();
    let v: serde_json::Value = serde_json::from_str(&record).unwrap_or_default();
    let members = v["members"].as_array().map_or(&[][..], Vec::as_slice);
    let live = members.iter().any(|m| {
        let pid = m["pid"].as_u64().unwrap_or(0);
        pid > 0 && started(proc, pid).is_some_and(|s| Some(s) == m["start"].as_u64())
    });
    live || (depth > 1
        && children(dir)
            .into_iter()
            .any(|(p, _, m)| m.is_dir() && run_member_alive(&p, depth - 1, proc)))
}

/// A process's start in clock ticks since boot (`/proc/<pid>/stat`'s 22nd field), None where it does not run.
pub(super) fn started(proc: &Path, pid: u64) -> Option<u64> {
    let stat = std::fs::read_to_string(proc.join(pid.to_string()).join("stat")).ok()?;
    stat.rsplit_once(") ")?
        .1
        .split_whitespace()
        .nth(19)?
        .parse()
        .ok()
}

/// Every store at most `depth` below `dir`, never through a symlink and never into a store.
fn find_stores(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    for (path, name, meta) in children(dir) {
        if !meta.is_dir() {
            continue;
        }
        if STORES.contains(&name.as_str()) {
            out.push(path);
        } else if depth > 1 {
            find_stores(&path, depth - 1, out);
        }
    }
}

/// A store's entries beyond each crate kind's newest `keep`, idle past `cutoff`; an entry whose age cannot be read is kept.
fn stale_variants(store: &Path, cutoff: SystemTime, keep: usize) -> Vec<(PathBuf, &'static str)> {
    let mut groups: BTreeMap<(String, String), Vec<(SystemTime, PathBuf)>> = BTreeMap::new();
    for (path, name, _) in children(store) {
        if let Some(t) = newest(&path) {
            let key = (variant_of(&name), kind(store, &path, &name));
            groups.entry(key).or_default().push((t, path));
        }
    }
    let mut out = Vec::new();
    for mut variants in groups.into_values() {
        variants.sort_by(|a, b| b.0.cmp(&a.0));
        out.extend(
            variants
                .into_iter()
                .skip(keep)
                .filter(|(t, _)| *t < cutoff)
                .map(|(_, p)| (p, "an old build variant of a crate")),
        );
    }
    out
}

/// A store entry's unit kind (473 T04): its fingerprint's (`lib-serde_json`, `run-build-script-build-script-build`, ...), a `deps/`
/// file's and a `build/` directory's read from the profile's `.fingerprint/` entry of the same unit; empty for `incremental/`, whose
/// names carry no unit's hash, and where no fingerprint reads.
fn kind(store: &Path, path: &Path, name: &str) -> String {
    let fingerprints = store.with_file_name(".fingerprint");
    match store.file_name().and_then(|n| n.to_str()) {
        Some(".fingerprint") => super::prune::kind_of(path),
        Some("deps") => super::prune::kind_of(&fingerprints.join(super::prune::unit_of(name))),
        Some("build") => super::prune::kind_of(&fingerprints.join(name)),
        _ => String::new(),
    }
}

/// What makes entries variants of one another: the name without its trailing `-<hash>`, with its extension (`libserde-ab12.rlib`
/// -> `libserde.rlib`, `l7r_gate-0hjj` -> `l7r_gate.`).
fn variant_of(name: &str) -> String {
    let (stem, ext) = match name.rsplit_once('.') {
        Some((s, e)) if !s.is_empty() && !e.contains('-') => (s, e),
        _ => (name, ""),
    };
    let base = stem.rsplit_once('-').map_or(stem, |(b, _)| b);
    format!("{base}.{ext}")
}

#[cfg(test)]
mod tests;
