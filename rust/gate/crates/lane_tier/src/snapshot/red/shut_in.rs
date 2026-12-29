// PROMOTION SHUT IN BY ITS OWN TOOL, told at once. The checks are run by `develop`'s build of the tools, and `develop` takes nothing red, so a
// mend of the tool that judges waits on `staging` behind the very red it mends: the next snapshot holds it and is judged by the old one again.
// `make develop-fix` alone ends that. On 2026-12-28 check-4460 and check-4462 were red by one list, its mend on
// `staging` between them, and nothing said it.
//
// Two reds are told, in one `owed` line each snapshot, before anything is run for the red:
//
// - one of a check that failed no test, no build and on nobody's verdict, in a snapshot that changes the program that judged ([`judge`]). So
//   were check-4134 and check-4310: `develop`'s build looked for a file where the snapshot no longer had it;
// - one in a unit that the last snapshot asked of it was red in too, with no change put out for it since and no repair of `develop`'s open, nor a change in the
//   snapshot that a search stopped on and could not put out, of which the session was told (`stuck.rs`). A snapshot whose run ended
//   before some of its checks says nothing of a unit it does not name, and is looked past.
//
// The units are kept on a `red-units` line of each red snapshot. The line names the commits that may be the mend: of the snapshot's own
// changes those that touch the tool or a red crate, and that the earlier red snapshot lacked. Its command tests the crates that the newest of
// them changes, and leaves out by `SKIP_CHECK=` the check whose own program that one mends: `develop`'s build of it would refuse the mend too.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.standing_red_told_with_fix

use std::collections::BTreeSet;

use karo_lane::lane_log::write;
use serde_json::{json, Value};

use super::{ejectable, files_of, line, short, stands, Red, Snap, Tier, DEVELOP_RED, RED};
use crate::log;
use crate::snapshot::review::strings;

const EVENT: &str = "red-units";

// The crates of the program that runs and judges the crates' tests.
const TESTS: [&str; 3] = [
    "rust/gate/crates/rustc",
    "rust/gate/crates/rustc_base",
    "rust/gate/programs/rust",
];

// The check of the builders' steps, the crate that judges it, and what it says of a red that is somebody's verdict (`builder_steps.rs`): no
// mend of the program ends that one.
const STEPS: &str = "builder-steps";
const STEPS_JUDGE: [&str; 1] = ["rust/gate/crates/checks"];
const VERDICT: &str = "that stop promotion. First ask";

// How many commits the line names.
// PROCESS: NONE - how much a line prints
const NAMED: usize = 4;

// Whether `file` is of the directory `dir`.
fn under(file: &str, dir: &str) -> bool {
    file.strip_prefix(dir).is_some_and(|r| r.starts_with('/'))
}

// The crate's directory a unit or a path names: what stands before its step, its `src` or its `tests`.
fn crate_of(of: &str) -> Option<&str> {
    let path = of.split(' ').next()?;
    let ends = ["/src/", "/tests/", "/Cargo.toml"];
    let end = ends.iter().filter_map(|e| path.find(e)).min();
    let dir = &path[..end.unwrap_or(path.len())];
    dir.starts_with("rust/").then_some(dir)
}

// Whether a run's `output` shows a test that failed or a crate that did not build.
fn failed_code(output: &str) -> bool {
    ["test result: FAILED", "could not compile"]
        .iter()
        .any(|m| output.contains(m))
}

// The crates of the program that judges `check`, of those whose red may be the program's own fault. The others (`taken-ids`, `reverts-develop`,
// a hook suite) read git alone or run tests of their own.
fn judge(check: &str) -> &'static [&'static str] {
    match check.split(' ').next() {
        Some("rust-changed" | "rust-test") => &TESTS,
        Some(STEPS) => &STEPS_JUDGE,
        _ => &[],
    }
}

// Whether the red of `check` in a run's `output` may be the fault of the program that judged: no code failed, and nobody's verdict is what it says.
fn doubtful(check: &str, output: &str) -> bool {
    let sound = if check == STEPS {
        output.contains(VERDICT)
    } else {
        failed_code(output)
    };
    !sound && !judge(check).is_empty()
}

// The snapshot before `id` that was asked one of `units` and was red in it: its own `red-units` line; none where the last one asked was not.
fn before<'a>(own: &'a [Value], id: &str, units: &[String]) -> Option<&'a Value> {
    let runs = own
        .iter()
        .rev()
        .filter(|l| l["event"] == "run" && l["prefix"].is_null() && l["id"] != id);
    for run in runs {
        let red = own
            .iter()
            .rfind(|l| l["event"] == EVENT && l["id"] == run["id"]);
        let shares = |l: &&Value| strings(&l["units"]).iter().any(|u| units.contains(u));
        if let Some(same) = red.filter(shares) {
            // a change put out for it answered that red: this one is another
            let out = |l: &Value| l["event"] == "eject" && l["batch"] == run["id"];
            return (!own.iter().any(out)).then_some(same);
        }
        // one cut short did not ask them
        if strings(&run["unrun"]).is_empty() {
            return None;
        }
    }
    None
}

// Whether `chain` holds a change that a search stopped on and could not put out: the session was told of that red, and the arbiter asked.
fn stuck(own: &[Value], chain: &[String]) -> bool {
    let named = |l: &Value| chain.iter().any(|c| l["stuck"] == c.as_str());
    own.iter().any(|l| l["event"] == "owed" && named(l))
}

// The commits of the snapshot that may mend its red, newest first: those that touch `dirs`, but for what the snapshot `had` held.
fn mends(snap: &Snap, lane: &[Value], dirs: &BTreeSet<&str>, had: &[String]) -> Vec<String> {
    let touches = |c: &&String| {
        let files = files_of(snap.tree, c);
        files.iter().any(|f| dirs.iter().any(|d| under(f, d)))
    };
    let new = snap.chain.iter().rev().filter(|c| !had.contains(c));
    new.filter(|c| ejectable(snap.tree, c, lane))
        .filter(touches)
        .take(NAMED)
        .cloned()
        .collect()
}

// Tells the session of the red `reds` of `snap`, its run's `output`, where no later snapshot mends it (the module's doc).
//
// # Errors
//
// A line that could not be written.
pub(super) fn said(t: &Tier, snap: &Snap, reds: &[Red], output: &str) -> Result<(), String> {
    let lane = log::read(t.common);
    let mut units: Vec<String> = reds.iter().map(|r| r.unit.clone()).collect();
    if units.is_empty() {
        units = snap.red.to_vec();
    }
    let kept = json!({"id": snap.id, "snapshot": snap.s, "units": units, "changes": snap.chain});
    line(t.common, EVENT, &kept)?;
    let doubted: Vec<&String> = snap.red.iter().filter(|c| doubtful(c, output)).collect();
    let earlier = before(&lane, snap.id, &units);
    let owned = || stands::on(t.common, snap.tree, snap.s, DEVELOP_RED, &units).is_some();
    let (why, mends, batches) = match earlier {
        Some(l) => {
            if owned() || stuck(&lane, &snap.chain) {
                return Ok(());
            }
            let first = l["id"].as_str().unwrap_or_default();
            let mut dirs: BTreeSet<&str> = units.iter().filter_map(|u| crate_of(u)).collect();
            dirs.extend(snap.red.iter().flat_map(|c| judge(c)));
            let new = mends(snap, &lane, &dirs, &strings(&l["changes"]));
            let why =
                format!("{first} was red there too, so what stands on staging has not ended it");
            (why, new, format!("{first} {}", snap.id))
        }
        None => {
            let dirs = doubted.iter().flat_map(|c| judge(c)).copied().collect();
            let own = mends(snap, &lane, &dirs, &[]);
            if own.is_empty() {
                return Ok(());
            }
            let why = "no test failed, and the snapshot changes the tool that judged it, of which develop's build ran".to_owned();
            (why, own, snap.id.to_owned())
        }
    };
    let named: Vec<String> = mends.iter().map(|c| short(c)).collect();
    let (which, fix) = match named.first() {
        Some(c) => (format!("may be mended by {}", named.join(", ")), c.as_str()),
        None => (
            "holds no mend yet: find the cause and hand its fix in".to_owned(),
            "<the fix's commit on staging>",
        ),
    };
    let files = mends
        .first()
        .map(|c| files_of(snap.tree, c))
        .unwrap_or_default();
    let crates: BTreeSet<&str> = files.iter().filter_map(|f| crate_of(f)).collect();
    let covers = if crates.is_empty() {
        "<the crates whose tests cover the fix>".to_owned()
    } else {
        crates.into_iter().collect::<Vec<_>>().join(" ")
    };
    let of_judge = |c: &str| files.iter().any(|f| judge(c).iter().any(|d| under(f, d)));
    let skip = doubted.iter().find(|c| of_judge(c));
    let skip = skip.map_or(String::new(), |c| format!(" SKIP_CHECK={c}"));
    let text = format!(
        "lane: promotion's {} ({}) is red in {}: {why}. A mend on staging does not end it by itself, for develop takes nothing red and develop's tools judge. The snapshot {which}. Read {}, and once the mend is on staging: make develop-fix C={fix} CRATE=\"{covers}\" BATCH=\"{batches}\"{skip} REASON=\"<the cause>\"",
        snap.id,
        short(snap.s),
        units.join(", "),
        snap.attempt.display()
    );
    let owed = json!({"id": snap.id, "snapshot": snap.s, "why": RED, "shut_in": true, "mends": mends, "line": text});
    line(t.common, "owed", &owed)
}

#[cfg(test)]
mod tests;
