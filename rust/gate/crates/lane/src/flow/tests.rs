//! The flow test's world (486 T01, plan D1): a checkout with a bare origin, `main`, `staging` and `develop` at one commit holding
//! feature 900's spec.md, tasks.md and plan.md, the coordinator's tree named in the registry with the knob `hand-in-base` at `staged`, and one
//! pool tree held by 900 T01, handed out at `staging`'s tip as a handout leaves it. The hand-in is `land --hand-in` itself
//! (`l7r_gate_land::land::hand_in_with`, `make builder-done`'s own run), the promotion the correctness tier's step
//! (`crate::snapshot::step`), its checks a stand-in that passes - the gate's long runs, the only stubs.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::Reply;
use l7r_shared::builder_pool;
use l7r_shared::tempdir::TempDir;

use crate::snapshot::{self, Tier};

mod hand_in;
mod promotion;
mod tick;

const STAGING: &str = "refs/heads/staging";
const DEVELOP: &str = "refs/heads/develop";

/// The feature every case hands in under, and its spec directory.
const FEATURE: &str = "900";
const SPEC: &str = "specs/900-flow";

/// The feature's open tasks: T01 the one handed in, T02 left open, so T01's tick never closes the feature.
const TASKS: &str = "# Tasks - feature 900, the flow test's feature\n\n## Tasks\n\n\
- [ ] T01 [kind: mechanism/tooling] the flow's first task\n      research: rendering\n\
- [ ] T02 [kind: mechanism/tooling] the flow's second task\n      research: rendering\n";

/// The feature's spec, reviewed FAITHFUL, so a filing onto `staging` holds its directory back for nothing (468 T13).
const SPEC_MD: &str =
    "# Feature 900\n\n**Status**: Draft\n**Affects**: tooling\n\n## Review history\n\n- Round 1: spec-fidelity FAITHFUL.\n";

/// The feature's plan: no decision and no task section, so no tick asks a plan review of it.
const PLAN: &str = "# Plan - feature 900, the flow test's feature\n";

/// The gate's tools, a stand-in in the world.
const TOOL: &str = "scripts/gates/l7r-gate.sh";

/// The file T01's builder writes: its work.
const WORK: &str = "rust/flow.rs";

/// The hand-in's message, as `make builder-done MSG=` passes it, its Decisions list the review tier's ask.
const MSG: &str = "900 T01: the flow's work\n\nDecisions: none";

pub(super) struct World {
    _dir: TempDir,
    /// The main checkout, whose `.git` is the common directory.
    pub root: PathBuf,
    pub common: PathBuf,
    /// The coordinator's tree the registry names, detached at the start.
    pub coordinator: PathBuf,
    /// The pool tree 900 T01 holds.
    pub tree: PathBuf,
}

impl World {
    pub fn new(tag: &str) -> Self {
        let dir = TempDir::new(tag);
        let root = dir.join("clone");
        std::fs::create_dir_all(&root).unwrap();
        git(&root, &["init", "-q", "-b", "main"]);
        git(&root, &["config", "user.email", "t@t"]);
        git(&root, &["config", "user.name", "t"]);
        put(&root, &format!("{SPEC}/tasks.md"), TASKS);
        put(&root, &format!("{SPEC}/plan.md"), PLAN);
        put(&root, &format!("{SPEC}/spec.md"), SPEC_MD);
        put(&root, "a.txt", "a\n");
        // the gate's tools a stand-in that passes: the spec lint and the audit register's delta check the staged hand-in asks, the
        // gate's long runs being the only stubs (plan D1)
        std::fs::create_dir_all(root.join("scripts/gates")).unwrap();
        l7r_gate_core::write_executable(&root.join(TOOL), "#!/bin/sh\nexit 0\n");
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", "the flow's start"]);
        let origin = dir.join("origin.git");
        let bare = origin.to_string_lossy().into_owned();
        git(&root, &["init", "-q", "--bare", "-b", "main", &bare]);
        git(&root, &["remote", "add", "origin", &bare]);
        git(&root, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
        git(&root, &["fetch", "-q", "origin", "main"]);
        for r in [STAGING, DEVELOP] {
            git(&root, &["update-ref", r, "HEAD"]);
        }
        let common = root.join(".git");
        let coordinator = crate::layout_world::coordinator_tree(&root);
        let by = l7r_shared::tiers::By {
            why: "the flow test hands in onto staging",
            who: "t",
            utc: "2026-12-13T00:00:00Z",
        };
        let clone = l7r_shared::tiers::clone_of(&common);
        l7r_shared::tiers::set(&clone, l7r_shared::tiers::HAND_IN_BASE, "staged", by).unwrap();
        let tree = dir.join("t01");
        let at = tree.to_string_lossy().into_owned();
        git(&root, &["worktree", "add", "-q", "--detach", &at, STAGING]);
        let mut trees = builder_pool::read_all(&common);
        trees.push(builder_pool::Tree {
            tree: tree.clone(),
            feature: FEATURE.to_owned(),
            tasks: vec!["T01".to_owned()],
            since: String::new(),
        });
        builder_pool::write(&common, &trees).unwrap();
        Self {
            _dir: dir,
            root,
            common,
            coordinator,
            tree,
        }
    }

    pub fn tip(&self, name: &str) -> String {
        git(&self.root, &["rev-parse", name])
    }

    /// T01's builder writes its work and runs `make builder-done T=T01 F=900 MSG=...`: the real hand-in, its variables its own.
    pub fn hand_in(&self) -> Reply {
        put(&self.tree, WORK, "fn flow() {}\n");
        let args = ["T01".to_owned(), FEATURE.to_owned()];
        let var = |name: &str| {
            if name == "MSG" {
                MSG.to_owned()
            } else {
                String::new()
            }
        };
        l7r_gate_land::land::hand_in_with(&args, &self.tree, &var)
    }

    /// One step of the correctness tier, its checks passing and its wait none: the promotion of `staging` onto `develop`.
    pub fn promote(&self) -> bool {
        let checks = vec!["rust-test".to_owned()];
        let tree = |c: &str| snapshot::tree(&self.common, c);
        let make = |_: &Path, target: &str, attempt: &Path| {
            let text = std::fs::read_to_string(attempt).unwrap_or_default();
            std::fs::write(attempt, format!("{text}ran {target}\n")).unwrap();
            0
        };
        let tier = Tier {
            common: &self.common,
            now: &|| 100.0,
            wait_s: 0.0,
            checks: &checks,
            tree: &tree,
            make: &make,
            push: &|_: &Path, _: &str| Err("the flow test pushes nothing to main".to_owned()),
            mirror: &|_: &Path| Ok(()),
            refresh: &|_: &Path| {},
            env: &|_: &str| None,
        };
        snapshot::step(&tier, &mut None).unwrap()
    }

    /// Feature 900's tasks, open and archived, as `rev` holds them.
    pub fn tasks_at(&self, rev: &str) -> String {
        l7r_shared::speckit::tasks::all_text_at(&self.root, rev, FEATURE)
    }

    /// Whether `rev` holds `task` ticked and archived, no open line of it left in tasks.md.
    pub fn ticked_at(&self, rev: &str, task: &str) -> bool {
        let open = git(&self.root, &["show", &format!("{rev}:{SPEC}/tasks.md")]);
        let still = open
            .lines()
            .any(|l| l7r_shared::speckit::tasks::line_id(l) == Some(task));
        !still && l7r_shared::speckit::tasks::archived(&self.tasks_at(rev), task)
    }

    /// The paths commit `rev` changes against its first parent.
    pub fn changed(&self, rev: &str) -> Vec<String> {
        let names = git(
            &self.root,
            &["diff", "--name-only", &format!("{rev}^"), rev],
        );
        names.lines().map(str::to_owned).collect()
    }
}

/// A hand-in that ended with its commit: exit 0.
fn handed(said: &Reply) {
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
}

/// The world's own pieces, green today: the hand-in moves `staging` by one commit holding the work, and the promotion moves `develop`
/// to it - what every case after builds on.
#[test]
fn the_world_hands_in_onto_staging_and_promotes_onto_develop() {
    let w = World::new("flow-world");
    let was = w.tip(STAGING);
    handed(&w.hand_in());
    let tip = w.tip(STAGING);
    assert_eq!(w.tip(&format!("{tip}^")), was);
    let changed = w.changed(&tip);
    assert!(changed.contains(&WORK.to_owned()), "{changed:?}");
    assert!(w.promote());
    let develop = w.tip(DEVELOP);
    let holds = ["merge-base", "--is-ancestor", &tip, &develop];
    assert_eq!(git(&w.root, &holds), "");
}
