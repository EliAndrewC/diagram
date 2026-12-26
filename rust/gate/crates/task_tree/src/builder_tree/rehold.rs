// A tree freed by hand is held again by its own tasks as it stands. If one is freed while its builder is still working there
// ([`super::occupied`]), its builder must get it back at once: an ordinary handout could be refused, for the builder count or the
// process slots, though this builder is already running, and would move the tree under them.
//
// So the hold is put back where the last line on the pool's log about who holds the free tree is a hand release (`hand-release`,
// [`super::occupied::HAND_RELEASE`]) that names the taking tasks, and the tree still carries work: changes uncommitted, or a
// process standing in it. None of a handout's refusals is asked, the tree is not moved, or brought to a base, and its
// recorded start and base are restored from that line. A tree clean and empty takes the ordinary handout.
//
// Its tasks' own done commits not yet carried are answered for too ([`worked`]), or the hand-in would refuse for each of them with
// nothing its builder could run. A tree held for a process alone, clean at its base, is handed the work of an ordinary handout. One
// with work in it is not written to: each such commit it is not known to build on is logged `builds-on` and named in the tree's rest
// (`crate::dones::rest`) for the builder to apply, and the hand-in is refused while the rest stands and that work is missing.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_gate_core::Reply;
use l7r_text::builder_pool::{self, Tree};
use serde_json::Value;

use super::occupied::{standing, HAND_RELEASE};
use super::{
    git, note, refused, release, reply, save, start, text, warm_work, Env, How, Lock, Pool, LOG,
};
use crate::dones::{builds_on, built_on, rest, to_carry};

// The events of the pool's log that settle who last held a tree.
const HOLDS: [&str; 4] = ["take", "make", "release", HAND_RELEASE];

// The hand-release line in the pool's log `log` of the free tree `tree`, where it is the tree's last hold event and names `holder`. The
// log is searched from its end and only a line that holds the tree's path is parsed: it is tens of megabytes, and is asked for each
// free tree of the pool.
fn last_hand_release(log: &str, tree: &Path, holder: &str) -> Option<Value> {
    let tree = tree.display().to_string();
    let last = log
        .lines()
        .rev()
        .filter(|l| l.contains(&tree))
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .find(|v| v["tree"] == tree.as_str() && HOLDS.iter().any(|e| v["event"] == *e))?;
    (last["event"] == HAND_RELEASE && last["detail"] == holder).then_some(last)
}

// Whether `tree` still carries a builder's work: changes uncommitted, or a process standing in it.
fn carries(tree: &Path, env: &Env) -> bool {
    !text(&git(tree, &["status", "--porcelain"]).1).is_empty()
        || !standing(&env.proc, tree).is_empty()
}

// A tree held again: its holder, whether it stands clean at its recorded base, and what was said of it.
pub(super) struct Again {
    tree: PathBuf,
    holder: String,
    untouched: bool,
    said: String,
}

// The tree `trees` holds for `tasks` of `feature` again, where one was freed from them by hand and still carries work: its
// registry entry and start put back and said; none where no tree is so.
// PROCESS: BUILDER_TREES_FROM_POOL.freed_work_held_again
pub(super) fn rehold(
    p: &Pool,
    trees: &mut [Tree],
    tasks: &[String],
    feature: &str,
    env: &Env,
) -> Option<Again> {
    let holder = Tree {
        tree: PathBuf::new(),
        feature: feature.to_owned(),
        tasks: tasks.to_vec(),
        since: String::new(),
    }
    .holder();
    let log = std::fs::read_to_string(p.common.join(LOG)).unwrap_or_default();
    let (i, line) = trees.iter().enumerate().find_map(|(i, t)| {
        let free = t.free() && !t.reserved() && t.tree.is_dir();
        let line = free.then(|| last_hand_release(&log, &t.tree, &holder))??;
        carries(&t.tree, env).then_some((i, line))
    })?;
    feature.clone_into(&mut trees[i].feature);
    trees[i].tasks = tasks.to_vec();
    trees[i].since.clone_from(&env.now);
    let tree = trees[i].tree.clone();
    let mut said = save(p, trees);
    note(p, env, "rehold", &tree, &holder);
    let start = line["start"].as_str().unwrap_or_default();
    let base = line["base"].as_str().unwrap_or_default();
    if !start.is_empty() {
        let started = builder_pool::Started {
            start: start.to_owned(),
            base: base.to_owned(),
        };
        let _ = builder_pool::set_started(&p.common, &tree, &started);
        if start != "origin" {
            git(
                &p.clone,
                &["update-ref", &builder_pool::base_ref(feature, tasks), base],
            );
        }
    }
    let untouched = text(&git(&tree, &["status", "--porcelain"]).1).is_empty()
        && text(&git(&tree, &["rev-parse", "HEAD"]).1) == base;
    let _ = writeln!(
        said,
        "builder-tree: {} is held again by {holder}, as its hand release left it (it still carries its builder's work): not moved, no memory or builder-count gate, its start {} restored",
        tree.display(),
        if start.is_empty() { "unrecorded, none" } else { start }
    );
    said.push_str(&crate::go::go(&p.common, tasks, feature));
    Some(Again {
        tree,
        holder,
        untouched,
        said,
    })
}

// The answer of a take that held a tree `again`, its tasks' done commits not yet carried answered for (this file's opening), outside
// the registry's `turn`. Work that cannot be applied frees the tree and refuses, as at a handout.
// PROCESS: BUILDER_TREES_FROM_POOL.freed_work_held_again
pub(super) fn worked(
    p: &Pool,
    turn: Lock,
    again: Again,
    (tasks, feature): (&[String], &str),
    (start, how, keep): (&start::Start, How, Option<&str>),
    env: &Env,
) -> Reply {
    drop(turn);
    let (tree, holder, mut said) = (again.tree, again.holder, again.said);
    let more = if again.untouched {
        warm_work(p, &tree, (tasks, feature, &holder), (start, how, keep), env)
    } else if start.builds {
        // the hold stands where they cannot be read: its work is not to be freed for that
        Ok(named(p, &tree, (tasks, feature), &holder, env)
            .unwrap_or_else(|why| format!("builder-tree: {why}\n")))
    } else {
        Ok(String::new())
    };
    match more {
        Ok(more) => said.push_str(&more),
        Err(why) => {
            let _ = release(p, tasks, feature, env);
            return refused(format!("{said}{why}"));
        }
    }
    reply(format!("{}\n", tree.display()), said, 0)
}

// The done commits of `tasks` not yet carried that `tree`, with work in it, is not known to build on: each logged, and those its HEAD
// lacks named and written to its rest after what stands there. What was said.
fn named(
    p: &Pool,
    tree: &Path,
    (tasks, feature): (&[String], &str),
    holder: &str,
    env: &Env,
) -> Result<String, String> {
    let on = built_on(p, tree, holder);
    let lacking = to_carry(tree, feature, tasks)?;
    let mut said = String::new();
    let mut owed = rest::standing(tree);
    let stood = owed.len();
    for (sha, refs) in to_carry(&p.clone, feature, tasks)? {
        if on.contains(&sha) {
            continue;
        }
        builds_on(p, tree, holder, &sha, env);
        if lacking.iter().any(|(s, _)| *s == sha) {
            let _ = writeln!(
                said,
                "builder-tree: {} ({}) is not yet carried, and the work in the tree is not known to hold it",
                refs.join(", "),
                sha.get(..10).unwrap_or(&sha)
            );
            owed.push(sha);
        }
    }
    if owed.len() > stood {
        said.push_str(&rest::write(tree, &owed));
    }
    Ok(said)
}

#[cfg(test)]
mod tests {
    use super::last_hand_release;
    use std::path::Path;

    // Would catch: a tree given back on an older hand release when it was held since, on another tree's line whose path opens with its
    // own, or to a holder the line does not name; and an event that settles no hold, or a torn line, hiding the release.
    // Asserts BUILDER_TREES_FROM_POOL.freed_work_held_again.
    #[test]
    fn a_trees_last_hold_event_answers_from_the_logs_end() {
        let line = |event: &str, tree: &str| {
            format!("{{\"event\":\"{event}\",\"tree\":\"{tree}\",\"detail\":\"standalone S1\"}}\n")
        };
        let asked = |log: &str, holder: &str| last_hand_release(log, Path::new("/w/b1"), holder);
        let released = line("take", "/w/b1") + &line("hand-release", "/w/b1");
        let later = line("take", "/w/b10") + &line("builder-ended", "/w/b1") + "{\"tree\":\"/w/b1";
        let log = released.clone() + &later;
        assert_eq!(
            asked(&log, "standalone S1").unwrap()["event"],
            "hand-release"
        );
        assert!(asked(&log, "standalone S2").is_none());
        assert!(asked(&(released + &line("take", "/w/b1")), "standalone S1").is_none());
        assert!(asked("", "standalone S1").is_none());
    }
}
