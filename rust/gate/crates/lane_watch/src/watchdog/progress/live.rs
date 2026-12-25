// What the progress checks (`super`) read of the live clone: the lane's log, the branches' reflogs, the processes under `/proc`,
// a run's attempt log and the build slots' log.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::{Branch, Seen, Taker, Tier, DEVELOP, MAIN, TOKENS_VAR};

// Whether a process named `comm` takes compiler tokens. The gate's programs go by several names with one prefix.
#[must_use]
pub fn takes_tokens(comm: &str) -> bool {
    matches!(comm, "make" | "cargo" | "rustc") || comm.starts_with("l7r-gate")
}

// The token takers under `proc` (a `/proc`): each numbered directory whose `comm` [`takes_tokens`], with its `environ`'s
// [`TOKENS_VAR`]; a process gone or unreadable passed over.
#[must_use]
pub fn takers(proc: &Path) -> Vec<Taker> {
    let mut out: Vec<Taker> = std::fs::read_dir(proc)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|d| {
            let pid: u32 = d.file_name().to_str()?.parse().ok()?;
            let comm = std::fs::read_to_string(d.path().join("comm")).ok()?;
            let comm = comm.trim().to_owned();
            if !takes_tokens(&comm) {
                return None;
            }
            let env = std::fs::read(d.path().join("environ")).ok()?;
            let want = format!("{TOKENS_VAR}=");
            let tokens = env
                .split(|b| *b == 0)
                .filter_map(|v| std::str::from_utf8(v).ok())
                .find_map(|v| v.strip_prefix(want.as_str()).map(str::to_owned));
            Some(Taker { pid, comm, tokens })
        })
        .collect();
    out.sort_by_key(|t| t.pid);
    out
}

fn git(common: &Path, args: &[&str]) -> Option<String> {
    crate::git::git(common, args).map(|s| s.trim().to_owned())
}

// The last `n` moves of `rf` by its reflog, newest first: when each was made (seconds) and the commit it moved to. The time is the
// move's own. The commit's would be earlier, by the whole of a check where promotion moves `develop`.
#[must_use]
pub fn moves(common: &Path, rf: &str, n: usize) -> Vec<(f64, String)> {
    let n = format!("-{n}");
    let args = ["log", "-g", &n, "--date=unix", "--format=%H %gd", rf, "--"];
    git(common, &args)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| {
            let (sha, entry) = l.split_once(' ')?;
            let (_, at) = entry.strip_suffix('}')?.rsplit_once("@{")?;
            Some((at.parse().ok()?, sha.to_owned()))
        })
        .collect()
}

// When `rf` last moved by its reflog (seconds), and how many commits `ahead` holds that it lacks.
fn moved(common: &Path, rf: &str, ahead: &str) -> (Option<f64>, usize) {
    let at = moves(common, rf, 1).first().map(|(at, _)| *at);
    let n = git(common, &["rev-list", "--count", &format!("{rf}..{ahead}")])
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    (at, n)
}

// The branches under `common`: `develop`, fed by `staging`, and `origin/main`, fed by `develop`. The second is none while the
// switch `validation` is off, since main then stands still by design.
#[must_use]
pub fn branches(common: &Path) -> (Option<Branch>, Option<Branch>) {
    let (at, behind) = moved(common, "refs/heads/develop", "refs/heads/staging");
    let develop = Branch {
        kind: DEVELOP,
        name: "develop",
        over: "staging",
        moved: at,
        behind,
    };
    let main = (!l7r_lane::validation::off(common)).then(|| {
        let (at, behind) = moved(common, "refs/remotes/origin/main", "refs/heads/develop");
        Branch {
            kind: MAIN,
            name: "origin/main",
            over: "develop",
            moved: at,
            behind,
        }
    });
    (Some(develop), main)
}

// The events of the lane's log that the progress checks read (`super::running`, `super::median`), as its lines quote them.
const READ: [&str; 5] = [
    "\"snapshot\"",
    "\"run\"",
    "\"batch\"",
    "\"landed\"",
    "\"fixup\"",
];

// What the progress checks read under `common`, the processes under `proc`.
#[must_use]
pub fn read(common: &Path, proc: &Path) -> Seen {
    let (develop, main) = branches(common);
    Seen {
        lines: crate::log::holding(&crate::log::path(common), &READ),
        develop,
        main,
        takers: takers(proc),
    }
}

// The build slots' logs, older first (`slot/mark.rs` of the `rustc` crate), and the variable that names their directory.
const HOLDS: [&str; 2] = ["holds.1.jsonl", "holds.jsonl"];
const SLOT_DIR: &str = "L7R_BUILD_SLOT_DIR";

// How many crates the build slots' log shows built in `tier`'s tree under `common` since `since` (epoch seconds), each counted
// once, from the `Hold` rows that name that tree. None where there is no such log.
#[must_use]
pub fn built(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    tier: &Tier,
    since: f64,
) -> Option<usize> {
    let home = || Some(Path::new(&env("HOME")?).join(".cache/l7r-build-slots"));
    let dir = env(SLOT_DIR).map(PathBuf::from).or_else(home)?;
    let tree = l7r_base::layout::Layout::from_common(common).role_tree(tier.tree);
    let tree = tree.display().to_string();
    let from = crate::watchdog::stamp(since);
    let texts: Vec<String> = HOLDS
        .iter()
        .filter_map(|f| std::fs::read_to_string(dir.join(f)).ok())
        .collect();
    let crates: BTreeSet<String> = texts
        .iter()
        .flat_map(|t| t.lines())
        .filter(|l| l.contains(&tree))
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter(|v| v["ev"] == "Hold" && v["clone"] == tree.as_str())
        // both stamps are cut to the second (`2026-12-22T14:04:32`), since what follows the seconds differs between them
        .filter(|v| v["t0"].as_str().and_then(|t| t.get(..19)) >= from.get(..19))
        .flat_map(|v| v["crates"].as_array().cloned().unwrap_or_default())
        .filter_map(|c| c.as_str().map(str::to_owned))
        .collect();
    (!texts.is_empty()).then_some(crates.len())
}

// The attempt log of run `id` in `dir` (the lane's `attempts`): `<id>.log`, else the newest `<id>-*.log`; its path and text.
#[must_use]
pub fn attempt(dir: &Path, id: &str) -> Option<(String, String)> {
    let own = dir.join(format!("{id}.log"));
    let path = if own.is_file() {
        own
    } else {
        let pre = format!("{id}-");
        std::fs::read_dir(dir)
            .ok()?
            .flatten()
            .filter(|d| {
                d.file_name()
                    .to_str()
                    .is_some_and(|n| n.starts_with(&pre) && n.ends_with(".log"))
            })
            .max_by_key(|d| d.metadata().and_then(|m| m.modified()).ok())?
            .path()
    };
    let text = std::fs::read_to_string(&path).ok()?;
    Some((path.display().to_string(), text))
}
