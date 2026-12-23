// A FILING FROM A RELEASED POOL TREE (feature 464 T147). A builder files what it finds from its own tree (451 T289), and its hand-in
// commits the tree whole - but a filing made AFTER `make builder-done` was left uncommitted in the released tree: 461 T247's builder
// filed T250 in t269 (2026-11-30 ~12:30Z), 464 T58's builder T112 in b2 the night before. The task was unbriefable ("no task T250")
// and the tree refused its next handout until the coordinator carried the work by hand.
//
// So `make task-add` in a pool tree no task holds (its hand-in done, or never handed out) commits the filing there - its tasks.md
// and plan.md, and the records its first step archived into (484 T59), nothing else - and files that commit onto `staging` as `make file-staged` does, through the land crate's door
// `land --file-onto-staging <sha>` (464 T130's, run as the gate binary's program: the land crate builds on this one). At a
// `hand-in-base` other than `staged` no branch would carry it, so the filing is refused before anything is written, naming the
// two routes that do. A held tree's filing is untouched: its hand-in commits it.
//
// Chosen over "builder-done refuses before a pending filing": builder-done cannot see a filing made after it, which is the case
// that went wrong; the brief's own order (HAND IN last, the report after it) puts a late find exactly there.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use l7r_base::builder_pool::{self, Base};
use l7r_base::layout::Layout;
use l7r_gate_core::program::{answering_in, LAND};

use crate::tick::Env;
use crate::{git, reply, Reply};

// A pool tree no task holds, or one held by a hold no builder was briefed in: its repository's git common directory, and that
// hold's holder where it is one.
pub(super) struct Released {
    common: PathBuf,
    unbriefed: Option<String>,
}

// `root` is a builder's pool tree that no task holds, or that a hold no builder was briefed in holds (500 T16: the session's take
// of a close-out's tree, 500 T06's practice, whose hand-in never comes - light2 under 500 T08 kept 500 T04's close-out round T14
// uncommitted there on 2026-12-21, so the close-out's brief said `has no task T14`); the coordinator's tree and a builder's held
// tree are not.
pub(super) fn of(root: &Path) -> Option<Released> {
    // the resolver, from the files (463 T065): a git ask that failed answered "", which read no registry
    let common = l7r_base::layout::common_dir(root)?;
    let canon = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let here = canon(root);
    let t = builder_pool::read(&common)
        .into_iter()
        .find(|t| canon(&t.tree) == here)?;
    if t.free() {
        return Some(Released {
            common,
            unbriefed: None,
        });
    }
    let p = crate::builder_tree::pool(root).ok()?;
    let holder = t.holder();
    l7r_gate_task_tree::dones::unbriefed(&p, &t.tree, &holder).then_some(Released {
        common,
        unbriefed: Some(holder),
    })
}

// How the tree `root` is named in what the filing says: released by its hand-in, or held unbriefed by its holder.
fn named(r: &Released, root: &Path) -> String {
    match &r.unbriefed {
        None => format!(
            "{} is a pool tree no task holds (its hand-in done)",
            root.display()
        ),
        Some(h) => format!(
            "{} is held by {h} with no builder briefed in it, so no hand-in carries it (500 T16)",
            root.display()
        ),
    }
}

// The refusal, before anything is written, where no branch would carry a released tree's filing.
pub(super) fn refusal(r: &Released, root: &Path, number: &str) -> Option<Reply> {
    let base = l7r_lane::tiers::hand_in_base(&r.common);
    (base != Ok(Base::Staged)).then(|| {
        reply(
            String::new(),
            format!(
                "task-add: refused - nothing written: {}, and hand-in-base is not staged, so nothing would carry a filing made here (464 T147). File it before make builder-done, or from the coordinator's tree: make task-add F={number} TITLE=\"...\" in {}\n",
                named(r, root),
                Layout::from_common(&r.common).coordinator().display()
            ),
            2,
        )
    })
}

// The filing `tid` of `d` committed in the tree `root` that `r` reads and filed onto `staging`; `said` is the filing's own reply.
pub(super) fn file(
    root: &Path,
    (d, r): (&Path, &Released),
    tid: &str,
    said: Reply,
    env: Env,
) -> Reply {
    let name = d.file_name().unwrap_or_default().to_string_lossy();
    let number = name.split('-').next().unwrap_or_default();
    // with what the filing's first step archived (484 T59): the records and their parts, each present or tracked - a fold removes
    // a flat record, and a path neither is refused by `git add`
    let paths: Vec<String> = [
        "tasks.md",
        "plan.md",
        "tasks-done.md",
        "plan-done.md",
        "archive",
        // the open plan's and tasks' rolled-over parts a filing's roll-over wrote (477 T328, T330)
        l7r_records::features::archive::plan_parts::DIR,
        l7r_records::features::archive::tasks_parts::DIR,
    ]
    .iter()
    .map(|f| d.join(f).to_string_lossy().into_owned())
    .filter(|p| Path::new(p).exists() || !git(root, &["ls-files", "--", p]).1.is_empty())
    .collect();
    commit(root, r, (&format!("{number} {tid}"), &paths), said, env)
}

// The filing `named` (`498 T06`; a task's own file, its id, 498 T06) committed in the tree `root` that `r` reads, its `paths` alone,
// and filed onto `staging`; `said` is the filing's own reply.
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
        let _ = writeln!(said.stderr, "task-add: {tid} is written but NOT committed in {} - commit what it wrote there, then: scripts/gates/l7r-gate.sh land --file-onto-staging HEAD (464 T147)", root.display());
        said.code = 1;
        return said;
    }
    let exe = env("L7R_GATE_BIN")
        .map(PathBuf::from)
        .or_else(|| std::env::current_exe().ok())
        .unwrap_or_default();
    // `l7r-gate-task`, which runs this, has no `land` (502 T64)
    let gate_tree =
        env(l7r_gate_core::build::TREE).map_or_else(|| root.to_path_buf(), PathBuf::from);
    let exe = answering_in(&exe, LAND, &gate_tree);
    let ran = Command::new(&exe)
        .args(["land", "--file-onto-staging", "HEAD"])
        .current_dir(root)
        .output();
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
        let _ = writeln!(said.stderr, "{out}task-add: {tid} is committed in {} but NOT filed onto staging - run there: scripts/gates/l7r-gate.sh land --file-onto-staging HEAD (464 T147)", root.display());
        said.code = 1;
    }
    said
}
