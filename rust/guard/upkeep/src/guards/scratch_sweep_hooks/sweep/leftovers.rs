// What a clone's own directories keep that nothing else removes:
//
// - A task's scratch in the git directory, `.git/t<N>...`, and a handoff's scratch folder, `.git/l7r-handoffs/T<N>-<what>/`: taken by
//   `make land` for the tasks it lands ([`landed`]). Only a directory is taken, never a handoff note (`T<N>-<agent>.md`, which
//   `rust/gate/crates/land_run/src/writers.rs` and the context-cap guard read) nor a loose file (`t<N>-land.log`, a landing's own log,
//   written while it runs). A number another feature started within the day is left (`tmp::landed`'s rule).
// - A review snapshot, `.git/review-snapshot/<unit>/`: taken once idle past `SCRATCH_SWEEP_SNAPSHOT_DAYS` ([`snapshots`]). One without
//   `tree.json` is read only by its unit's dispatch, within hours of being taken, so the age is far past its last reader. One with
//   `tree.json`, the review tree's, is read after its review too: `tree::of_unit`
//   (`rust/gate/crates/review_owed/src/reviews/prereq/tree.rs`) keys the unit's content key, its verdict's carry, the checkpoint and the
//   arbiter's round count to its copy, and without it they read the live pool. So it is kept, whatever its age, while it carries a
//   verdict ([`carries_verdict`]) and some tree still owes its unit ([`owed_units`]). One carrying none - no verdict yet, a
//   NOT-REVIEWABLE, a verdict keyed to another copy - goes by age like any other, since `make verify` takes it again.
// - A dead store of the generation cache, `<tree>/.gencache/<store>` other than `rust` ([`dead_stores`]): no code reads one, so it is
//   taken once idle past `SCRATCH_SWEEP_DAYS`. The live cache, `.gencache/rust`, holds its own lock and read table and is never taken.
// - An event log's copy, `.git/l7r-events/<log>.jsonl.pre-<what>` ([`event_copies`]): made by hand before a rewrite of the log and
//   opened by no reader, since they read `*.jsonl`, so it is taken once idle past `SCRATCH_SWEEP_DAYS`. The layout cutover's
//   `.pre-463` files sit in the git directory itself, not here, and are never taken.
//
// The trees are the mirror and every directory under the clones directory and, in the develop branch layout, under the main checkout's
// `.worktrees/`. A git directory is a tree's own `.git` directory; a worktree's `.git` is a file, its scratch in its clone's.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::SystemTime;

use l7r_text::layout::Layout;
use l7r_text::names::STANDALONE;

use super::{children, idle, Config};

// The live generation cache's store, never taken.
const LIVE_STORE: &str = "rust";

// The GitHub credential file is never swept: the container's credential helper reads it from a tree's own git directory (`<git
// dir>/github-credentials`, a linked worktree's `<common>/worktrees/<name>`), and nothing in the tree can make it again. So an
// entry that is the file, or holds it at any depth (a scratch clone's `<entry>/<clone>/.git`), is never planned (`sweep::items`, every
// plan's last step), never deleted (`sweep::remove`, which asks again) and no scratch worktree's (`trees::removable`).
pub(crate) const CREDENTIALS: &str = "github-credentials";

// Whether `path` is the credential file or holds it at any depth, which no sweep takes: a removal takes everything under its entry, so
// all of it is asked. One with a directory that cannot be read is kept, since nothing proves it holds none.
// PROCESS: DISK_SWEPT_BY_AGE.live_kept
pub(crate) fn credentials_kept(path: &Path) -> bool {
    !super::walk(path, |p, _| p.file_name().is_none_or(|n| n != CREDENTIALS))
}

// The mirror and every directory under the clones directory, and in the develop branch layout every directory under the main
// checkout's `.worktrees/` (`trees::layout_trees`).
fn trees(c: &Config) -> Vec<PathBuf> {
    let mut out = vec![c.mirror.clone()];
    let own = super::trees::layout_trees(c);
    for dir in std::iter::once(&c.clones).chain(own.as_ref()) {
        out.extend(
            children(dir)
                .into_iter()
                .filter(|(_, _, m)| m.is_dir())
                .map(|(p, _, _)| p),
        );
    }
    out
}

// Each tree's own git directory: one whose `.git` is a directory, the common one (a worktree's `.git` is a file naming its
// repository's, which another tree here already gives - the mirror's in the develop branch layout).
pub(crate) fn git_dirs(c: &Config) -> Vec<PathBuf> {
    trees(c)
        .into_iter()
        .map(|t| t.join(".git"))
        .filter(|g| std::fs::symlink_metadata(g).is_ok_and(|m| m.is_dir()))
        .collect()
}

// Each tree's generation cache, where it has one.
pub(crate) fn gencaches(c: &Config) -> Vec<PathBuf> {
    trees(c)
        .into_iter()
        .map(|t| t.join(".gencache"))
        .filter(|g| g.is_dir())
        .collect()
}

// Whether a generation cache's store is the live one.
pub(crate) fn live_store(name: &str) -> bool {
    name == LIVE_STORE
}

// The review snapshots idle since `cutoff` that carry no verdict - every one without `tree.json`, and a review tree's whose copy no
// verdict is carried by ([`carries_verdict`]) - and those carrying one whose unit no tree owes ([`owed_units`]).
// PROCESS: DISK_SWEPT_BY_AGE.snapshots_by_age
pub(super) fn snapshots(c: &Config, cutoff: SystemTime) -> Vec<(PathBuf, &'static str)> {
    // asked once, and only where an idle snapshot carries a verdict: a tree's ask takes most of a second
    let mut owed: Option<Option<BTreeSet<String>>> = None;
    let mut out = Vec::new();
    for g in git_dirs(c) {
        for (p, name, m) in children(&g.join("review-snapshot")) {
            if !m.is_dir() || !idle(&p, cutoff) {
                continue;
            }
            if !carries_verdict(&g, &p) {
                out.push((
                    p,
                    "a review snapshot idle past its age, carrying no verdict",
                ));
            } else if owed
                .get_or_insert_with(|| owed_units(c))
                .as_ref()
                .is_some_and(|units| !units.contains(&name))
            {
                out.push((
                    p,
                    "a review snapshot idle past its age, its verdict carried but its unit owed in no tree",
                ));
            }
        }
    }
    out
}

// Every review unit any tree owes, at landing (`l7r-gate reviews owed --root <tree> --units --landing`, the glyph units not yet due
// among them), asked of the newest gate built ([`gate`]). The mirror is not asked: it is never a workspace, and it would list units no
// one is working on. None where no gate is built or a tree's ask fails: what is owed is then unknown, and every carried snapshot is
// kept.
// PROCESS: DISK_SWEPT_BY_AGE.snapshots_by_age
fn owed_units(c: &Config) -> Option<BTreeSet<String>> {
    let gate = gate(c)?;
    let mut units = BTreeSet::new();
    for tree in trees(c) {
        if tree == c.mirror || std::fs::symlink_metadata(tree.join(".git")).is_err() {
            continue;
        }
        let out = Command::new(&gate)
            .args(["reviews", "owed", "--root"])
            .arg(&tree)
            .args(["--units", "--landing"])
            .current_dir(&tree)
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .ok()
            .filter(|o| o.status.success())?;
        units.extend(
            String::from_utf8_lossy(&out.stdout)
                .lines()
                .filter_map(|l| l.split('\t').next())
                .filter(|u| !u.is_empty())
                .map(str::to_owned),
        );
    }
    Some(units)
}

// The gate asked which units every tree owes: `SCRATCH_SWEEP_GATE`, else the newest any tree has built
// (`<cargo>/<tree>/tool/l7r-gate`) - a built binary, never a tree's launcher, which would build one from a detached sweep.
pub(super) fn gate(c: &Config) -> Option<PathBuf> {
    c.gate.clone().or_else(|| {
        children(&c.cargo)
            .into_iter()
            .map(|(p, _, _)| p.join("tool/l7r-gate"))
            .filter_map(|p| Some((std::fs::metadata(&p).ok()?.modified().ok()?, p)))
            .max()
            .map(|(_, p)| p)
    })
}

// A JSON file's object, or `Null` where it is missing or torn.
fn json_at(path: &Path) -> serde_json::Value {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

// Whether the review snapshot `snap` in the git directory `git` is the review tree's (`tree.json`) and its unit's verdict is carried
// by its copy, as `prereq::carried` (`rust/gate/crates/review_owed/src/reviews/prereq.rs`) reads one: a PASS or NEEDS-WORK whose content
// key is the copy's, or whose clean change-scoped round moved it to the copy's. That is the one way a reader's answer would change
// were the snapshot taken.
// PROCESS: DISK_SWEPT_BY_AGE.snapshots_by_age
pub(crate) fn carries_verdict(git: &Path, snap: &Path) -> bool {
    let tree = json_at(&snap.join("tree.json"));
    let Some(on) = tree.get("on").and_then(serde_json::Value::as_str) else {
        return false;
    };
    let unit = snap.file_name().unwrap_or_default().to_string_lossy();
    let v = json_at(&git.join("review-verdicts").join(format!("{unit}.json")));
    let text = |v: &serde_json::Value, k: &str| {
        v.get(k)
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    let at = text(&v, "content_key");
    if !matches!(text(&v, "verdict").as_str(), "PASS" | "NEEDS-WORK") || at.is_empty() {
        return false;
    }
    let read = |ext: &str| {
        std::fs::read(snap.join("clone").join(format!("{on}.{ext}"))).unwrap_or_default()
    };
    let copy = l7r_base::sha256::sheet_key(on, &read("svg"), &read("notes.md"));
    let scoped = v.get("scoped").cloned().unwrap_or_default();
    at == copy
        || (scoped.get("clean") == Some(&serde_json::Value::Bool(true))
            && text(&scoped, "from") == at
            && text(&scoped, "to") == copy)
}

// The event logs' hand-made copies (`<log>.jsonl.pre-<what>`) in every git directory, idle since `cutoff`.
// PROCESS: DISK_SWEPT_BY_AGE.scratch_by_age
pub(super) fn event_copies(c: &Config, cutoff: SystemTime) -> Vec<(PathBuf, &'static str)> {
    git_dirs(c)
        .iter()
        .flat_map(|g| children(&g.join("l7r-events")))
        .filter(|(p, name, _)| name.contains(".jsonl.pre-") && idle(p, cutoff))
        .map(|(p, _, _)| (p, "an event log's hand-made copy, idle"))
        .collect()
}

// The generation caches' dead stores, idle since `cutoff`.
// PROCESS: DISK_SWEPT_BY_AGE.scratch_by_age
pub(super) fn dead_stores(c: &Config, cutoff: SystemTime) -> Vec<(PathBuf, &'static str)> {
    gencaches(c)
        .iter()
        .flat_map(|g| children(g))
        .filter(|(p, name, _)| !live_store(name) && idle(p, cutoff))
        .map(|(p, _, _)| (p, "a dead store of the generation cache, idle"))
        .collect()
}

// The task number a name gives after `prefix` (`t204` and `t31-parked` after `t`, `T432-scratch` after `T`): its leading digits.
fn number(name: &str, prefix: char) -> Option<u64> {
    let digits: String = name
        .strip_prefix(prefix)?
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    digits.parse().ok()
}

// The landed tasks' own directories in the git directory `git`: `t<N>...` and `l7r-handoffs/T<N>-...`.
// PROCESS: DISK_SWEPT_BY_AGE.landed_scratch
pub(super) fn landed(git: &Path, numbers: &[u64]) -> Vec<(PathBuf, &'static str)> {
    let ours = |name: &str, prefix| number(name, prefix).is_some_and(|n| numbers.contains(&n));
    let mut out: Vec<(PathBuf, &'static str)> = children(git)
        .into_iter()
        .filter(|(_, name, m)| m.is_dir() && ours(name, 't'))
        .map(|(p, _, _)| {
            (
                p,
                "its task landed: the task's scratch in the git directory",
            )
        })
        .collect();
    out.extend(
        children(&git.join("l7r-handoffs"))
            .into_iter()
            .filter(|(_, name, m)| m.is_dir() && ours(name, 'T'))
            .map(|(p, _, _)| (p, "its task landed: the handoff's scratch folder")),
    );
    out
}

// The feature and task number an entry named by `make builder-brief`'s prefix gives: `<F>-t<N>` then anything but a digit
// (`473-t05-red.log` is 473's T5, `473-t050` its T50), and a standalone task's
// `standalone-s<N>` (`standalone-s2-x.log` is `standalone`'s S2); none for a bare `t<N>` entry or a name with no number after `-t`.
pub(super) fn feature_named(name: &str) -> Option<(&str, u64)> {
    let (feature, rest) = name.split_once('-')?;
    let letter = match feature {
        STANDALONE => 's',
        f if !f.is_empty() && f.bytes().all(|b| b.is_ascii_digit()) => 't',
        _ => return None,
    };
    number(rest, letter).map(|n| (feature, n))
}

// The landed tasks' own scratch in the landing session's scratchpad: an entry named for the task's number, `t<N>` then anything but a
// digit (`t373/`, `t386-bench/`; `t51` is never `t515`'s), a file or a directory, holding no registered worktree's tree. The session
// is the one landing (`CLAUDE_CODE_SESSION_ID`, the sweep's `keep`), found under whichever slug of the root holds it: builders write
// into their coordinator's scratchpad, and its slug is the tree the session started in, not the clone it lands from. With no session,
// none: another session's scratchpad is judged by the age rule alone.
//
// A bare `t<N>` entry is taken for a number of `bare` (the landed numbers no other feature holds, [`open_elsewhere`]). One naming its
// feature, `<F>-t<N>`, is taken for a number of `named` when `<F>` is `feature`'s id, whatever another feature holds: its name says
// whose it is.
// PROCESS: DISK_SWEPT_BY_AGE.landed_scratch
pub(super) fn scratchpad(
    c: &Config,
    feature: &str,
    bare: &[u64],
    named: &[u64],
) -> Vec<(PathBuf, &'static str)> {
    if c.keep.is_empty() {
        return Vec::new();
    }
    let id = feature.split('-').next().unwrap_or_default();
    let ours = |name: &str| match feature_named(name) {
        Some((f, n)) => f == id && named.contains(&n),
        None => number(name, 't').is_some_and(|n| bare.contains(&n)),
    };
    let trees: Vec<PathBuf> = super::worktrees(c).into_iter().map(|w| w.tree).collect();
    children(&c.root)
        .into_iter()
        .flat_map(|(slug, _, _)| children(&slug.join(&c.keep).join("scratchpad")))
        .filter(|(p, name, _)| ours(name) && !trees.iter().any(|t| t.starts_with(p)))
        .map(|(p, _, _)| {
            (
                p,
                "its task landed: its scratch world in a session's scratchpad",
            )
        })
        .collect()
}

// The number an open box gives, `- [ ] T50 ...` or an older feature's `- [ ] **T007** ...`, at any indent; none for a ticked box,
// a box with no id (`- [ ] GM review`) or another number's (`T1650` is never `T165`'s, [`number`]).
fn open_box(line: &str) -> Option<u64> {
    let rest = line.trim_start().strip_prefix("- [ ] ")?;
    number(rest.strip_prefix("**").unwrap_or(rest), 'T')
}

// The numbers of `numbers` another feature than `feature` still holds. A bare scratch entry names its task's number but not its
// feature, and a live scratchpad has no age rule to fall back on as `/tmp` has, so a number is held while another feature has an open
// box of it in its `tasks.md` or `tasks-done.md`, started or not. A ticked box holds nothing: its own landing took its scratch, and
// were it to hold too, nearly every number would be held and nothing taken. A start of another feature whose `tasks.md` cannot be read
// holds its number, to be safe.
//
// The boxes are read in the `specs/` of the coordinator's tree (in the older layout, the clone that lands), never in the main
// checkout, which lags and would show an open task as absent.
// PROCESS: DISK_SWEPT_BY_AGE.landed_scratch
pub(super) fn open_elsewhere(starts: &Path, feature: &str, numbers: &[u64]) -> Vec<u64> {
    let text = l7r_records::features::marks::live_starts(
        &std::fs::read_to_string(starts).unwrap_or_default(),
    );
    // the coordinator's tree, resolved from the git directory holding `starts`: the common directory's parent, the clone; in the
    // develop branch layout the coordinator's tree the registry names, never the main checkout
    let tree = Layout::from_common(starts.parent().unwrap_or(Path::new(""))).coordinator();
    let id = |f: &str| f.split('-').next().unwrap_or_default().to_owned();
    let ours = |f: &str| id(f) == id(feature);
    let dirs: Vec<(PathBuf, String)> = l7r_records::features::spec_dir::all(&tree)
        .into_iter()
        .map(|d| (d.clone(), l7r_records::features::spec_dir::name(&d)))
        .collect();
    let open: Vec<u64> = dirs
        .iter()
        .filter(|(_, name)| !ours(name))
        .flat_map(|(d, _)| {
            // the open boxes read whole, a rolled-over `tasks.md`'s parts too
            [
                l7r_records::features::tasks::open_text(d).unwrap_or_default(),
                std::fs::read_to_string(d.join("tasks-done.md")).unwrap_or_default(),
            ]
        })
        .flat_map(|t| t.lines().filter_map(open_box).collect::<Vec<u64>>())
        .collect();
    let unreadable = |f: &str| {
        dirs.iter()
            .find(|(_, name)| id(name) == id(f))
            .is_none_or(|(d, _)| !d.join("tasks.md").is_file())
    };
    numbers
        .iter()
        .copied()
        .filter(|n| {
            open.contains(n)
                || text.lines().any(|l| {
                    let v: serde_json::Value = serde_json::from_str(l).unwrap_or_default();
                    let (f, task) = (
                        v["feature"].as_str().unwrap_or(""),
                        v["task"].as_str().unwrap_or(""),
                    );
                    !f.is_empty() && !ours(f) && number(task, 'T') == Some(*n) && unreadable(f)
                })
        })
        .collect()
}

#[cfg(test)]
mod tests;
