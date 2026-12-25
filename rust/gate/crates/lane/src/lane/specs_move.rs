// THE MOVE OF `specs/` PUT IN FORCE: `make specs-move QUIET=1` says whether this is a quiet moment, and `make specs-move PUT=1` puts the
// commit of the move, or of its undoing, onto `staging` and `develop`. The move itself is `task_move/layout.rs` of the `task_add` crate,
// which changes one tree and nothing else.
//
// A QUIET MOMENT is one at which no merge or revert can meet the two layouts from two sides ([`grounds`]):
//
// - no runner works and no batch is open, so nothing made of the old layout is on its way to a branch;
// - `staging` and `develop` hold the same files, so no hand-in waits on `staging` alone, which a promotion would cut in the old layout;
// - `develop` holds main, so nothing of main's comes later in the old layout. Main itself may be far behind;
// - for an undoing, no tree a task holds stands on the move: work done in the old layout is turned as it lands (`land_carry`'s
//   `relaid.rs`), and work done in the new one is not turned back.
//
// Builders go on meanwhile and none is waited for. A hand-in or a filing that moves a branch between the move and its put has the put
// refused, and the move is made again on the new tip. Both branches move in one step of git's ([`branches::advance_both`]).

use std::path::Path;

use l7r_gate_core::Reply;
use l7r_gate_land_base::branches::{self, short, DEVELOP, MAIN, STAGING};
use l7r_gate_task_add::task_add::task_move::layout::records;
use l7r_records::features::lookup::{self, At, Which};
use l7r_text::builder_pool;
use serde_json::json;

use super::reply;
use crate::snapshot;
use crate::supervised::Which as Runner;

// The lane log's event of the move, or its undoing, put onto the two branches.
const EVENT: &str = "specs-move";

// One condition: what it is, and the command that brings it about where it does not hold.
struct Ground {
    said: String,
    fix: Option<String>,
}

fn ground(holds: bool, said: &str, not: &str, fix: &str) -> Ground {
    Ground {
        said: if holds { said } else { not }.to_owned(),
        fix: (!holds).then(|| fix.to_owned()),
    }
}

// The commit `name` names.
fn tip(cwd: &Path, name: &str) -> Result<String, String> {
    branches::tip(cwd, name)?.ok_or_else(|| format!("{name} names no commit"))
}

fn holds(cwd: &Path, a: &str, b: &str) -> bool {
    crate::git::git(cwd, &["merge-base", "--is-ancestor", a, b]).is_some()
}

// Whether the commit `rev` has the features in `specs/open/` and `specs/closed/`.
fn laid_out(cwd: &Path, rev: &str) -> Result<bool, String> {
    let all = lookup::features(At::Rev(cwd, rev), Which::All)?;
    Ok(all.iter().any(|f| f.folder.is_some()))
}

// The conditions of a quiet moment, each as it stands.
fn grounds(common: &Path, cwd: &Path) -> Result<Vec<Ground>, String> {
    let (staging, develop) = (tip(cwd, STAGING)?, tip(cwd, DEVELOP)?);
    let runs = |which: Runner| crate::locks::held_at(&which.runner_lock(common));
    let log = crate::log::read(common);
    let open = crate::log::batches(&log)
        .into_iter()
        .filter(crate::log::Batch::open);
    let open: Vec<String> = open.map(|b| b.id).collect();
    let same = crate::git::git(cwd, &["diff", "--quiet", &develop, &staging]).is_some();
    let mut out = vec![
        ground(
            !runs(Runner::Lane),
            "validation's runner is stopped",
            "validation's runner works",
            "make lane-hold REASON=\"the move of specs/\"",
        ),
        ground(
            !runs(Runner::Check),
            "promotion's runner is stopped",
            "promotion's runner works",
            "make lane-stop TIER=check, once staging and develop hold the same files",
        ),
        ground(
            open.is_empty(),
            "no batch is open",
            &format!("open: {}", open.join(", ")),
            "let it land, or end it on the arbiter's ruling: make lane-end BATCH= REASON=",
        ),
        ground(
            same && holds(cwd, &develop, &staging),
            "staging and develop hold the same files",
            "a hand-in waits on staging for its promotion",
            "let promotion run: make lane-start TIER=check",
        ),
        ground(
            holds(cwd, MAIN, &develop),
            "develop holds main",
            "main holds commits that develop lacks",
            "let main be taken: make lane-start TIER=check",
        ),
    ];
    if laid_out(cwd, &develop)? {
        let trees = builder_pool::read_all(common).into_iter();
        let held = trees.filter(|t| !t.free() && !t.reserved());
        let held = held.filter(|t| laid_out(&t.tree, "HEAD").unwrap_or(true));
        let held: Vec<String> = held.map(|t| t.tree.display().to_string()).collect();
        out.push(ground(
            held.is_empty(),
            "no held tree stands on the move, so it can be undone",
            &format!(
                "they stand on the move, which only its undoing asks about: {}",
                held.join(", ")
            ),
            "make layout-pause, and let them hand in",
        ));
    }
    Ok(out)
}

// `make specs-move QUIET=1`: each condition as it stands, exit 1 where one does not hold.
pub(super) fn quiet(common: &Path, cwd: &Path) -> Reply {
    let grounds = match grounds(common, cwd) {
        Ok(grounds) => grounds,
        Err(why) => return reply(String::new(), format!("specs-move: {why}\n"), 1),
    };
    let quiet = grounds.iter().all(|g| g.fix.is_none());
    let mut out = String::new();
    for g in &grounds {
        out += &match &g.fix {
            None => format!("specs-move: yes - {}\n", g.said),
            Some(fix) => format!("specs-move: NO - {}: {fix}\n", g.said),
        };
    }
    out += if quiet {
        "specs-move: a quiet moment\n"
    } else {
        "specs-move: not a quiet moment\n"
    };
    reply(out, String::new(), i32::from(!quiet))
}

// The commit of `cwd`'s HEAD, the move or its undoing, put onto both branches; what was said of it.
fn putting(common: &Path, cwd: &Path) -> Result<String, String> {
    let to = tip(cwd, "HEAD")?;
    let from = tip(cwd, "HEAD^")?;
    let (was, is) = (laid_out(cwd, &from)?, laid_out(cwd, &to)?);
    if was == is {
        return Err("HEAD is neither the move nor its undoing: run make specs-move here, or UNDO=1, and commit what it stages".to_owned());
    }
    let staging = tip(cwd, STAGING)?;
    if staging != from {
        return Err(format!(
            "staging went on to {} since: git checkout --detach refs/heads/staging, then make specs-move{} and commit it again",
            short(&staging),
            if is { "" } else { " UNDO=1" }
        ));
    }
    // the ground of the trees that stand on the move is its undoing's alone, and before the move there is none
    let not: Vec<String> = grounds(common, cwd)?
        .into_iter()
        .filter_map(|g| g.fix.map(|fix| format!("{}: {fix}", g.said)))
        .collect();
    if !not.is_empty() {
        return Err(format!("this is not a quiet moment - {}", not.join("; ")));
    }
    let develop = tip(cwd, DEVELOP)?;
    branches::advance_both(cwd, &to, &staging, &develop)?;
    let kind = if is { "moved" } else { "undone" };
    let mut out = format!(
        "specs-move: {kind}: staging and develop are at {}\n",
        short(&to)
    );
    // the branches hold it now, so what follows is said and never turns it back
    if is {
        if let Err(why) = records::put(common) {
            out += &format!("specs-move: the run list, holds and repairs were not renamed ({why}): {} holds them as they should read\n", common.join(records::DIR).join("after").display());
        }
    }
    let line = json!({"kind": kind, "from": develop, "to": to, "staging": staging});
    if let Err(why) = crate::tier::line(common, EVENT, &line) {
        out += &format!("specs-move: not on the lane's log: {why}\n");
    }
    Ok(out + "specs-move: make lane-start TIER=check starts promotion again, and make lane-release ends the hold\n")
}

// `make specs-move PUT=1`; `refresh` starts the tools' build, as at any move of `develop`.
pub(super) fn put(common: &Path, cwd: &Path, refresh: &dyn Fn(&Path)) -> Reply {
    match putting(common, cwd) {
        Ok(said) => {
            refresh(common);
            reply(said, String::new(), 0)
        }
        Err(why) => reply(
            String::new(),
            format!("specs-move: refused, nothing moved - {why}\n"),
            1,
        ),
    }
}

// The verb `make specs-move` asks with `QUIET=1` or `PUT=1`.
pub(super) fn cli(verb: &str, common: &Path, cwd: &Path) -> Reply {
    match verb {
        "quiet" => quiet(common, cwd),
        _ => put(common, cwd, &snapshot::tools),
    }
}

#[cfg(test)]
mod tests;
