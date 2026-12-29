// What the progress checks (`super`) read of the live clone: the lane's log, the branches' reflogs, the processes under `/proc`,
// a run's attempt log and the build slots' log.

use std::collections::{BTreeSet, HashSet};
use std::path::{Path, PathBuf};

use karo_gate_memory::mem_limit;
use karo_lane::compiler_places;

use super::{Branch, Seen, Taker, Tier, DEVELOP, MAIN, TOKENS_VAR};
use crate::tier::TIER;
use crate::wake::promotion::rested;

// The words the memory sampler runs under (`Env::live` of the `measure_sampler` crate): the one detached gate process that starts no
// build, so whatever count it was started with starves nobody, for the day or more it lives. The runners, the watchdog and the page
// queue start builds, which inherit their count, so they stay.
const SAMPLER: [&str; 3] = ["measure", "sampler", "run"];

// Whether a process named `comm`, its command line `argv`, takes compiler tokens or starts what does. The gate's programs go by
// several names with one prefix.
#[must_use]
pub fn takes_tokens(comm: &str, argv: &[&str]) -> bool {
    let gate = comm.starts_with("karo-gate") && argv.get(1..4) != Some(&SAMPLER[..]);
    gate || matches!(comm, "make" | "cargo" | "rustc")
}

// The container's own memory slice, whose limit lowers the pool's default.
// PROCESS: NONE
const CGROUP: &str = "/sys/fs/cgroup";

// The compiler tokens a process that sets no count uses now: the count set for the account's tokens, or fewer under a lowered memory
// limit, as `slot/pool.rs` of the `rustc` crate has them.
#[must_use]
pub fn pool(env: &dyn Fn(&str) -> Option<String>) -> usize {
    let slots = compiler_places::dir(Path::new(&env("HOME").unwrap_or_default()));
    let set = compiler_places::read(&slots).unwrap_or(compiler_places::TOKENS);
    let now = std::time::SystemTime::now();
    mem_limit::tokens(mem_limit::live(Path::new(CGROUP), &slots, now), set)
}

// The token takers under `proc` (a `/proc`): each numbered directory that [`takes_tokens`], with the count its
// `environ`'s [`TOKENS_VAR`] sets; a process gone or unreadable passed over.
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
            let line = std::fs::read(d.path().join("cmdline")).unwrap_or_default();
            let line = String::from_utf8_lossy(&line);
            if !takes_tokens(&comm, &line.split('\0').collect::<Vec<_>>()) {
                return None;
            }
            let env = std::fs::read(d.path().join("environ")).ok()?;
            let want = format!("{TOKENS_VAR}=");
            let tokens = env
                .split(|b| *b == 0)
                .filter_map(|v| std::str::from_utf8(v).ok())
                .find_map(|v| v.strip_prefix(want.as_str())?.trim().parse().ok());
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

// How many moves of a branch are read back for the arrival of the oldest work on it that waits. `staging` moved some 8,900 times in 22
// days, so this is more than two days' moves.
// PROCESS: NONE
const MOVES: usize = 1000;

// When the oldest of `waits`, commits of `rf` that wait to go on from it, came onto it: the first of its moves, back from its last, that
// put its tip on one of them. None where its reflog tells nothing of them.
#[must_use]
pub fn arrived(common: &Path, rf: &str, waits: &HashSet<&str>) -> Option<f64> {
    moves(common, rf, MOVES)
        .into_iter()
        .take_while(|(_, sha)| waits.contains(sha.as_str()))
        .last()
        .map(|(at, _)| at)
}

// Since when `rf` has taken nothing of the commits `ahead` holds that it lacks (seconds), and how many those are. It counts from `took`,
// when it last took such work, or from its last move by its reflog where that is not known; and from the oldest one's arrival where
// that is later, since a branch with nothing to take stands still rightly.
fn moved(common: &Path, rf: &str, ahead: &str, took: Option<f64>) -> (Option<f64>, usize) {
    let waits = git(common, &["rev-list", &format!("{rf}..{ahead}")]).unwrap_or_default();
    let waits: HashSet<&str> = waits.lines().collect();
    let took = took.or_else(|| moves(common, rf, 1).first().map(|(at, _)| *at));
    let came = arrived(common, ahead, &waits).unwrap_or(f64::MIN);
    (took.map(|at| at.max(came)), waits.len())
}

// When promotion last moved `develop` by `lines` of the lane's log (seconds). `develop`'s reflog does not tell: a filing of files under
// `specs/` alone goes onto `develop` too, at any hour, while promotion stands still.
fn promoted(lines: &[serde_json::Value]) -> Option<f64> {
    let last = lines
        .iter()
        .rfind(|l| l["event"] == "moved" && l["tier"] == TIER)?;
    karo_os::iso::parse(last["utc"].as_str()?)
}

// The branches under `common`, whose lane's log holds `lines`: `develop`, fed by `staging`, and `origin/main`, fed by `develop`. The
// second is none while the switch `validation` is off, since main then stands still by design.
// NAMES MAIN: says where main itself stands
#[must_use]
pub fn branches(common: &Path, lines: &[serde_json::Value]) -> (Option<Branch>, Option<Branch>) {
    // a hold that stopped promotion on purpose starts the clock again where it ends
    let took = promoted(lines).map(|at| at.max(rested(common).unwrap_or(at)));
    let (at, behind) = moved(common, "refs/heads/develop", "refs/heads/staging", took);
    let develop = Branch {
        kind: DEVELOP,
        name: "develop",
        over: "staging",
        moved: at,
        behind,
    };
    let main = (!karo_lane::validation::off(common)).then(|| {
        let (at, behind) = moved(
            common,
            "refs/remotes/origin/main",
            "refs/heads/develop",
            None,
        );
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

// The events of the lane's log that the progress checks read (`super::running`, `super::median`, [`promoted`]), as its lines quote them.
const READ: [&str; 6] = [
    "\"snapshot\"",
    "\"run\"",
    "\"batch\"",
    "\"landed\"",
    "\"fixup\"",
    "\"moved\"",
];

// The lines of the lane's log that name its runs' starts and ends and `develop`'s moves.
#[must_use]
pub fn lines(common: &Path) -> Vec<serde_json::Value> {
    crate::log::holding(&crate::log::path(common), &READ)
}

// What the progress checks read under `common`, the processes under `proc`, `pool` the tokens' default count.
#[must_use]
pub fn read(common: &Path, proc: &Path, pool: usize) -> Seen {
    let lines = lines(common);
    let (develop, main) = branches(common, &lines);
    Seen {
        lines,
        develop,
        main,
        mends: karo_lane::owed_due::mend::open_lines(common),
        takers: takers(proc),
        pool,
    }
}

// The build slots' logs, older first (`slot/mark.rs` of the `rustc` crate), and the variable that names their directory.
const HOLDS: [&str; 2] = ["holds.1.jsonl", "holds.jsonl"];
const SLOT_DIR: &str = "KARO_BUILD_SLOT_DIR";

// How many crates the build slots' log shows built in `tier`'s tree under `common` since `since` (epoch seconds), each counted
// once, from the `Hold` rows that name that tree. None where there is no such log.
#[must_use]
pub fn built(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    tier: &Tier,
    since: f64,
) -> Option<usize> {
    let home = || Some(Path::new(&env("HOME")?).join(".cache/karo-build-slots"));
    let dir = env(SLOT_DIR).map(PathBuf::from).or_else(home)?;
    let tree = karo_text::layout::Layout::from_common(common).role_tree(tier.tree);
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
