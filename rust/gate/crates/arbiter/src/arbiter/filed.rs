// A ruling filed by its own command. A ruling's row written into the coordinator's tree, while `hand-in-base` is `staged`, is
// committed alone there and filed onto `staging` at once through `make file-staged COMMITTED=1`'s door (`land --file-staged`). A row
// left uncommitted there stops the tree's move onto `staging`'s tip once `staging` changes that file too, and the coordinator's turn
// is then held open until it is filed. A plain filing would commit every other edit of the session's standing in the tree too, half
// made ones with them: r711's took a reviewer-notes index line whose part was not yet added, and `staging` went red on the dead link.
// A commit or a filing that fails is said, with the command that does it.
//
// A plan review's row is written in the builder's tree that holds its task, and goes in with that builder's hand-in.

use std::path::Path;
use std::process::Command;

use l7r_base::builder_pool::Base;
use l7r_base::layout::Layout;
use l7r_gate_reviews::reviews::clone_lock;
use l7r_records::features::lookup::place_of;

// Whether `tree` is the coordinator's tree of its layout, filings going to `staging`.
fn at_staged(tree: &Path) -> bool {
    let canon = |p: &Path| std::fs::canonicalize(p).ok();
    Layout::of(tree).is_some_and(|l| {
        canon(&l.coordinator()).is_some_and(|c| canon(tree) == Some(c))
            && l7r_lane_facts::knobs::hand_in_base(l.common()) == Ok(Base::Staged)
    })
}

// The line said of the ruling on `trigger` recorded in the feature directory `d`: its row filed through the gate's launcher
// under its tree, or none where `d`'s tree is no coordinator's at `staged` or the row stands committed.
pub(super) fn row_filed(d: &Path, trigger: &str) -> String {
    // in either layout of `specs/`
    let tree = place_of(d).0;
    filed_by(d, &tree, trigger, &tree.join("scripts/gates/l7r-gate.sh"))
}

// [`row_filed`] with the gate's launcher `gate`.
pub(super) fn filed_by(d: &Path, tree: &Path, trigger: &str, gate: &Path) -> String {
    let rel = format!("{}/arbiter.jsonl", place_of(d).1);
    let changed =
        l7r_check_rounds::checks::git_stdout(tree, &["status", "--porcelain", "--", &rel]);
    if changed.is_empty() || !at_staged(tree) {
        return String::new();
    }
    let msg = format!("arbiter: the ruling on {trigger} recorded (499 T82)");
    let at = tree.display();
    if let Err(why) = committed_alone(tree, &rel, &msg) {
        return format!("arbiter-ruled: its row is written but NOT committed ({why}) - run in {at}: make file-staged MSG=\"{msg}\" FILES=\"{rel}\"\n");
    }
    let ran = Command::new(gate)
        .args(["land", "--file-staged"])
        .env("COMMITTED", "1")
        .env_remove("MSG")
        .env_remove("FILES")
        .current_dir(tree)
        .output();
    match ran {
        Ok(o) if o.status.success() => {
            let out = String::from_utf8_lossy(&o.stdout);
            let first = out.lines().next().unwrap_or_default();
            format!("arbiter-ruled: its row filed onto staging (499 T82) - {first}\n")
        }
        ran => {
            let why = ran.map_or_else(
                |e| format!("{} could not run: {e}", gate.display()),
                |o| String::from_utf8_lossy(&o.stderr).trim().to_owned(),
            );
            format!("arbiter-ruled: its row is committed but NOT filed onto staging ({why}) - run in {at}: make file-staged COMMITTED=1\n")
        }
    }
}

// PROCESS: COMMITS_TAKE_TURNS_IN_A_TREE.one_committer_at_a_time
// The file `rel` of `tree` committed on its HEAD as `msg`, every other change, staged or not, left as it stands. The tree's commit
// lock is held for it, so no filing has HEAD mid-move; the filing that follows takes the lock itself.
fn committed_alone(tree: &Path, rel: &str, msg: &str) -> Result<(), String> {
    let _lock = clone_lock::held(tree, "make arbiter-ruled", clone_lock::WAIT)?;
    let add = ["add", "--", rel];
    let commit = ["commit", "-q", "-m", msg, "--only", "--", rel];
    for args in [&add[..], &commit[..]] {
        let ran = l7r_base::spawn::output(Command::new("git").arg("-C").arg(tree).args(args));
        let ran = ran.map_err(|e| format!("git could not run: {e}"))?;
        if !ran.status.success() {
            return Err(String::from_utf8_lossy(&ran.stderr).trim().to_owned());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
