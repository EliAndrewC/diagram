//! A TASK'S DONE COMMIT NOT YET CARRIED (moved out of `builder_done.rs` by feature 463 T101, which brought that file past its scale
//! bar): the refusal while one waits ([`waits`], [`handout_waits`]), the commits a landing carries ([`to_carry`]), and a handout
//! building on them uncommitted ([`build_on`], 461 T09).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

use l7r_gate_reviews::reviews::closing::landing;
use serde_json::json;

use super::{carry_command, dones, git, rest, uncarried, Done, BUILDS_ON};
use crate::builder_tree::{self, feature_key, text, Env, Pool};

/// The done commit of one of `tasks` that is not yet carried, in a refusal's words: its ref, its commit and the carry to run first.
pub(super) fn waits(
    p: &Pool,
    dones: &[Done],
    tasks: &[String],
    feature: &str,
    on: &[String],
) -> Option<String> {
    let names: Vec<String> = tasks
        .iter()
        .map(|t| {
            let (f, t) = l7r_shared::lane_log::own(feature, t);
            format!("{f}-{t}")
        })
        .collect();
    let waiting = uncarried(&p.clone, dones);
    let bases = held_bases(p, tasks, feature);
    let waits = waiting
        .iter()
        .find(|d| names.contains(&d.name) && !on.contains(&d.sha) && !at_base(d, &bases))?;
    Some(format!(
        "{} ({}, \"{}\") is done and not yet carried - carry it first: {}",
        waits.refname,
        waits.sha.get(..10).unwrap_or(&waits.sha),
        waits.subject(),
        carry_command(p, &waits.sha)
    ))
}

/// A REPAIR'S OWN EJECTED CHANGES ARE ITS WORK (477 T469): the changes the open lane repair `repair` (the tree's brief's
/// `REPAIR=`) ejected, which its hand-in supersedes as it does a `builds-on` commit - none for no repair, an entry no longer open,
/// or an integrate entry (a `revert` builds against its change, and `hand_in/integrate.rs` asks no carry of it). WHY: r488 (483
/// T59, 2026-12-13), briefed on the tree its task already held - taken at `staging`'s tip while it held the ejected 7237f27e26, so
/// no `builds-on` was logged - was refused twice for that commit's ref "not yet carried"; carried, its work would have gone in twice.
pub(super) fn ejected_by(p: &Pool, repair: Option<&str>) -> Vec<String> {
    let Some(id) = repair else {
        return Vec::new();
    };
    l7r_shared::builder_queue::repairs::open(&p.common)
        .into_iter()
        .find(|r| r.id == id && r.kind != l7r_shared::builder_queue::repairs::INTEGRATE)
        .map(|r| r.changes)
        .unwrap_or_default()
}

/// The bases the registry records for the trees `tasks` of `feature` hold (`builder_pool::started`).
fn held_bases(p: &Pool, tasks: &[String], feature: &str) -> Vec<String> {
    l7r_shared::builder_pool::read_all(&p.common)
        .iter()
        .filter(|t| builder_tree::holds(t, tasks, feature))
        .filter_map(|t| l7r_shared::builder_pool::started(&p.common, &t.tree))
        .map(|s| s.base)
        .collect()
}

/// A TASK BRANCH AT ITS HOLD'S START IS NO DONE COMMIT (477 T491, `task_branch::dropped`'s rule): `d` a task branch standing at
/// one of `bases`, which holds nothing of its tasks' own. WHY: r498's builder moved its tree off the branch made at its `develop`
/// handout, and the hand-in named `make carry` of that `develop` commit.
fn at_base(d: &Done, bases: &[String]) -> bool {
    d.refname
        .starts_with(l7r_shared::builder_queue::task_refs::TASK_BRANCHES)
        && bases.contains(&d.sha)
}

/// The done commits of `feature`'s `tasks` that `tree`'s HEAD does not hold ([`uncarried`]'s test), each ONCE - two tasks built in
/// one bundle share a commit - and OLDEST FIRST by its author's time, the sha breaking a tie: what `make land` carries before anything
/// else (451 T397 part (c)). Each is the commit's sha with the refs it is kept under.
///
/// # Errors
///
/// The done refs could not be read - git did not start (462 T650: read as nothing to carry).
pub fn to_carry(
    tree: &Path,
    feature: &str,
    tasks: &[String],
) -> Result<Vec<(String, Vec<String>)>, String> {
    let key = feature_key(feature);
    let names: Vec<String> = tasks.iter().map(|t| format!("{key}-{t}")).collect();
    let dones = dones(tree)?;
    let mut open: BTreeMap<(u64, String), Vec<String>> = BTreeMap::new();
    for d in uncarried(tree, &dones) {
        let at = d.key.split('\t').next().and_then(|t| t.parse().ok());
        // each ref once: a task branch stands for each of its tasks (463 T151)
        if !names.contains(&d.name) {
            continue;
        }
        let refs = open
            .entry((at.unwrap_or_default(), d.sha.clone()))
            .or_default();
        if !refs.contains(&d.refname) {
            refs.push(d.refname.clone());
        }
    }
    Ok(open
        .into_iter()
        .map(|((_, sha), refs)| (sha, refs))
        .collect())
}

/// Why `tasks` are handed no tree yet (`make builder-tree`, 451 T398): one of them has a done commit the clone's HEAD does not hold,
/// and a handout brings its tree to that HEAD - so the task's next builder (a closing half) would start without the work it closes.
/// None where nothing of theirs waits, or where an apply program is known (`env.apply`), with which the handout builds on it. The carry it names always ends the wait: it deletes the ref at its verified end, also where
/// the pick came out empty (451 T397).
pub(crate) fn handout_waits(
    p: &Pool,
    tasks: &[String],
    feature: &str,
    env: &Env,
) -> Option<String> {
    if !env.apply.is_empty() {
        // the handout builds on it instead ([`build_on`], 461 T09)
        return None;
    }
    let dones = match dones(&p.clone) {
        Ok(d) => d,
        Err(why) => {
            return Some(format!(
                "builder-tree: refused - no tree handed out: {why}\n"
            ))
        }
    };
    let w = waits(p, &dones, tasks, feature, &[])?;
    Some(format!("builder-tree: refused - no tree handed out: {w}\n  a handout starts at the clone's HEAD, so this task's next builder would start without that commit's work\n"))
}

/// `sha` built on by `tree`, held for `holder`: its `builds-on` line logged, which [`Found::unready`] reads so the hold's done
/// supersedes the commit's refs, and an arbiter fix pending on it read in this tree too (461 T151), whose hand-in commits the work
/// again.
pub(crate) fn builds_on(p: &Pool, tree: &Path, holder: &str, sha: &str, env: &Env) {
    builder_tree::log_line(
        p,
        &json!({"utc": env.now, "event": BUILDS_ON, "tree": tree, "detail": holder, "commit": sha}),
    );
    let _ = landing::built_on(&p.clone, tree, sha);
}

/// `sha` applied onto `tree` uncommitted by the no-commit carry's door (`env.apply`), `--stacked` over an earlier apply's staged
/// paths: None where it ended verified, else what it said.
pub(crate) fn apply_one(tree: &Path, sha: &str, stacked: bool, env: &Env) -> Option<String> {
    let (program, args) = env
        .apply
        .split_first()
        .map_or(("", &[][..]), |(p, a)| (p.as_str(), a));
    let stacked: &[&str] = if stacked { &["--stacked"] } else { &[] };
    let applied = Command::new(program)
        .args(args)
        .args(stacked)
        .args(["", sha])
        .current_dir(tree)
        // the tree's own gate, as the pre-warm runs it: an inherited gate tree would read another tree's scripts
        .env_remove("L7R_GATE_TREE")
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|e| format!("it did not start ({program}: {e})"));
    match applied {
        Ok(o) if o.status.success() => None,
        Ok(o) => Some(format!(
            "it exited {}:\n{}{}",
            o.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        )),
        Err(why) => Some(why),
    }
}

/// A HANDOUT BUILDS ON ITS TASKS' OWN DONE COMMITS NOT YET CARRIED (461 T09, plan D14): each of [`to_carry`]'s commits, oldest first,
/// applied onto `tree` - just brought to the clone's HEAD and held for `holder` - uncommitted, by the no-commit carry's door
/// (`env.apply`, T05's `l7r-gate land --carry --no-commit "" <sha>` run in the tree), and a `builds-on` line logged for each, which
/// [`Found::unready`] reads so the hold's done supersedes those refs. What to say of it; or, where an apply does not end verified,
/// the refusal: the tree is put back clean at its HEAD for the caller to release, and the carry named as the way on (the record is
/// silent on a handout's conflict; the easier route, today's wait, is taken).
///
/// SEVERAL COMMITS STACK (461 T96): each after the first is applied `--stacked`, over the staged paths the earlier left - a repair
/// ejecting several changes (`make builder-brief REPAIR=r3`, six, 2026-11-28) and a bundle whose tasks each have a done commit (`T="T550
/// T301"`, the same day) were refused at the second for them. The builder hands them in as ONE commit: its `make builder-done T=<every
/// task>` commits the tree once, and each `builds-on` line's ref is superseded by it.
///
/// AN INTEGRATE REPAIR'S CONFLICT IS KEPT (`kept`, 461 T95): where a commit's apply stops with paths unmerged, they are left in the
/// tree for its builder, whose job is that conflict, and the `builds-on` line is logged as for a clean apply - and so is every
/// brief's handout that is no repair (470 T85: a build half kept off `staging` meets what landed since at its closing half's
/// handout); a bare `make builder-tree` is still refused. A commit before the last stops the stack there (461 T102: git picks nothing over unmerged paths, so
/// only the last's conflict was kept and an earlier one refused): the rest are logged `builds-on` too, so the one done supersedes
/// every ref, and named for the builder to apply stacked once it is resolved ([`rest`]).
pub(crate) fn build_on(
    p: &Pool,
    tree: &Path,
    tasks: &[String],
    feature: &str,
    holder: &str,
    kept: bool,
    env: &Env,
) -> Result<String, String> {
    let mut said = String::new();
    rest::clear(tree);
    let all = to_carry(&p.clone, feature, tasks)
        .map_err(|why| format!("builder-tree: refused - no tree handed out: {why}\n"))?;
    let logged = |sha: &str| builds_on(p, tree, holder, sha, env);
    for (i, (sha, refs)) in all.iter().enumerate() {
        let subject = text(
            git(&p.clone, &["log", "-1", "--format=%s", sha])
                .1
                .as_bytes(),
        );
        let named = format!(
            "{} ({}, \"{subject}\"), not yet carried",
            refs.join(", "),
            sha.get(..10).unwrap_or(sha)
        );
        // (an empty `apply` never reaches here with a commit: [`handout_waits`] refused the handout first)
        let failed = apply_one(tree, sha, i > 0, env);
        let unmerged = || {
            text(
                git(tree, &["diff", "--name-only", "--diff-filter=U"])
                    .1
                    .as_bytes(),
            )
        };
        let left = if kept && failed.is_some() {
            Some(unmerged()).filter(|u| !u.is_empty())
        } else {
            None
        };
        if let (Some(why), None) = (&failed, &left) {
            git(tree, &["reset", "-q", "--hard"]);
            git(tree, &["clean", "-fdq"]);
            return Err(format!("builder-tree: refused - no tree handed out: the handout could not build on {named}: its no-commit apply onto the clone's HEAD did not end verified - {}\n  the tree is put back at the clone's HEAD and free; carry it first: {}\n", why.trim_end(), carry_command(p, sha)));
        }
        logged(sha);
        match left {
            Some(paths) => {
                let paths = paths.replace('\n', " ");
                let _ = writeln!(said, "builder-tree: it builds on {named}: applied onto the clone's HEAD uncommitted, IN CONFLICT - left unmerged for the builder: {paths} (resolve each, `git add` it; the builder's done supersedes it)");
                let later: Vec<String> = all[i + 1..].iter().map(|(s, _)| s.clone()).collect();
                if !later.is_empty() {
                    for (s, refs) in &all[i + 1..] {
                        logged(s);
                        let _ = writeln!(
                            said,
                            "builder-tree: it builds on {} ({}), not yet carried: not applied yet",
                            refs.join(", "),
                            s.get(..10).unwrap_or(s)
                        );
                    }
                    said.push_str(&rest::write(tree, &later));
                    break;
                }
            }
            None => {
                let _ = writeln!(said, "builder-tree: it builds on {named}: applied onto the clone's HEAD uncommitted - the builder's done supersedes it");
            }
        }
    }
    Ok(said)
}
