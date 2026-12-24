// The flow test's world: a checkout with a bare origin, `main`, `staging` and `develop` at one commit holding feature 900's spec.md,
// tasks.md and plan.md, the coordinator's tree named in the registry with the knob `hand-in-base` at `staged`, and one pool tree held by
// 900 T01, handed out at `staging`'s tip as a handout leaves it. What runs is real: the hand-in is `land --hand-in` itself
// (`l7r_gate_land::hand_in_with`, `make builder-done`'s own run), the promotion the correctness tier's step (`crate::snapshot::step`), the
// landing in the lane's tree the lane's `make land` (`l7r_gate_land::land_with` with its variables), main merged back the tier's next step,
// and the ejection `eject_revert::eject`. The stand-ins are the gate's tools, the checks and gates, which pass, and the push script.

use std::path::{Path, PathBuf};

use l7r_base::builder_pool;
use l7r_base::tempdir::TempDir;
use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::Reply;

use crate::snapshot::{self, Tier};

mod archive_rollover;
mod bisect;
mod briefing;
mod claims_owed;
mod closing;
mod cut_call;
mod dispatch;
mod draft;
mod eject;
mod ends;
mod filed_red;
mod filing;
mod fix;
mod fixup_merge;
mod hand_in;
mod hand_in_build;
mod hand_in_green;
mod held_idle;
mod held_out;
mod host_red;
// promotion's runner starts the pool's builders at `staged`
mod in_promotion;
mod landing;
mod last_check;
mod light;
mod lock_wait;
mod merge_back;
mod moved;
mod onto_staging;
mod parked;
mod priority;
mod promotion;
mod relaid;
mod repair;
mod replay;
mod restart;
mod rows_again;
mod run_dry;
mod run_repair;
mod run_stop;
mod soft_cap;
mod stop_one;
// a stopped builder's task briefed again first
mod stopped;
mod stray;
mod tick;
mod unreviewed;
mod withdrawn;

const STAGING: &str = "refs/heads/staging";
const DEVELOP: &str = "refs/heads/develop";

// The feature every case hands in under, and its spec directory.
const FEATURE: &str = "900";
const SPEC: &str = "specs/900-flow";

// The feature's open tasks: T01 the one handed in, T02 left open, so T01's tick never closes the feature.
const TASKS: &str = "# Tasks - feature 900, the flow test's feature\n\n## Tasks\n\n\
- [ ] T01 [kind: mechanism/tooling] the flow's first task\n      research: rendering\n\
- [ ] T02 [kind: mechanism/tooling] the flow's second task\n      research: rendering\n";

// The feature's spec, reviewed FAITHFUL, so that a filing onto `staging` does not hold its directory back.
const SPEC_MD: &str =
    "# Feature 900\n\n**Status**: Draft\n**Affects**: tooling\n\n## Review history\n\n- Round 1: spec-fidelity FAITHFUL.\n";

// The feature's plan: no decision and no task section, so no tick asks a plan review of it.
const PLAN: &str = "# Plan - feature 900, the flow test's feature\n";

// The gate's tools, a stand-in in the world.
const TOOL: &str = "scripts/gates/l7r-gate.sh";

// The file T01's builder writes: its work, outside the engine's paths, so the landing asks no work-budget review of it.
const WORK: &str = "notes/flow.txt";

// The hand-in's message, as `make builder-done MSG=` passes it, its Decisions list the review tier's ask.
const MSG: &str = "900 T01: the flow's work\n\nDecisions: none";

pub(super) struct World {
    _dir: TempDir,
    // The main checkout, whose `.git` is the common directory.
    pub root: PathBuf,
    pub common: PathBuf,
    // The coordinator's tree the registry names, detached at the start.
    pub coordinator: PathBuf,
    // The pool tree 900 T01 holds.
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
        // the gate's tools a stand-in that passes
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
        let coordinator = l7r_gate_core::ci::layout_world::coordinator_tree(&root);
        let by = l7r_lane::tiers::By {
            why: "the flow test hands in onto staging",
            who: "t",
            utc: "2026-12-13T00:00:00Z",
        };
        let clone = l7r_lane::tiers::clone_of(&common);
        l7r_lane::tiers::set(&clone, l7r_lane::tiers::HAND_IN_BASE, "staged", by).unwrap();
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

    // T01's builder writes its work and runs `make builder-done T=T01 F=900 MSG=...`: the real hand-in, its variables its own.
    pub fn hand_in(&self) -> Reply {
        self.hand_in_guarded("")
    }

    // [`World::hand_in`] with `GUARD=` given: a hand-in whose work edits a guard file (the Makefile).
    pub fn hand_in_guarded(&self, guard: &str) -> Reply {
        put(&self.tree, WORK, "the flow's work\n");
        let args = ["T01".to_owned(), FEATURE.to_owned()];
        let var = |name: &str| match name {
            "MSG" => MSG.to_owned(),
            "GUARD" => guard.to_owned(),
            _ => String::new(),
        };
        l7r_gate_land::hand_in_with(&args, &self.tree, &var)
    }

    // One step of the correctness tier, its checks passing and its wait none: the promotion of `staging` onto `develop`.
    pub fn promote(&self) -> bool {
        self.promote_by(&|_, _| 0)
    }

    // [`World::promote`], `during` run while the snapshot's check runs.
    pub fn promote_during(&self, during: &dyn Fn()) -> bool {
        self.promote_by(&|_, _| {
            during();
            0
        })
    }

    // [`World::promote`], each check's exit `code`'s of the tier's tree and the target: for a red, and for what happens during one.
    pub fn promote_by(&self, code: &dyn Fn(&Path, &str) -> i32) -> bool {
        self.promote_saying(&|tree, target| (code(tree, target), String::new()))
    }

    // [`World::promote_by`], each check's exit and what its run prints: the failing tests a red names.
    pub fn promote_saying(&self, code: &dyn Fn(&Path, &str) -> (i32, String)) -> bool {
        self.promote_check("rust-test", code)
    }

    // [`World::promote_saying`] with `check` the tier's one check: a hook suite's red cases are read from its own target's output.
    pub fn promote_check(&self, check: &str, code: &dyn Fn(&Path, &str) -> (i32, String)) -> bool {
        let checks = vec![check.to_owned()];
        let tree = |c: &str| snapshot::tree(&self.common, c);
        let make = |tree: &Path, target: &str, attempt: &Path| {
            let text = std::fs::read_to_string(attempt).unwrap_or_default();
            let (exit, said) = code(tree, target);
            std::fs::write(attempt, format!("{text}ran {target}\n{said}")).unwrap();
            exit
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
        let stepped = snapshot::step(&tier, &mut None).unwrap();
        // the seams the promotion leaves unasked answer as the flow has them: no push to main, a mirror that holds, no knob set
        assert!((tier.push)(&self.root, "main").is_err());
        assert_eq!((tier.mirror)(&self.root), Ok(()));
        assert_eq!((tier.env)("LANE_RUN_RETRY_S"), None);
        stepped
    }

    // Feature 900's tasks, open and archived, as `rev` holds them.
    pub fn tasks_at(&self, rev: &str) -> String {
        l7r_records::features::tasks::all_text_at(&self.root, rev, FEATURE)
    }

    // Whether `rev` holds `task` ticked and archived, no open line of it left in tasks.md.
    pub fn ticked_at(&self, rev: &str, task: &str) -> bool {
        let open = git(&self.root, &["show", &format!("{rev}:{SPEC}/tasks.md")]);
        let still = open
            .lines()
            .any(|l| l7r_records::features::tasks::line_id(l) == Some(task));
        !still && l7r_records::features::tasks::archived(&self.tasks_at(rev), task)
    }

    // The paths commit `rev` changes against its first parent.
    pub fn changed(&self, rev: &str) -> Vec<String> {
        let names = git(
            &self.root,
            &["diff", "--name-only", &format!("{rev}^"), rev],
        );
        names.lines().map(str::to_owned).collect()
    }

    // The review ledger's month files as `rev` holds them, one after another.
    pub fn ledger_at(&self, rev: &str) -> String {
        let dir = l7r_records::ledger::folder::DIR;
        let names = git(
            &self.root,
            &["ls-tree", "--name-only", rev, &format!("{dir}/")],
        );
        names
            .lines()
            .map(|f| git(&self.root, &["show", &format!("{rev}:{f}")]))
            .collect::<Vec<_>>()
            .join("\n")
    }

    // T01's plan review, as its builder's review leaves it: the pass logged in the common directory's `check-passes.jsonl` (the
    // guards' `checks::passes`, at the agent's return) and its CLEAR recorded in the pool tree's `plan-review.json` (`make
    // plan-verdict`), the same day - so the review ledger owes its row (`reviews`' `ledger-owed --write-plan-reviews`).
    pub fn review_t01(&self) {
        let pass = serde_json::json!({"date": "2026-12-13", "check": "spec-fidelity", "agent": "flow-t01",
            "subject": "MODE 4: PLAN REVIEW of one task's section - feature 900-flow, task T01 (the flow's first task)",
            "segment": 0, "wall": "5 s", "tokens": "1k in (0k cached) / 0.5k out"});
        put(&self.common, "check-passes.jsonl", &format!("{pass}\n"));
        let record = serde_json::json!({"feature": "900-flow",
            "tasks": {"T01": {"verdict": "CLEAR", "reviewed": "2026-12-13"}}});
        put(
            &self.tree,
            &format!("{SPEC}/plan-review.json"),
            &format!("{record}\n"),
        );
    }

    // The coordinator's filing onto `staging` (a stand-in for `make file-staged`'s by-ref filing): one commit on `staging`'s tip changing
    // feature 900's tasks.md by `edit` and rolling it over into its parts past the md-size bar as the filing does (`tasks_parts::write`),
    // made in a scratch tree and `staging` moved to it.
    pub fn file_tasks(&self, edit: &dyn Fn(&str) -> String) {
        let filing = self.root.parent().unwrap().join("filing");
        let at = filing.to_string_lossy().into_owned();
        git(
            &self.root,
            &["worktree", "add", "-q", "--detach", &at, STAGING],
        );
        let path = format!("{SPEC}/tasks.md");
        let text = std::fs::read_to_string(filing.join(&path)).unwrap();
        put(&filing, &path, &edit(&text));
        l7r_records::features::archive::tasks_parts::write(&filing.join(SPEC)).unwrap();
        git(&filing, &["add", "-A"]);
        git(
            &filing,
            &["commit", "-qm", "900: its tasks filed (make file-staged)"],
        );
        let to = git(&filing, &["rev-parse", "HEAD"]);
        git(&self.root, &["update-ref", STAGING, &to]);
        git(&self.root, &["worktree", "remove", "--force", &at]);
    }

    // Each task id `rev` holds on more than one line of feature 900's tasks, open or archived (`l7r_records::features::tasks::taken`, which
    // the spec lint and the correctness tier's taken-ids check read too).
    pub fn taken_at(&self, rev: &str) -> Vec<String> {
        l7r_records::features::tasks::taken(&self.tasks_at(rev))
    }

    // The lane's tree, `.worktrees/land` beside the coordinator's, named the lane's in the registry: made at `origin/main` the first
    // time it is asked, as `make builder-tree-adopt` leaves it.
    pub fn lane(&self) -> PathBuf {
        let lane = self.root.join(l7r_base::layout::WORKTREES).join("land");
        if !lane.exists() {
            let at = lane.to_string_lossy().into_owned();
            git(
                &self.root,
                &["worktree", "add", "-q", "--detach", &at, "origin/main"],
            );
            let mut trees = builder_pool::read_all(&self.common);
            trees.push(builder_pool::Tree {
                tree: lane.clone(),
                feature: String::new(),
                tasks: vec![builder_pool::LANE.to_owned()],
                since: String::new(),
            });
            builder_pool::write(&self.common, &trees).unwrap();
        }
        lane
    }

    // The lane's snapshot batch lands `develop`'s tip, as the lane's `lane_snapshot/src/run/snapshot.rs` does it: the candidate the lane's
    // tree brought to `origin/main` with `develop` merged in (a fast-forward, `develop` holding main), the real landing run there as the
    // lane's `make land` runs it under `L7R_LANE_BATCH` - its gates stand-ins that pass - and its push, `sync-with-main.sh done`, run by
    // [`World::push`] where the landing asked for it.
    pub fn land(&self) -> Reply {
        self.land_as(FEATURE, "T01", SPEC)
    }

    // [`World::land`] of `feature`'s `task`, its spec directory `spec`: for a task moved into a successor.
    pub fn land_as(&self, feature: &str, task: &str, spec: &str) -> Reply {
        let lane = self.lane();
        git(&lane, &["fetch", "-q", "origin"]);
        git(&lane, &["checkout", "-q", "--detach", "origin/main"]);
        git(&lane, &["merge", "-q", "--ff-only", DEVELOP]);
        let args = [feature.to_owned(), task.to_owned()];
        let slug = spec.trim_start_matches("specs/");
        let vars = [
            ("SPECIFY_FEATURE", slug),
            ("SPECIFY_FEATURE_DIRECTORY", spec),
            ("L7R_LANE_BATCH", "lane-1"),
            ("L7R_LAND_ALONE", "1"),
            ("SYNC_BACKUP", "off"),
        ];
        let note = format!("{feature} {task}: the flow's work - landed by the lane, batch lane-1");
        let said = l7r_gate_land::land_with(&args, &lane, &note, &vars, &self.tools());
        let asked = std::fs::read_to_string(self.pushes()).unwrap_or_default();
        if asked.lines().any(|l| l == "done") {
            Self::push(&lane);
        }
        git(&self.root, &["fetch", "-q", "origin"]);
        said
    }

    // `sync-with-main.sh`'s `push_cmd` in the lane's tree, its gate runs left out (each a stand-in that passes). The push writes no ledger
    // row of its own, so the world asks its ledger check - `ledger-owed --refuse`, as the push's `push-checks` row asks it, in process as
    // the landing asks the ledger - over the tree it pushes: a row the hand-in should have carried and did not fails the world. It then
    // finds the tree clean and pushes HEAD to main.
    fn push(lane: &Path) {
        use l7r_gate_reviews::reviews::ledger_passes::{cli, Env};
        let ledger = lane.join(l7r_records::ledger::folder::DIR);
        let ledger = ledger.to_string_lossy().into_owned();
        let mut env = Env::of_process();
        if std::env::var_os("L7R_GATE_TREE").is_none() {
            env.tree = lane.to_path_buf();
        }
        env.cwd = lane.to_path_buf();
        let args = ["--ledger".to_owned(), ledger, "--refuse".to_owned()];
        let checked = cli(&args, &env);
        assert_eq!(checked.code, 0, "{}{}", checked.stdout, checked.stderr);
        // nothing the landing wrote is left uncommitted in the tree it pushes
        assert_eq!(git(lane, &["status", "--porcelain"]), "");
        git(lane, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
    }

    // The file `sync-with-main.sh`'s stand-in logs each call's first argument to.
    fn pushes(&self) -> PathBuf {
        self.root.parent().unwrap().join("tools/pushes")
    }

    // The script a case stands in for the landing's gate binary with ([`World::push_checks`]), where it does.
    fn own_push_checks(&self) -> PathBuf {
        self.root.parent().unwrap().join("push-checks.sh")
    }

    // `script` stands in for the gate binary each landing after it runs, its `push-checks` with it.
    pub fn push_checks(&self, script: &str) {
        std::fs::write(self.own_push_checks(), script).unwrap();
    }

    // The gate tree's `scripts/` the landing runs: each gate a stand-in that passes, and `sync-with-main.sh` one that logs its
    // call for [`World::push`] to run after.
    fn tools(&self) -> PathBuf {
        let scripts = self.root.parent().unwrap().join("tools/scripts");
        std::fs::create_dir_all(scripts.join("gates")).unwrap();
        for gate in GATES {
            l7r_gate_core::write_executable(
                &scripts.join("gates").join(gate),
                "#!/bin/sh\nexit 0\n",
            );
        }
        if let Ok(own) = std::fs::read_to_string(self.own_push_checks()) {
            l7r_gate_core::write_executable(&scripts.join("gates").join(GATES[0]), &own);
        }
        let push = format!("#!/bin/sh\necho \"$1\" >> '{}'\n", self.pushes().display());
        l7r_gate_core::write_executable(&scripts.join("sync-with-main.sh"), &push);
        scripts
    }
}

// The gates the landing runs from its tools' `scripts/gates/`.
const GATES: [&str; 5] = [
    "l7r-gate.sh",
    "entry-gate.sh",
    "claims-gate.sh",
    "review-gate.sh",
    "plan-gate.sh",
];

// A hand-in that ended with its commit: exit 0.
fn handed(said: &Reply) {
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
}

// The world's own pieces: the hand-in moves `staging` by one commit holding the work, and the promotion moves `develop` to it, which every
// other case builds on.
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
