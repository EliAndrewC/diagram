// THE PER-CLONE LEFTOVERS (451 T246; the GM 2026-11-25: "the old task scratch folder is over 1/3 of a gigabyte? That doesn't seem
// right to me"). What a clone's own directories kept that nothing removed, measured 2026-11-25 (`du` of each, `find -printf '%T'`):
//
// - A TASK'S SCRATCH in the git directory, `.git/t<N>...` (451 T204's 335 MB copy of the tree and gate binary, T192's 14 MB, removed
//   by hand; 23 entries and 1.1 MB left, mostly land logs), and A HANDOFF'S SCRATCH FOLDER, `.git/l7r-handoffs/T<N>-<what>/` (T432
//   55 MB, T433 36 MB, T435 35 MB of a 207 MB folder): taken by `make land` for the tasks it lands ([`landed`]), each a directory,
//   never a handoff note (`T<N>-<agent>.md`, which `land/writers.rs` and the context-cap guard read) nor a loose file (`t<N>-land.log`,
//   a few kilobytes: a landing's own log, written while it runs). A number another feature started within the day is left
//   (`tmp::landed`'s rule: `T432-scratch` is 449's).
// - A REVIEW SNAPSHOT, `.git/review-snapshot/<unit>/` (1.75 GB in 141, one a unit, `l7r-gate reviews snapshot` clearing a unit's own
//   before it takes it again): taken once idle past `SCRATCH_SWEEP_SNAPSHOT_DAYS` ([`snapshots`]) unless it holds `tree.json`.
//   MEASURED FIRST, 2026-11-25 (`scratchpad/t246-snapread.py` over the `-diagram*` transcripts: an Agent prompt naming
//   `review-snapshot/<unit>` is a read, a tool result naming its `dispatch.md` a take): 245 reads of 57 units, each at most 10.6 h after
//   its unit's last take, none past 72 h; the 58 with no take in the transcripts read the review tree's snapshots, 5 within 0.1 h of the
//   `dispatch.md` on disk and 53 taken again since. A snapshot without `tree.json` is read only by its unit's dispatch (`prereq.rs`'s
//   `stale_maps`, the pair guard's prompt file), so a week idle is 16 times the oldest read. One WITH `tree.json` (the review tree's,
//   451 T164: 58, all of 2026-11-23) is read after its review too - `tree::of_unit` keys the unit's content key, its verdict's carry,
//   the checkpoint and the arbiter's round count to its copy, and without it they read the live pool - so it is KEPT whatever its age
//   while it CARRIES A VERDICT ([`carries_verdict`], 473 T09): its unit's verdict a PASS or NEEDS-WORK whose content key, or whose
//   clean change-scoped round's `to`, is the copy's key - `prereq::carried`'s test, the one way a reader's answer hangs on the copy.
//   One carrying none - no verdict yet, a NOT-REVIEWABLE, a verdict keyed to another copy - goes idle past the snapshot age as any
//   other: a review in progress is read within hours (the measurement above), and `make verify` takes it again. MEASURED 2026-12-03
//   over the mirror's 58 (218 MB, all the review tree's): 33 with no verdict, 10 a verdict on another key, 12 carried by the copy
//   alone (the live sheet moved since) and 3 whose copy is the live sheet; so 43 (about 170 MB) go and 15 (about 60 MB) stay. A
//   carried one goes too, idle past the same age, once NO TREE OWES ITS UNIT ([`owed_units`], 473 T10: 12 of those 15, about
//   48 MB, their live sheets moved since): every tree but the mirror is asked `reviews owed --units --landing` by the newest gate
//   built, and where none is built or a tree cannot answer, every carried one stays.
// - A DEAD STORE of the generation cache, `<tree>/.gencache/<store>` other than `rust` ([`dead_stores`]): the Python engine's roll
//   store and per-map entries (6.1 GB of `rolls` in one clone, unwritten since that engine was deleted on 2026-11-07, which
//   `sync-with-main.sh` already calls a dead store; no code reads `.gencache/` but `.gencache/rust`, `rg '\.gencache'` 2026-11-25),
//   taken once idle past `SCRATCH_SWEEP_DAYS`. The live cache, `.gencache/rust` (16 MB), holds its own lock and read table and is
//   never taken.
// - AN EVENT LOG'S COPY, `.git/l7r-events/<log>.jsonl.pre-<what>` ([`event_copies`], 473 T09): a hand-made copy kept before a
//   rewrite of the log (`449-rust-codebase.jsonl.pre-t168`, 27 MB, before 451 T168's refile on 2026-11-23), which no reader opens -
//   they read `*.jsonl`, and `measure audit` passes the copy over by name - taken once idle past `SCRATCH_SWEEP_DAYS`. The layout
//   cutover's `.pre-463` files sit in the git directory itself, not here, and are never taken.
//
// The trees are the mirror and every directory under the clones directory (and, in the develop branch layout, under the main
// checkout's `.worktrees/`, 463 T023); a git directory is a tree's own `.git` directory (a
// worktree's `.git` is a file, its scratch in its clone's).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::SystemTime;

use l7r_base::layout::Layout;

use super::{children, idle, Config};

// The live generation cache's store, never taken.
const LIVE_STORE: &str = "rust";

// THE GITHUB CREDENTIAL FILE IS NEVER SWEPT (feature 464 T60): the container's credential helper reads it from a tree's own git
// directory (`<git dir>/github-credentials`, a linked worktree's `<common>/worktrees/<name>`), and nothing in the tree can make it
// again. On 2026-11-29 the clone's was found missing and a sweep suspected; no sweep's rule matched its name (each takes `t<N>...`,
// `l7r-handoffs/T<N>-...`, `review-snapshot/<unit>` or `.gencache/<store>` entries), and this keeps it so whatever a later rule
// matches: an entry that is the file, or a directory holding it, is never planned (`sweep::items`, every plan's last step).
pub(crate) const CREDENTIALS: &str = "github-credentials";

// Whether `path` is the credential file or a directory holding it directly, which no sweep takes.
// PROCESS: DISK_SWEPT_BY_AGE.live_kept
pub(crate) fn credentials_kept(path: &Path) -> bool {
    path.file_name().is_some_and(|n| n == CREDENTIALS)
        || std::fs::symlink_metadata(path.join(CREDENTIALS)).is_ok()
}

// The mirror and every directory under the clones directory, and in the develop branch layout every directory under the main
// checkout's `.worktrees/` (463 T023, the layout resolver's word, `trees::layout_trees`).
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
// verdict is carried by ([`carries_verdict`], 473 T09) - and those carrying one whose unit no tree owes ([`owed_units`], 473 T10).
// PROCESS: DISK_SWEPT_BY_AGE.snapshots_by_age
pub(super) fn snapshots(c: &Config, cutoff: SystemTime) -> Vec<(PathBuf, &'static str)> {
    // asked once, and only where an idle snapshot carries a verdict: a tree's ask takes about 0.7 s (2026-12-04)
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
// among them), asked of the newest gate built ([`gate`]) - every tree but the mirror, which is never a workspace (its ask listed 110
// units on 2026-12-04, main at origin/main). None where no gate is built or a tree's ask fails: owed unknown, every carried snapshot
// kept (473 T10).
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

// The gate asked which units every tree owes (473 T10): `SCRATCH_SWEEP_GATE`, else the newest any tree has built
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
// by its copy, as `prereq::carried` reads one (473 T09): a PASS or NEEDS-WORK whose content key is the copy's, or whose clean
// change-scoped round moved it to the copy's - so a reader's answer would change were it taken.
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

// The event logs' hand-made copies (`<log>.jsonl.pre-<what>`) in every git directory, idle since `cutoff` (473 T09).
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

// The feature and task number an entry named by `make builder-brief`'s prefix gives (473 T05): `<F>-t<N>` then anything but a digit
// (`473-t05-red.log` is 473's T5, `473-t050` its T50); none for a bare `t<N>` entry or a name with no number after `-t`.
pub(super) fn feature_named(name: &str) -> Option<(&str, u64)> {
    let (feature, rest) = name.split_once('-')?;
    if feature.is_empty() || !feature.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    number(rest, 't').map(|n| (feature, n))
}

// THE LANDING SESSION'S SCRATCHPAD (451 T517): the landed tasks' own scratch worlds in it - an entry named for the task's number,
// `t<N>` then anything but a digit (`t373/`, `t386-bench/`, `t517-sizes.txt`; `t51` is never `t515`'s), a file or a directory,
// holding no registered worktree's tree. The session is the one landing (`CLAUDE_CODE_SESSION_ID`, the sweep's `keep`), found under
// whichever slug of the root holds it: builders write into their coordinator's scratchpad (451 T271), and its slug is the tree the
// session started in, not the clone it lands from. No session, none: another session's scratchpad is judged by the age rule alone.
// A bare `t<N>` entry is taken for a number of `bare` (the landed numbers no other feature holds, [`open_elsewhere`]); one naming
// its feature, `<F>-t<N>` (473 T05: `make builder-brief`'s prefix since), for a number of `named` when `<F>` is `feature`'s id,
// whatever another feature holds - its name says whose it is.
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

// The numbers of `numbers` another feature than `feature` still holds (451 T517, 462 T550). A live scratchpad has no age rule to
// fall back on, as `/tmp`'s has (`tmp::landed`'s day), and a bare scratch entry names its task's number but never its feature
// (`t<N>-`, 451 T271; a builder's names both since 473 T05, and [`scratchpad`] takes those without this rule), so a number is held while ANOTHER feature has an open box of it in its `tasks.md` or `tasks-done.md`, started or not.
// They are read in the clone's `specs/`, beside the git directory holding `starts`: the clone that lands, never the `/diagram`
// mirror, which lags (462 T533's one-off take read the mirror and took 144 entries of 461's open T50-T69). A ticked box holds
// nothing: its own landing took its scratch. So 451's `Withdrawn: moved to 462` lines hold nothing, and the moved task's open box
// in 462 holds the number at every other feature's landing while 462's own takes it. A start of another feature whose `tasks.md`
// cannot be read holds its number too (the T517 builder's conservative branch). Measured 2026-11-27 over the clone's specs
// (`scratchpad/t550-measure2.py`): of 451's 537 numbers 184 are held so, of 461's 70 56, of 462's 113 14; with ticked boxes
// holding too, all 70 of 461's and 94 of 462's would be held and the take all but gone.
// PROCESS: DISK_SWEPT_BY_AGE.landed_scratch
pub(super) fn open_elsewhere(starts: &Path, feature: &str, numbers: &[u64]) -> Vec<u64> {
    let text = l7r_records::features::marks::live_starts(
        &std::fs::read_to_string(starts).unwrap_or_default(),
    );
    // the coordinator's tree, the layout resolver's word on the git directory holding `starts` (463 T023): today the common
    // directory's parent, the clone; in the develop branch layout the registry's coordinator's tree, never the main checkout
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
            // GUARD_EDIT_OK: 477 T330 the open boxes read whole, a rolled-over tasks.md's parts too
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
