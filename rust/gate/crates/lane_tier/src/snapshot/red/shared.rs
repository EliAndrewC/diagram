// A red whose every failure `develop` has too (step 4). No change of the snapshot brought it and none can mend it by staying behind, so
// the snapshot is promoted. `develop`'s one repair is filed or joined first, as for any red of its own, and the queue holds `main` for it.
// The `moved` line names the failed checks as `reported`.
//
// Every failure is known where all of this holds; otherwise the red goes on as any other:
//
// - The run ended with no check left out, and no crate failed to build, which hides what else fails.
// - A quick check failed on `develop` with the same findings, by its `asked-develop` line (`early.rs`).
// - One other check failed at most, a run of the crates' tests. Its output is read whole, and each failed test fails on `develop` by name
//   and says the same there, but for what each run words anew (`lane_base/src/attribute/failed.rs`).
//
// Such a repair holds no snapshot ([`goes_on`]), as `develop`'s own red does where it is not the same in both (`tip.rs`, `stands`): the
// next batch is promoted with it, once what is its own is out.

use serde_json::Value;

use super::{develops, owe_develop, stands, Own, Probed, Shared, Snap, Tier};
use crate::attribute::failed::{failed, Failed, There};
use crate::attribute::{cases, Case, Red};
use crate::log;
use crate::snapshot::{green, review};
use crate::tier::DEVELOP_RED;

// The snapshot's failed quick checks that `develop` fails alike.
pub(super) fn quick(t: &Tier, snap: &Snap) -> Vec<String> {
    let lane = log::read(t.common);
    let alike = |c: &&String| {
        lane.iter().any(|l| {
            l["event"] == "asked-develop"
                && l["id"] == snap.id
                && l["check"] == c.as_str()
                && l["same"] == true
        })
    };
    snap.red.iter().filter(alike).cloned().collect()
}

// How `develop` answers each failed test of the snapshot's output `whole`; none where a crate did not build or the output is not read whole.
fn answers(whole: &str, reds: &[Red], probed: &Probed) -> Option<Vec<(Failed, There)>> {
    if reds.iter().any(|r| r.of_step("build")) {
        return None;
    }
    let develop: Vec<Failed> = probed
        .red
        .iter()
        .filter_map(|(_, said)| failed(said))
        .flatten()
        .collect();
    let tests = failed(whole)?;
    let told = tests.into_iter().map(|f| {
        let there = f.there(&develop);
        (f, there)
    });
    Some(told.collect())
}

// Whether every failure of the snapshot is `develop`'s too (the module's doc).
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.develop_red_promoted
pub(super) fn all(t: &Tier, snap: &Snap, reds: &[Red], probed: &Probed) -> bool {
    if !snap.unrun.is_empty() {
        return false;
    }
    match snap.red.len() - quick(t, snap).len() {
        0 => true,
        1 => {
            let whole = std::fs::read_to_string(snap.attempt).unwrap_or_default();
            answers(&whole, reds, probed).is_some_and(|a| a.iter().all(|(_, x)| *x == There::Same))
        }
        _ => false,
    }
}

// Whether a snapshot without its own failures would be promoted: a failed test it shares with `develop` says the same in both, and each of
// its own is in a file that is none of the `units` owed as `develop`'s, so that its change is searched for. One in a file `develop` is red in
// too is told from it by no unit, charges no change, and waits for the repair.
pub(super) fn same(whole: &str, reds: &[Red], probed: &Probed, units: &[String]) -> bool {
    let Some(answers) = answers(whole, reds, probed) else {
        return false;
    };
    let apart = |f: &Failed| {
        let read = cases(&f.said);
        !read.is_empty() && !read.iter().any(|c| units.iter().any(|u| is_file_of(u, c)))
    };
    answers.iter().any(|(_, there)| *there == There::Same)
        && answers.iter().all(|(f, there)| match there {
            There::Same => true,
            There::Else => false,
            There::Not => apart(f),
        })
}

// Whether `unit` is the file of the failing test `c`, not its crate.
fn is_file_of(unit: &str, c: &Case) -> bool {
    unit.ends_with(".rs test") && c.is_of(unit)
}

// The snapshot promoted with its red, `develop`'s repair owed first. Always false: there is nothing to run again.
//
// # Errors
//
// A line or entry that could not be written, a tree that could not be brought, or the promotion's own.
pub(super) fn promoted(
    t: &Tier,
    snap: &Snap,
    reds: &[Red],
    probed: &Probed,
) -> Result<bool, String> {
    let of_tests = develops(t, snap, reds, probed);
    let mut units = of_tests.map_or_else(Vec::new, |o| o.units);
    units.extend(quick(t, snap));
    // where no crate is red, `develop`'s answer on the quick checks (`early.rs`)
    let attempt = if probed.red.is_empty() {
        let asked = format!("{}-asked.log", snap.id);
        let at = snap.attempt.with_file_name(asked);
        at.to_string_lossy().into_owned()
    } else {
        probed.attempt.clone()
    };
    let own = Own {
        stands: stands::on(t.common, snap.tree, snap.s, DEVELOP_RED, &units),
        units,
        attempt,
        same: Shared::Whole,
    };
    owe_develop(t, snap, &own)?;
    moves(t, snap)
}

// The snapshot promoted though its run was red, its failed checks named as `reported`. Always false: there is nothing to run again.
//
// # Errors
//
// A tree that could not be brought, or the promotion's own.
pub(super) fn moves(t: &Tier, snap: &Snap) -> Result<bool, String> {
    let lane = log::read(t.common);
    let run = lane
        .iter()
        .rfind(|l| l["event"] == "run" && l["id"] == snap.id)
        .cloned()
        .unwrap_or_default();
    let mut reported = snap.red.to_vec();
    reported.extend(review::strings(&run["reported"]));
    // the probes and the repair's own question left the tree elsewhere
    let tree = (t.tree)(snap.s)?;
    green(
        t,
        &tree,
        (snap.id, snap.s, snap.d),
        snap.chain,
        (run["minutes"].as_f64().unwrap_or_default(), &reported),
        review::asked_for(t.common, snap.id),
    )
}

// Whether the `develop` repair `repair` holds no snapshot, by the last line of the lane's log that says whether its red is the same in both.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.develop_red_promoted
pub(super) fn goes_on(lane: &[Value], repair: &str) -> bool {
    let of = |l: &&Value| l["event"] == "owed" && l["repair"] == repair && l["same"].is_boolean();
    lane.iter().rfind(of).is_some_and(|l| l["same"] == true)
}

// Whether the snapshot `sha` is one to promote though its run was red: a stop or a conflict may have come before `develop` moved.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.develop_red_promoted
pub(in crate::snapshot) fn promotes(own: &[Value], sha: &str) -> bool {
    let of = |l: &&Value| {
        (l["event"] == "owed" || l["event"] == "cleared")
            && l["snapshot"] == sha
            && l["promotes"].is_boolean()
    };
    own.iter().rfind(of).is_some_and(|l| l["promotes"] == true)
}
