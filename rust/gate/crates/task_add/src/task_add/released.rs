// A FILING FROM A RELEASED POOL TREE. A builder files what it finds from its own tree, whose hand-in commits the tree whole. But a late
// find, made while the report is written, comes AFTER the hand-in: left uncommitted there, the task could not be briefed, and the tree
// would refuse its next handout until someone carried the box out by hand.
//
// So `make task-add` in a pool tree that no task holds commits the task's file there, and no other path, and files
// that commit onto `staging` as `make file-staged` does, through the land crate's `land --file-onto-staging`. That is run as a
// program, since the land crate builds on this one. A held tree's filing is left to its hand-in.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use karo_gate_core::program::{answering_in, LAND};
use karo_text::builder_pool;

use crate::tick::Env;
use crate::{git, Reply};

// A pool tree whose filing no hand-in will carry, and the holder where it is held with no builder briefed in it.
pub(super) struct Released {
    unbriefed: Option<String>,
}

// `root` read as such a tree: one that no task holds, or one held with no builder briefed, as when a session takes a close-out's tree
// itself, whose hand-in never comes. `None` for the coordinator's tree and a builder's held one.
pub(super) fn of(root: &Path) -> Option<Released> {
    // read from the files and not by asking git, whose failure would read as no registry
    let common = karo_text::layout::common_dir(root)?;
    let canon = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let here = canon(root);
    let t = builder_pool::read(&common)
        .into_iter()
        .find(|t| canon(&t.tree) == here)?;
    if t.free() {
        return Some(Released { unbriefed: None });
    }
    let p = crate::builder_tree::pool(root).ok()?;
    let holder = t.holder();
    karo_gate_task_tree::dones::unbriefed(&p, &t.tree, &holder).then_some(Released {
        unbriefed: Some(holder),
    })
}

// The filing `named` (`498 T06`, or the id of a task's own file) committed in the tree `root`, its `paths` alone, and filed onto
// `staging`; `said` is the filing's own reply.
pub(super) fn commit(
    root: &Path,
    r: &Released,
    (named, paths): (&str, &[String]),
    mut said: Reply,
    env: Env,
) -> Reply {
    let tid = named.rsplit(' ').next().unwrap_or_default();
    let tree = root.file_name().unwrap_or_default().to_string_lossy();
    let msg = match &r.unbriefed {
        None => format!("{named} filed from the pool tree {tree} after its hand-in (464 T147)"),
        Some(h) => format!("{named} filed from the pool tree {tree}, held by {h} with no builder briefed (500 T16)"),
    };
    let mut args = vec!["commit", "-q", "-m", &msg, "--"];
    args.extend(paths.iter().map(String::as_str));
    let mut add = vec!["add", "-A", "--"];
    add.extend(paths.iter().map(String::as_str));
    git(root, &add);
    if git(root, &args).0 != Some(0) {
        let _ = writeln!(said.stderr, "task-add: {tid} is written but NOT committed in {} - commit what it wrote there, then: scripts/gates/karo-gate.sh land --file-onto-staging HEAD (464 T147)", root.display());
        said.code = 1;
        return said;
    }
    let exe = env("KARO_GATE_BIN")
        .map(PathBuf::from)
        .or_else(|| std::env::current_exe().ok())
        .unwrap_or_default();
    // `karo-gate-task`, which runs this, has no `land`, so the program that has is asked for
    let gate_tree =
        env(karo_gate_core::build::TREE).map_or_else(|| root.to_path_buf(), PathBuf::from);
    let exe = answering_in(&exe, LAND, &gate_tree);
    let mut land = Command::new(&exe);
    land.args(["land", "--file-onto-staging", "HEAD"])
        .current_dir(root);
    let ran = karo_os::spawn::output(&mut land);
    let (code, out) = ran.map_or_else(
        |e| (2, format!("{} could not run: {e}\n", exe.display())),
        |o| {
            (
                o.status.code().unwrap_or(2),
                format!(
                    "{}{}",
                    String::from_utf8_lossy(&o.stdout),
                    String::from_utf8_lossy(&o.stderr)
                ),
            )
        },
    );
    let _ = writeln!(
        said.stdout,
        "task-add: {tid} committed in the {} pool tree {} (464 T147)",
        if r.unbriefed.is_some() {
            "unbriefed held"
        } else {
            "released"
        },
        root.display()
    );
    if code == 0 {
        said.stdout.push_str(&out);
    } else {
        let _ = writeln!(said.stderr, "{out}task-add: {tid} is committed in {} but NOT filed onto staging - run there: scripts/gates/karo-gate.sh land --file-onto-staging HEAD (464 T147); what it held back, file by make task-add in the coordinator's tree", root.display());
        said.code = 1;
    }
    said
}
