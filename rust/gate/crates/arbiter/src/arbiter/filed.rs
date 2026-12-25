// A ruling filed by its own command. A ruling's row written into the coordinator's tree, while `hand-in-base` is `staged`, is
// committed alone there and filed onto `staging` at once through `make file-staged COMMITTED=1`'s door (`land --file-staged`). A row
// left uncommitted there stops the tree's move onto `staging`'s tip once `staging` changes that file too, and the coordinator's turn
// is then held open until it is filed. A plain filing would commit every other edit of the session's standing in the tree too, half
// made ones with them: r711's took a reviewer-notes index line whose part was not yet added, and `staging` went red on the dead link.
//
// The commit is kept by ref from the moment it is made until `staging` holds it (`reviews`' `clone_kept`), so a filing stopped by the
// tree's other work files the row alone, and one stopped altogether leaves it to the next filing, whatever the tree is checked out at
// by then (526 T37). A row that is not on `staging` at the end is said, with the command that files it, and the command exits 1.
//
// A plan review's row is written in the builder's tree that holds its task, and goes in with that builder's hand-in.

use std::path::Path;
use std::process::Command;

use l7r_base::builder_pool::Base;
use l7r_base::layout::Layout;
use l7r_gate_reviews::reviews::{clone_kept, clone_lock};
use l7r_records::features::lookup::place_of;
use l7r_records::features::rulings;

// Whether `tree` is the coordinator's tree of its layout, filings going to `staging`.
fn at_staged(tree: &Path) -> bool {
    let canon = |p: &Path| std::fs::canonicalize(p).ok();
    Layout::of(tree).is_some_and(|l| {
        canon(&l.coordinator()).is_some_and(|c| canon(tree) == Some(c))
            && l7r_lane_facts::knobs::hand_in_base(l.common()) == Ok(Base::Staged)
    })
}

// The line said of the ruling on `trigger` recorded in the feature directory `d`, and the command's exit code: its row filed through
// the gate's launcher under its tree, or no line where `d`'s tree is no coordinator's at `staged` or the row stands committed.
pub(super) fn row_filed(d: &Path, trigger: &str) -> (String, i32) {
    // in either layout of `specs/`
    let tree = place_of(d).0;
    filed_by(d, &tree, trigger, &tree.join("scripts/gates/l7r-gate.sh"))
}

// [`row_filed`] with the gate's launcher `gate`.
pub(super) fn filed_by(d: &Path, tree: &Path, trigger: &str, gate: &Path) -> (String, i32) {
    let rels: Vec<String> = changed_places(tree, &place_of(d).1);
    if rels.is_empty() || !at_staged(tree) {
        return (String::new(), 0);
    }
    let msg = format!("arbiter: the ruling on {trigger} recorded (499 T82)");
    let at = tree.display();
    if let Err(why) = committed_alone(tree, &rels, &msg) {
        return (format!("arbiter-ruled: its row is written but NOT committed ({why}) - the ruling stands, never record it again; run in {at}: make file-staged MSG=\"{msg}\" FILES=\"{}\"\n", rels.join(" ")), 1);
    }
    let kept = clone_kept::keep(tree, "HEAD");
    let ran = Command::new(gate)
        .args(["land", "--file-staged"])
        .env("COMMITTED", "1")
        .env_remove("MSG")
        .env_remove("FILES")
        .current_dir(tree)
        .output();
    let why = match ran {
        Ok(o) if o.status.success() => {
            let out = String::from_utf8_lossy(&o.stdout);
            let first = out.lines().next().unwrap_or_default();
            return (
                format!("arbiter-ruled: its row filed onto staging (499 T82) - {first}\n"),
                0,
            );
        }
        Ok(o) => String::from_utf8_lossy(&o.stderr).trim().to_owned(),
        Err(e) => format!("{} could not run: {e}", gate.display()),
    };
    refused(
        kept.is_some_and(|k| !clone_kept::stands(tree, &k)),
        &why,
        tree,
    )
}

// What is said of a row whose filing from `tree` was refused for `why`: `alone` where that filing brought the row's own commit onto
// `staging` by itself, its ref dropped.
fn refused(alone: bool, why: &str, tree: &Path) -> (String, i32) {
    if alone {
        return (format!("arbiter-ruled: its row filed onto staging alone - the tree's other commits are not filed: {why}\n"), 0);
    }
    let at = tree.display();
    (format!("arbiter-ruled: its row is committed but NOT filed onto staging ({why}) - the ruling stands, never record it again; the next filing from {at} files it: make file-staged COMMITTED=1\n"), 1)
}

// The files under `specs/` of `tree` that differ from its HEAD by a ruling's row alone ([`rulings`]), in the feature directory `home` or, for
// the standalone tasks' home, among the closed tasks. A task's file with another edit in it is the session's to file, its row with it.
fn changed_places(tree: &Path, home: &str) -> Vec<String> {
    let closed = home.replacen("/open/", "/closed/", 1);
    let args = ["status", "--porcelain", "-uall", "--", home, &closed];
    let said = l7r_check_rounds::checks::git_stdout(tree, &args);
    let paths = said.lines().filter_map(|l| l.trim_start().split_once(' '));
    let mut rels: Vec<String> = paths.map(|(_, p)| p.trim().to_owned()).collect();
    rels.retain(|p| rulings::is_place(p) && row_alone(tree, p));
    rels
}

// Whether the file `rel` of `tree` differs from HEAD's by rows of rulings alone.
fn row_alone(tree: &Path, rel: &str) -> bool {
    let was = l7r_check_rounds::checks::git_stdout(tree, &["show", &format!("HEAD:{rel}")]);
    let now = std::fs::read_to_string(tree.join(rel)).unwrap_or_default();
    let bare = |text: &str| rulings::without(rel, text, &|l| l.starts_with('{'));
    bare(&now).trim_end() == bare(&was).trim_end()
}

// PROCESS: COMMITS_TAKE_TURNS_IN_A_TREE.one_committer_at_a_time
// The files `rels` of `tree` committed on its HEAD as `msg`, every other change, staged or not, left as it stands. The tree's commit
// lock is held for it, so no filing has HEAD mid-move; the filing that follows takes the lock itself. Where the holder it waited on
// committed them with its own work, nothing is left to commit: HEAD holds the row.
fn committed_alone(tree: &Path, rels: &[String], msg: &str) -> Result<(), String> {
    let _lock = clone_lock::held(tree, "make arbiter-ruled", clone_lock::WAIT)?;
    let mut status = vec!["status", "--porcelain", "--"];
    status.extend(rels.iter().map(String::as_str));
    if l7r_check_rounds::checks::git_stdout(tree, &status).is_empty() {
        return Ok(());
    }
    let commit = ["commit", "-q", "-m", msg, "--only", "--"];
    for args in [&["add", "--"][..], &commit[..]] {
        let mut git = Command::new("git");
        let ran = l7r_base::spawn::output(git.arg("-C").arg(tree).args(args).args(rels));
        let ran = ran.map_err(|e| format!("git could not run: {e}"))?;
        if !ran.status.success() {
            return Err(String::from_utf8_lossy(&ran.stderr).trim().to_owned());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
