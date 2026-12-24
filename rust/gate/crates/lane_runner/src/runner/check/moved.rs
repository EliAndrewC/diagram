// The correctness tier's runner has to be the build that its launcher's tree now gives: the lane's, or the coordinator's where the
// tools come from `develop` ([`crate::built::launcher_tree`]). It is spawned through that tree's launcher, and a landing that
// changes the lane's own code leaves it running as the old binary, blind to every rule landed since. So before each step
// ([`outrun`]) it compares its build with the tree's tool, as validation's runner does ([`crate::built::tool_moved_said`]). Where
// they differ, in the program and not in its commit alone, it writes a `stop` line that says so and replaces itself by `exec(3)`
// with the tree's launcher ([`exec_live`]). Its pid, process group and lock stay the same, the lock's descriptor handed down
// (`runner::LOCK_FD`).
//
// The comparison can start a build in the lane's tree, so it is made only where it costs the lane nothing and reads landed code:
//
// - not while another holds the tree's lock: a batch or a start is writing the tree. It is put off to the next poll;
// - not under a standing hold: a landing by hand writes the tree;
// - not where `origin/main` lacks the tree's HEAD: that is an open batch's carry, unlanded code, whose batch let the lock go while
//   it waits for its review or its fix-up. It is put off, and the HEAD is not marked as seen;
// - once for each HEAD, since the tool's id changes only with a rebuild, and a rebuild follows a move of the HEAD.
//
// Where the tools come from `develop` the comparison follows the tip of `develop` instead, and the rules about the tree's lock,
// `origin/main` and the hold fall away. The build compared is then `develop`'s own, made in the tools' store and never in the lane's tree
// (`scripts/hooks/lib/tool-source.sh`), so it disturbs no landing by hand; and a hold can stand for days, in which this runner,
// still promoting and starting builders, would run as the binary it was started from.
//
// That build is never waited for ([`crate::built::tool_moved_ahead`]): the ask starts it, or finds it running, and the next snapshot is
// formed and tested at once on the kept build that stands. The tip is marked as seen only once its build is there or has failed; until
// then it is asked for again before each step, so the new build is taken between two batches. A kept build newer than this runner's is
// taken in the meantime too, or a `develop` that moves faster than a build ends would never change the runner.
//
// A build that fails leaves this runner on its own build, and its snapshots go on, since it writes neither main nor the lane's
// tree. The lane's runner, which serves that tree, refuses its batch then and says why.

use std::path::Path;

use crate::built::{tool_moved_ahead, tool_moved_said, Moved};

// Whether the tool of `tree`, the launcher's, is no longer this runner's build: `Some` where it moved. `own` is this build's id,
// and `seen` the commit last asked at, set here once the ask is settled.
pub(super) fn outrun(
    common: &Path,
    tree: Option<&Path>,
    own: Option<&str>,
    seen: &mut Option<String>,
) -> Option<Moved> {
    let tree = tree?;
    // Under the staged tiers the runner is develop's build of the tools, which moves with `develop` and never with the lane's tree.
    // So it is asked once for each tip of `develop`, and what the tree has checked out does not matter.
    let develop =
        l7r_lane_facts::knobs::hand_in_base(common) == Ok(l7r_base::builder_pool::Base::Staged);
    let head = crate::git::git(
        tree,
        &[
            "rev-parse",
            if develop {
                "refs/heads/develop"
            } else {
                "HEAD"
            },
        ],
    )?
    .trim()
    .to_owned();
    let held = || !develop && crate::hold::standing(common).is_some();
    if seen.as_deref() == Some(head.as_str()) || held() {
        return None;
    }
    if develop {
        let (moved, owed) =
            tool_moved_ahead(common, tree, own, crate::tier::TIER).unwrap_or_default();
        if !owed {
            *seen = Some(head);
        }
        return moved;
    }
    let who = format!(
        "the correctness tier's runner (pid {}), comparing its build with the lane's tree's tool",
        std::process::id()
    );
    let _held = crate::tree_lock::take(common, &who).ok().flatten()?;
    // A HEAD that origin/main does not hold is unlanded code: put off, and not marked as seen.
    crate::git::git(
        tree,
        &[
            "merge-base",
            "--is-ancestor",
            &head,
            "refs/remotes/origin/main",
        ],
    )?;
    *seen = Some(head);
    tool_moved_said(common, tree, own, Some(crate::tier::TIER))
        .ok()
        .flatten()
}

// Replaces this process with the tier's runner as `launcher` runs it, handing down the lock's descriptor `fd`. It returns only
// where the `exec` failed.
pub(super) fn exec_live(launcher: &Path, common: &Path, fd: i32) -> std::io::Error {
    crate::runner::exec_words(&super::argv(launcher, common), fd)
}

// Goes on as the tier's runner of `launcher` through `exec`, the lock's descriptor left open across it. Where the `exec` fails a
// second `stop` line says so, the lock is let go and the runner ends with exit 1.
pub(super) fn go_on(
    common: &Path,
    pid: u32,
    launcher: &Path,
    lock: std::fs::File,
    exec: crate::runner::Exec,
) -> l7r_gate_core::Reply {
    use std::os::fd::AsRawFd as _;
    let fd = lock.as_raw_fd();
    crate::runner::cloexec(fd, false);
    let said = format!(
        "lane: {}: {}",
        launcher.display(),
        exec(launcher, common, fd)
    );
    let why = serde_json::json!({"pid": pid, "why": format!("error: {said}")});
    let _ = super::append(common, "stop", &why);
    crate::runner::release(lock);
    l7r_gate_core::Reply {
        stdout: String::new(),
        stderr: said + "\n",
        code: 1,
    }
}

#[cfg(test)]
mod tests;
