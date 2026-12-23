// The progress checks' live readers (501 T34, `super`): the lane's log, the branches' reflogs, the processes under `/proc` and a
// run's attempt log.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::{Branch, Seen, Taker, Tier, DEVELOP, MAIN, TOKENS_VAR};

// The names of the processes that take compiler tokens: `make`, `cargo` and `rustc` by name, the gate's programs by prefix.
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

// `git` in `common`, its trimmed output; none on a failure.
fn git(common: &Path, args: &[&str]) -> Option<String> {
    crate::git::git(common, args).map(|s| s.trim().to_owned())
}

// The last move of `rf` by its reflog (seconds), and the commits `ahead` stands over it.
fn moved(common: &Path, rf: &str, ahead: &str) -> (Option<f64>, usize) {
    let at = git(common, &["log", "-g", "-1", "--format=%ct", rf]).and_then(|s| s.parse().ok());
    let n = git(common, &["rev-list", "--count", &format!("{rf}..{ahead}")])
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    (at, n)
}

// The branches under `common`: `develop` under `staging`; `origin/main` under `develop`, none while the switch `validation` is
// off (489 T08: validation parked, main stands by design).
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

// What the progress checks read under `common`, the processes under `proc`.
#[must_use]
pub fn read(common: &Path, proc: &Path) -> Seen {
    let (develop, main) = branches(common);
    Seen {
        lines: crate::log::read(common).to_vec(),
        develop,
        main,
        takers: takers(proc),
    }
}

// The build slots' logs, older first (`rustc`'s `slot/mark.rs`), and the variable that names their directory.
const HOLDS: [&str; 2] = ["holds.1.jsonl", "holds.jsonl"];
const SLOT_DIR: &str = "L7R_BUILD_SLOT_DIR";

// The crates the build slots' log shows built in `tier`'s tree under `common` since `since` (epoch seconds), each once: its `Hold`
// rows naming that tree. None where no such log stands.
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
        // both stamps to the second: `2026-12-22T14:04:32`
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
