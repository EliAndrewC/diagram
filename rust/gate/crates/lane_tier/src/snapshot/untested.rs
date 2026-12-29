// A promotion whose Rust tests were not run. The tier's tree compiles no tool, so a command that `develop`'s kept copy does not know is
// left to validation there and is no red ([`LEFT`]). Where that command is `rust test` itself, `develop` moves to a batch no test read,
// and a next batch that tests only what changed since `develop` would never read it either.
//
// So a check whose output names that command left carries it on its entry of the `run` line ([`UNTESTED`]). When `develop` moves over
// such a run, one `owed` line names the batch, the command and the commit `develop` stood at ([`owe`]). The batches after it test from
// that commit, not from `develop` ([`words`]), until `develop` moves over a run that did test ([`since`]). No batch is held and no tool
// is compiled. The commit is read from the lane's log each time, so a runner started again finds it.
//
// A snapshot reads its commit once (`Snap::since`), and its prefixes and its red checks run again test from there.
// One that tested from a nearer commit would miss a red in an earlier batch's crate, and the search would charge a later change with it.

use std::collections::HashMap;
use std::path::Path;

use karo_gate_land_base::branches::short;
use serde_json::{json, Value};

use super::{line, lines, Tier};

// What a tool's launcher says in the tier's tree of a command that `develop`'s kept copy does not know (`tools_left`,
// `scripts/hooks/lib/tool-source.sh`), before the command in single quotes.
pub(super) const LEFT: &str = ": not run in promotion: ";

// The key of a check's entry that names its `rust test` command left, and the `why` of the `owed` line.
pub(super) const UNTESTED: &str = "untested";

// The check that tests what changed since a revision, and the make variable that names another one.
const OWN: &str = "rust-changed";
const FROM: &str = "RUST_OWN=";

// The `rust test` command that a check's `output` says was left, if any.
pub(super) fn command(output: &str) -> Option<&str> {
    output.lines().find_map(|l| {
        let quoted = l.split_once(LEFT)?.1.strip_prefix('\'')?;
        let said = quoted.split_once('\'')?.0;
        said.starts_with("rust test").then_some(said)
    })
}

// `target` as a run of a snapshot asks it: `rust-changed` from the commit `since` where there is one, any other as it stands.
pub(super) fn words(target: &str, since: Option<&str>) -> String {
    match since {
        Some(from) if target == OWN => format!("{target} {FROM}{from}"),
        _ => target.to_owned(),
    }
}

// The entries of a `run` line's checks.
fn checks(run: &Value) -> impl Iterator<Item = &Value> {
    run["checks"].as_array().into_iter().flatten()
}

// The command left on one of `run`'s checks.
fn left(run: &Value) -> Option<&str> {
    checks(run).find_map(|c| c[UNTESTED].as_str())
}

// Whether `run` tested the Rust crates: `rust-changed`, or the whole `rust-test`, with nothing of it left.
fn tested(run: &Value) -> bool {
    checks(run).any(|c| {
        let target = c["target"].as_str().unwrap_or_default();
        (target == "rust-test" || target.split_whitespace().next() == Some(OWN))
            && c[UNTESTED].is_null()
    })
}

// PROCESS: HOOK_AND_GUARD_BRANCH.left_tests_run_next
// The commit the next tests are owed from, by the tier's lines `own`: where `develop` stood before the first move over an untested run
// since its last move over a tested one. A bisection's move is over the run of its prefix, and is untested too where the whole
// snapshot's was; one over a run that asked no Rust check settles nothing.
//
// The log is read once, each snapshot's runs kept by its id: read again from its top for each move, its 25,844 lines and 3,828 moves
// took 26 s a batch, and more with every batch (S2046).
pub(super) fn since(own: &[Value]) -> Option<String> {
    let mut from = None;
    let mut ran: HashMap<Option<&str>, Vec<&Value>> = HashMap::new();
    for l in own {
        if l["event"] == "run" {
            ran.entry(l["id"].as_str()).or_default().push(l);
        } else if l["event"] == "moved" {
            // the runs of its snapshot among the lines before it
            let runs = ran.get(&l["id"].as_str()).map_or(&[][..], Vec::as_slice);
            if runs.iter().any(|r| left(r).is_some()) {
                from = from.or_else(|| l["from"].as_str().map(str::to_owned));
            } else if over(runs, l).is_some_and(tested) {
                from = None;
            }
        }
    }
    from
}

// The run that the move `moved` rests on, among its snapshot's `runs` before it: the snapshot's own, or its prefix's.
fn over<'a>(runs: &[&'a Value], moved: &Value) -> Option<&'a Value> {
    runs.iter().rfind(|r| r["k"] == moved["prefix"]).copied()
}

// The command left in a run of the snapshot `id`, its own or a prefix's.
fn untested<'a>(own: &'a [Value], id: &str) -> Option<&'a str> {
    let runs = own.iter().filter(|l| l["event"] == "run" && l["id"] == id);
    runs.filter_map(left).last()
}

// The `owed` line of `develop`'s move to `to` over the snapshot `id`, written where its Rust tests were left.
//
// # Errors
//
// The line that could not be written.
pub(super) fn owe(t: &Tier, id: &str, to: &str) -> Result<(), String> {
    let own = lines(t.common);
    let Some(command) = untested(&own, id) else {
        return Ok(());
    };
    let from = since(&own).unwrap_or_default();
    let said = format!(
        "lane: promotion's batch {id} moved develop to {} with its Rust tests not run: develop's kept tool does not know '{command}', and promotion compiles none - nothing is held, and the next batch tests everything since {} with its own changes; where its line says this again, see why develop's tools were not built: make lane",
        short(to),
        short(&from)
    );
    line(
        t.common,
        "owed",
        &json!({"id": id, "why": UNTESTED, "command": command, "since": from, "line": said}),
    )
}

// The part of the file `attempt` past its first `before` bytes: what one check wrote there.
pub(super) fn output(attempt: &Path, before: usize) -> String {
    let text = std::fs::read(attempt).unwrap_or_default();
    String::from_utf8_lossy(text.get(before..).unwrap_or_default()).into_owned()
}
