// The runner's tool build: the launcher run to build the `l7r-gate` of the lane's tree ([`build`]), a failed build's words kept
// ([`keep`]), the commit that a build's id names ([`built_from`]), the runner's build compared with its tree's ([`tool_moved`], and with
// no wait for a build [`tool_moved_ahead`]), the
// id of a build that is the running program taken as the runner's own ([`own_id`]), and what `make lane` says of it ([`built_line`]).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use crate::left::same;
use crate::locks::{holder, LAUNCHER};
use crate::{ask, log};

// Where a failed build of the lane tree's tool leaves its words, in the lane's directory ([`keep`]): the runner's own streams are
// `/dev/null`, so its refusal names this file.
pub const BUILD_LOG: &str = "tool-build.log";

// Set on the runner's spawn, on its `exec` and on its build's query ([`build`]), so that the launcher of the lane's tree runs
// develop's tools where the clone's `hand-in-base` is `staged`, and the tree's own build where it is not
// (`scripts/hooks/lib/tool-source.sh`). A query waits for that build and names it, except promotion's ([`AHEAD`]). The runner takes the variable out of its own
// environment at once (`work_cli`, `check::work_cli`), because the batch's `make`s judge the batch by its tree's own build.
pub const TOOLS: &str = "L7R_GATE_TOOLS";

// Set beside [`TOOLS`] on promotion's query ([`build_ahead`]): the launcher starts the refresh of develop's tools, or finds it running,
// and names the kept build that stands at once, with a second line, [`OWED`], while develop's own is still to come. With no kept build to
// name it waits. The GM, 2026-12-24: "there's no reason to have promotion wait on the tooling builds"; it had stood 21.8 minutes in the
// 24 hours before, 20.6 of them with a hand-in waiting on staging.
pub const AHEAD: &str = "L7R_GATE_TOOLS_AHEAD";

// The second line of an answer to [`AHEAD`] whose build is not develop's tip's: that one is still owed, and is asked for again.
const OWED: &str = "owed";

// Runs the launcher `exe` as `L7R_GATE_PRINT_FRESH=1 <exe>` and waits for it: it builds its tree's `l7r-gate` where stale and
// prints the binary's path or, where the runners take develop's tools ([`TOOLS`]), waits for that build and prints its path. A
// start that fails for a passing reason, such as a full process table, is made again (`l7r_base::spawn`): read as a failed build,
// it would stop the lane's runner, and leave the correctness tier's on its old build until the commit it follows moved again.
pub fn build(exe: &Path) -> std::io::Result<std::process::Output> {
    asked(exe, false)
}

// [`build`] for promotion, which waits for no refresh of develop's tools ([`AHEAD`]).
fn build_ahead(exe: &Path) -> std::io::Result<std::process::Output> {
    asked(exe, true)
}

fn asked(exe: &Path, ahead: bool) -> std::io::Result<std::process::Output> {
    let mut c = std::process::Command::new(exe);
    c.env("L7R_GATE_PRINT_FRESH", "1")
        .env_remove("L7R_GATE_STALE_OK")
        .env_remove("L7R_GATE_NO_BUILD");
    ask::no_caller_words(&mut c);
    // the tools' build, not the tree's; set after the strip
    c.env(TOOLS, "1");
    if ahead {
        c.env(AHEAD, "1");
    }
    l7r_base::spawn::output(&mut c)
}

// The build before the spawn. Where `exe` is the launcher ([`LAUNCHER`], as the runner's `runner_exe` chose it), it is run first,
// in the foreground, so that the launcher then spawned finds its binary fresh and `exec`s at once. It runs in the spawn's
// environment ([`ask::STRIPPED`] removed), without `L7R_GATE_STALE_OK` and `L7R_GATE_NO_BUILD`, each of which would make it build
// nothing.
//
// Left to the spawned launcher, the build would outlast the start. Every reset of the lane's tree that moves its sources makes the
// binary stale, and a build can take more than a minute, while the start waits a few seconds (`START_WAIT_S`) and then says that
// the runner holds no lock. Waiting on the detached child instead would hide a failed build, since its streams are `/dev/null`;
// here cargo's words reach the caller.
//
// Any other `exe` (the caller's binary) builds nothing. `Err` is the reply's stderr.
pub fn prebuild(exe: &Path) -> Result<(), String> {
    prebuilt(exe, build)
}

// [`prebuild`] for promotion's start, which waits for no refresh of develop's tools ([`AHEAD`]): the runner starts on the kept build
// that stands and takes the new one before a later batch.
//
// # Errors
//
// [`prebuild`]'s.
pub fn prebuild_ahead(exe: &Path) -> Result<(), String> {
    prebuilt(exe, build_ahead)
}

// How the launcher is asked for the tool: [`build`] or [`build_ahead`].
type Build = fn(&Path) -> std::io::Result<std::process::Output>;

fn prebuilt(exe: &Path, build: Build) -> Result<(), String> {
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

// The file this process runs, by the kernel's link: it opens even once the path it was started from is gone.
const RUNNING: &str = "/proc/self/exe";

// The ids this process took as its own since it started, by the id it was handed: see [`own_id`].
static TAKEN: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());

// The id of the build this process is, `handed` the one its launcher gave it: the last id [`tool_moved`] found beside a build whose
// program is the very one running, else `handed`. Nearly every move of `develop` is of documents, and lays a build that differs from
// the last in its commit alone; a runner that replaced itself for each threw away the step it was in, five times in the 18
// minutes to 17:18Z on 2026-12-24.
#[must_use]
pub fn own_id(handed: &str) -> String {
    let handed = handed.trim();
    let taken = TAKEN.lock().unwrap_or_else(PoisonError::into_inner);
    taken
        .get(handed)
        .map_or_else(|| handed.to_owned(), Clone::clone)
}

// Whether the files `a` and `b` hold the same program: one inode, else one size and the same bytes. A file that cannot be read is
// not the same.
fn same_program(a: &Path, b: &Path) -> bool {
    use std::os::unix::fs::MetadataExt as _;
    let (Ok(x), Ok(y)) = (std::fs::metadata(a), std::fs::metadata(b)) else {
        return false;
    };
    (x.dev(), x.ino()) == (y.dev(), y.ino())
        || (x.len() == y.len() && same_bytes(a, b).unwrap_or(false))
}

// Whether two files of one size hold the same bytes, read a piece at a time: a build is 75 MB.
fn same_bytes(a: &Path, b: &Path) -> std::io::Result<bool> {
    use std::io::Read as _;
    let (mut a, mut b) = (std::fs::File::open(a)?, std::fs::File::open(b)?);
    let (mut x, mut y) = (vec![0; 1 << 16], vec![0; 1 << 16]);
    loop {
        let n = a.read(&mut x)?;
        if n == 0 {
            return Ok(true);
        }
        b.read_exact(&mut y[..n])?;
        if x[..n] != y[..n] {
            return Ok(false);
        }
    }
}

// The runner's build against its tree's. `tree`'s launcher is run to build the tree's tool where stale, and waited for. The id it
// wrote beside the binary (`<binary>.build.json`: the commit and the uncommitted sources it was built from) is compared with `own`,
// the id the launcher handed this runner (`L7R_GATE_BUILD`), or the one it took since ([`own_id`]). `Some` where they differ and the
// program does too ([`same_program`], the file this process runs against the tree's). Where the program is the same, the runner takes
// the new id as its own and goes on. Without this, a runner whose tree was reset under
// it would go on serving batches by the rules of its old build until someone restarted it.
//
// `None`, with nothing built, for a runner handed no id (a test's, or a binary no launcher started: there is nothing to compare,
// and a runner started again would be handed none either) or a tree with no launcher. `None` too where the launcher wrote no id.
//
// # Errors
//
// The build failed. The runner then serves no batch, because its own build is older than its tree's, and the error names the file
// that keeps the build's words ([`BUILD_LOG`]).
pub fn tool_moved(common: &Path, tree: &Path, own: Option<&str>) -> Result<Option<Moved>, String> {
    compared(common, tree, own, build).map(|(moved, _)| moved)
}

// [`tool_moved`]'s comparison with the build that `build` names, and whether develop's own is still owed ([`OWED`]).
fn compared(
    common: &Path,
    tree: &Path,
    own: Option<&str>,
    build: Build,
) -> Result<(Option<Moved>, bool), String> {
    let launcher = tree.join("scripts/gates").join(LAUNCHER);
    let own = own.map(str::trim).filter(|o| !o.is_empty());
    let (Some(own), true) = (own, launcher.is_file()) else {
        return Ok((None, false));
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
    let said = String::from_utf8_lossy(&out.stdout);
    let mut said = said.lines().map(str::trim);
    let bin = said.next().unwrap_or_default().to_owned();
    let owed = said.next() == Some(OWED);
    let Ok(theirs) = std::fs::read_to_string(format!("{bin}.build.json")) else {
        return Ok((None, owed));
    };
    let now = own_id(own);
    if theirs.trim() == now {
        return Ok((None, owed));
    }
    if same_program(Path::new(RUNNING), Path::new(&bin)) {
        let mut taken = TAKEN.lock().unwrap_or_else(PoisonError::into_inner);
        taken.insert(own.to_owned(), theirs.trim().to_owned());
        return Ok((None, owed));
    }
    let at = |stamp: &str| built_from(stamp).chars().take(10).collect::<String>();
    let why = format!(
        "the lane's tree's tool moved under this runner (its build is of {}, the tree's tool now of {}): the runner goes on as the tree's, the same pid (461 T153)",
        at(&now),
        at(&theirs)
    );
    Ok((Some(Moved { launcher, why }), owed))
}

// [`tool_moved`], said on the lane's log: a `rebuild` line as the build starts and a `rebuilt` line as it ends, with its `seconds`,
// whether the tool `moved`, whether it built (`ok`) and the commit of the runner's build after it (`built`, [`own_id`]). Each has
// this runner's `pid` and, for the correctness tier's runner, its `tier`. A runner can wait minutes on that build, and without the
// lines the status line (`segment`'s `rebuild`) would show work waiting and nothing running.
//
// Where the ask builds nothing (no id handed down, or no launcher) neither line is written. A line that cannot be written stops
// nothing, since only the status line reads them.
pub fn tool_moved_said(
    common: &Path,
    tree: &Path,
    own: Option<&str>,
    tier: Option<&str>,
) -> Result<Option<Moved>, String> {
    if !asks(tree, own) {
        return tool_moved(common, tree, own);
    }
    line(common, tier, "rebuild", &serde_json::json!({}));
    let t0 = std::time::Instant::now();
    let moved = tool_moved(common, tree, own);
    rebuilt(common, tier, own, t0, &moved);
    moved
}

// [`tool_moved`] for promotion, with no wait for a refresh of develop's tools ([`AHEAD`]): the runner's build compared with the kept one
// that stands, and whether develop's own is still owed. While it is, the answer settles nothing: the runner goes on, and asks again
// before its next batch. A refresh that was cut short is started again by that ask; one that failed is owed no more until `develop` moves.
//
// No `rebuild` line is written, since the runner stands still for nothing and the status line shows its batch. The `rebuilt` line is
// written once the ask is settled, or where the runner is to replace itself.
//
// # Errors
//
// [`tool_moved`]'s.
pub fn tool_moved_ahead(
    common: &Path,
    tree: &Path,
    own: Option<&str>,
    tier: &str,
) -> Result<(Option<Moved>, bool), String> {
    let t0 = std::time::Instant::now();
    let (moved, owed) = match compared(common, tree, own, build_ahead) {
        Ok((moved, owed)) => (Ok(moved), owed),
        Err(e) => (Err(e), false),
    };
    if asks(tree, own) && (!owed || matches!(moved, Ok(Some(_)))) {
        rebuilt(common, Some(tier), own, t0, &moved);
    }
    moved.map(|m| (m, owed))
}

// Whether the launcher is asked at all: an id was handed down, and the tree has a launcher.
fn asks(tree: &Path, own: Option<&str>) -> bool {
    own.is_some_and(|o| !o.trim().is_empty()) && tree.join("scripts/gates").join(LAUNCHER).is_file()
}

// The `rebuilt` line of an ask begun at `t0` that ended as `moved`.
fn rebuilt(
    common: &Path,
    tier: Option<&str>,
    own: Option<&str>,
    t0: std::time::Instant,
    moved: &Result<Option<Moved>, String>,
) {
    let seconds = (t0.elapsed().as_secs_f64() * 10.0).round() / 10.0;
    line(
        common,
        tier,
        "rebuilt",
        &serde_json::json!({"seconds": seconds, "moved": matches!(moved, Ok(Some(_))), "ok": moved.is_ok(),
                            "built": built_from(&own_id(own.unwrap_or_default()))}),
    );
}

// One line of the lane's log: this runner's `pid`, its `tier` where it is promotion's, and `extra`.
fn line(common: &Path, tier: Option<&str>, event: &str, extra: &serde_json::Value) {
    let mut v = serde_json::json!({});
    if let Some(t) = tier {
        v["tier"] = t.into();
    }
    v["pid"] = std::process::id().into();
    for (k, x) in extra.as_object().into_iter().flatten() {
        v[k] = x.clone();
    }
    let _ = log::append(common, &l7r_gate_core::record::repo::utc_now(), event, &v);
}

// The tree whose launcher starts a runner and is asked for the runner's tool: the coordinator's where the tools come from
// `develop`, since that tree takes every move of `develop`, else the lane's.
//
// Never the lane's at the `staged` base. Validation alone moves that tree, and validation can be off: one that stood three days
// back went on starting a tool builder that `develop` had taken out, 160 binaries in 11 hours. The coordinator's uncommitted work
// reaches no runner there, because the launcher then runs `develop`'s build ([`TOOLS`]).
#[must_use]
pub fn launcher_tree(common: &Path) -> Option<PathBuf> {
    if l7r_lane_facts::knobs::hand_in_base(common) == Ok(l7r_base::builder_pool::Base::Staged) {
        return Some(l7r_base::layout::Layout::from_common(common).coordinator());
    }
    l7r_base::builder_pool::read_all(common)
        .into_iter()
        .find(l7r_base::builder_pool::Tree::lane)
        .map(|t| t.tree)
}

// The ref that the runners' tools follow, as a name and a rev: `develop` where the clone's `hand-in-base` is `staged`, else
// `origin/main`.
#[must_use]
pub fn tools_ref(common: &Path) -> (&'static str, &'static str) {
    if l7r_lane_facts::knobs::hand_in_base(common) == Ok(l7r_base::builder_pool::Base::Staged) {
        ("develop", "refs/heads/develop")
    } else {
        ("origin/main", "origin/main")
    }
}

// What `make lane` says of the running runner's build: the commit its tool was built from (the `built` of the last `start` or
// `rebuilt` line of the pid that holds the lock) beside `tip`, the commit of the ref `name` that the tools follow ([`tools_ref`]),
// where the two differ. Where that ref's move changed the tool the runner serves, the runner starts again on it before its next
// batch ([`tool_moved`]). Empty with no runner, no `tip`, a `start` line that has no `built`, or the two the same.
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
        .filter(|l| (l["event"] == "start" || l["event"] == "rebuilt") && l["pid"] == pid)
        .find_map(|l| l["built"].as_str().filter(|b| !b.is_empty()));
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
