// THE RUNNER'S TOOL BUILD (461 T51, T153; split from `runner.rs` at the file-scale bar, no behavior changed): the launcher run to
// build the lane's tree's `l7r-gate` ([`build`]), a failed build's words kept ([`keep`]), the commit a build's id names
// ([`built_from`]), the runner's build compared with its tree's ([`tool_moved`]) and `make lane`'s line of it ([`built_line`]).

use std::path::{Path, PathBuf};

use crate::left::same;
use crate::locks::{holder, LAUNCHER};
use crate::{ask, log};

// Where a failed build of the lane tree's tool leaves its words, in the lane's directory ([`keep`]): the runner's own streams are
// `/dev/null`, so its refusal names this file.
pub const BUILD_LOG: &str = "tool-build.log";

// THE TOOLS FROM DEVELOP (464 T62; `scripts/hooks/lib/tool-source.sh`): set on the runner's spawn, its `exec` and its build's query
// ([`built::build`]), so the launcher of the lane's tree runs - and, querying, waits for and names - develop's tools build where the
// clone's record reads `hand-in-base` `staged`, and the tree's own build where it does not. Taken out of the runner's own environment
// at once ([`work_cli`], `check::work_cli`): the batch's `make`s judge the batch by its tree's own build.
pub const TOOLS: &str = "L7R_GATE_TOOLS";

// The launcher `exe` run as `L7R_GATE_PRINT_FRESH=1 <exe>` and waited for ([`prebuild`]'s doc): it builds its tree's `l7r-gate`
// where stale and prints the binary's path - or, with the tools from develop on (464 T62, [`TOOLS`]), waits for develop's
// tools build and prints that. Its start is made again where it failed for a passing reason (`l7r_shared::spawn`, 468 T138): an
// EAGAIN at a full process table read as a failed build marked the tree's HEAD asked, and the runner stayed on its old build until
// the HEAD moved again - the flake of `moved::tests::under_the_staged_tiers_the_ask_follows_develop_not_the_lane_tree`.
pub fn build(exe: &Path) -> std::io::Result<std::process::Output> {
    let mut c = std::process::Command::new(exe);
    c.env("L7R_GATE_PRINT_FRESH", "1")
        .env_remove("L7R_GATE_STALE_OK")
        .env_remove("L7R_GATE_NO_BUILD");
    for k in ask::STRIPPED {
        c.env_remove(k);
    }
    // the tools' build, not the tree's (464 T62, `TOOLS`), set after the strip
    c.env(TOOLS, "1");
    l7r_shared::spawn::output(&mut c)
}

// THE BUILD BEFORE THE SPAWN (461 T51): where `exe` is the launcher ([`LAUNCHER`], the runner's `runner_exe`'s choice), it is run first as
// `L7R_GATE_PRINT_FRESH=1 <exe>`, in the foreground, with the spawn's environment ([`ask::STRIPPED`] removed) and neither
// `L7R_GATE_STALE_OK` nor `L7R_GATE_NO_BUILD` (each would make it build nothing), so it builds the lane tree's `l7r-gate` where
// stale and the spawned launcher finds it fresh and `exec`s at once. Why: the launcher rebuilds that binary after every reset of
// the lane's tree that moved its sources - measured 2026-11-27 on a scratch clone with a copy of the lane tree's build cache, under a
// load of 27 to 46 on 22 cores: 2.2 s and 15.0 s across single landed commits, 112 s across a day's commits, 102 s for a tree
// whose every source was new (as a tree made again is) - while the start waited [`START_WAIT_S`] (5 s) from the spawn and then said
// "holds no lock" of a runner that came up after its build. Waiting on the detached child instead would hide a failed build, its
// standard streams `/dev/null`; here cargo's words reach the caller. Any other `exe` (the caller's binary) builds nothing. `Err` is
// the reply's stderr.
pub fn prebuild(exe: &Path) -> Result<(), String> {
    if exe.file_name().and_then(|n| n.to_str()) != Some(LAUNCHER) {
        return Ok(());
    }
    let out = build(exe).map_err(|e| format!("lane: {}: {e}\n", exe.display()))?;
    if out.status.success() {
        return Ok(());
    }
    Err(format!(
        "lane: the runner's program could not be built (exit {}), so no runner started - fix what it says and run make lane-start again (`L7R_GATE_PRINT_FRESH=1 {}` builds it alone):\n{}",
        out.status.code().unwrap_or(-1),
        exe.display(),
        String::from_utf8_lossy(&out.stderr)
    ))
}

// A failed build's `words` kept in [`BUILD_LOG`] of `common`'s lane directory: the file's path.
#[must_use]
pub fn keep(common: &Path, words: &str) -> PathBuf {
    let log = common.join(log::DIR).join(BUILD_LOG);
    let _ = std::fs::create_dir_all(common.join(log::DIR));
    let _ = std::fs::write(&log, words);
    log
}

// The commit a build's id names (`<binary>.build.json`, the launcher's `L7R_GATE_BUILD`): empty where it names none.
#[must_use]
pub fn built_from(stamp: &str) -> String {
    serde_json::from_str::<serde_json::Value>(stamp)
        .ok()
        .and_then(|v| v["commit"].as_str().map(str::to_owned))
        .unwrap_or_default()
}

// A runner whose tree's tool is no longer its own build: the tree's launcher, which it replaces itself with, and the `stop`
// line's why.
#[derive(Debug, PartialEq, Eq)]
pub struct Moved {
    pub launcher: PathBuf,
    pub why: String,
}

// THE RUNNER'S BUILD AGAINST ITS TREE'S (461 T153; the module's doc): `tree`'s launcher run to build the tree's tool where stale,
// WAITED for, and the id the launcher wrote beside the binary (`<binary>.build.json`: the commit and the uncommitted sources it
// was built from) compared with `own`, the id the launcher handed this runner (`L7R_GATE_BUILD`). `Some` where they differ. The
// ids, never the binary's inode or time: a reset that rebuilds the same code is the same build. WHY: 2026-11-28T19:28:09Z a start
// spawned the tool of a tree still at an open batch's carry, the runner's resume brought the tree to `origin/main` one second
// later (461 T101 landed 19:27Z), the launcher rebuilt the tool under it, and the runner formed and ran two batches (461-18,
// 462-18) on the rule before T101 until stopped and started by hand.
//
// `None`, nothing built, for a runner handed no id (a test's, a binary no launcher started: nothing to compare, and a runner
// started again would be handed none either) or a tree with no launcher; `None` too where the launcher wrote no id.
//
// # Errors
//
// The build failed: the runner serves no batch as the build before its tree's, and the error names the file its words are kept
// in ([`BUILD_LOG`]).
pub fn tool_moved(common: &Path, tree: &Path, own: Option<&str>) -> Result<Option<Moved>, String> {
    let launcher = tree.join("scripts/gates").join(LAUNCHER);
    let own = own.map(str::trim).filter(|o| !o.is_empty());
    let (Some(own), true) = (own, launcher.is_file()) else {
        return Ok(None);
    };
    let failed = |code: i32, words: &str| {
        format!(
            "lane: the lane's tree's tool did not build (exit {code}), so the runner serves no batch as the build before it - its words: {}; fix what they name, then make lane-start (461 T153)",
            keep(common, words).display()
        )
    };
    let out = match build(&launcher) {
        Ok(o) if o.status.success() => o,
        Ok(o) => {
            return Err(failed(
                o.status.code().unwrap_or(-1),
                &String::from_utf8_lossy(&o.stderr),
            ))
        }
        Err(e) => return Err(failed(-1, &format!("{}: {e}\n", launcher.display()))),
    };
    let bin = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    let Ok(theirs) = std::fs::read_to_string(format!("{bin}.build.json")) else {
        return Ok(None);
    };
    if theirs.trim() == own {
        return Ok(None);
    }
    let at = |stamp: &str| built_from(stamp).chars().take(10).collect::<String>();
    let why = format!(
        "the lane's tree's tool moved under this runner (its build is of {}, the tree's tool now of {}): the runner goes on as the tree's, the same pid (461 T153)",
        at(own),
        at(&theirs)
    );
    Ok(Some(Moved { launcher, why }))
}

// THE REBUILD SAID ON THE LANE'S LOG (470 T134): [`tool_moved`] between a `rebuild` line, as the build starts, and a `rebuilt`
// line, as it ends - its `seconds`, whether the tool `moved` and whether it built (`ok`) - each with this runner's `pid` and, for
// the correctness tier's runner, its `tier`. Where the ask builds nothing (no id handed, no launcher) neither is written. A line
// that cannot be written stops nothing: they are the status line's reading (`segment`'s `rebuild`), not the runner's state. WHY:
// on 2026-12-05 check-1249 moved develop at 20:23:55Z and the tier's runner waited on its tools' build until its restart at
// 20:28:33Z with no line of its own, so the status line read a bare `promotion: 5 waiting` and the GM asked why nothing ran.
pub fn tool_moved_said(
    common: &Path,
    tree: &Path,
    own: Option<&str>,
    tier: Option<&str>,
) -> Result<Option<Moved>, String> {
    let asks = own.is_some_and(|o| !o.trim().is_empty())
        && tree.join("scripts/gates").join(LAUNCHER).is_file();
    if !asks {
        return tool_moved(common, tree, own);
    }
    let said = |event: &str, extra: serde_json::Value| {
        let mut v = serde_json::json!({});
        if let Some(t) = tier {
            v["tier"] = t.into();
        }
        v["pid"] = std::process::id().into();
        for (k, x) in extra.as_object().into_iter().flatten() {
            v[k] = x.clone();
        }
        let _ = log::append(common, &l7r_gate_core::record::repo::utc_now(), event, &v);
    };
    said("rebuild", serde_json::json!({}));
    let t0 = std::time::Instant::now();
    let moved = tool_moved(common, tree, own);
    let seconds = (t0.elapsed().as_secs_f64() * 10.0).round() / 10.0;
    said(
        "rebuilt",
        serde_json::json!({"seconds": seconds, "moved": matches!(moved, Ok(Some(_))), "ok": moved.is_ok()}),
    );
    moved
}

// The ref the runners' tools follow (464 T62), as a name and a rev: `develop` under the staged tiers (the clone's record reads
// `hand-in-base` `staged`), `origin/main` otherwise.
#[must_use]
pub fn tools_ref(common: &Path) -> (&'static str, &'static str) {
    if l7r_shared::tiers::hand_in_base(common) == Ok(l7r_shared::builder_pool::Base::Staged) {
        ("develop", "refs/heads/develop")
    } else {
        ("origin/main", "origin/main")
    }
}

// `make lane`'s line of the running runner's build (461 T153): the commit its tool was built from (its `start` line's `built`,
// the last of the pid holding the lock) beside `tip`, the commit of `name` the tools follow - `origin/main`, or `develop` with the
// tools from develop on (464 T62) - where the two differ: where that moved the tool the runner serves, it starts again on it
// before its next batch ([`tool_moved`]). Empty with no runner, a `start` line with no `built`, or the two the same.
#[must_use]
pub fn built_line(
    common: &Path,
    lane: &[serde_json::Value],
    name: &str,
    tip: Option<&str>,
) -> String {
    let Some(pid) = holder(common) else {
        return String::new();
    };
    let built = lane
        .iter()
        .rev()
        .find(|l| l["event"] == "start" && l["pid"] == pid)
        .and_then(|l| l["built"].as_str());
    match (built, tip) {
        (Some(b), Some(m)) if !same(b, m) => format!(
            "lane: the runner (pid {pid}) is the build of {}; {name} is at {} - where the tool it serves moved with it, the runner starts again on that build before its next batch\n",
            b.get(..10).unwrap_or(b),
            m.get(..10).unwrap_or(m)
        ),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests;
