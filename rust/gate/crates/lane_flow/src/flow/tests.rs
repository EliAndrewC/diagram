// PROCESS: FLOW_TEST_EXTENDED_WITH_LANE.steps_run_for_real
// The flow test's world: a checkout with a bare origin, `main`, `staging` and `develop` at one commit holding feature 900's spec.md,
// tasks.md and plan.md, the coordinator's tree named in the registry, and one pool tree held by
// 900 T01, handed out at `staging`'s tip as a handout leaves it. What runs is real: the hand-in is `land --hand-in` itself
// (`karo_gate_land::hand_in_with`, `make builder-done`'s own run), the promotion the correctness tier's step (`crate::snapshot::step`), the
// landing in the lane's tree the lane's `make land` (`karo_gate_land::land_with` with its variables), main merged back the tier's next step,
// and the ejection `eject_revert::eject`. The stand-ins are the gate's tools, the checks and gates, which pass, and the push script.

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_core::Reply;
use karo_os::tempdir::TempDir;
use karo_text::builder_pool;

use crate::snapshot::{self, Tier};

mod accepted;
mod again;
mod archive_rollover;
mod bisect;
mod briefing;
mod built_times;
mod built_waits;
mod busy_day;
mod category;
mod claims_owed;
mod closing;
mod complaints;
mod copies;
mod cut_call;
mod desk;
mod develop_fix;
mod direct;
mod dispatch;
mod domain;
mod draft;
mod eject;
mod eject_lists;
mod ends;
mod filing;
mod fix;
mod fixup_merge;
mod fixup_owner;
mod halves;
mod hand_fix;
mod hand_fix_filed;
mod hand_in;
mod hand_in_build;
mod hand_in_green;
mod hand_in_red;
mod hand_moved;
mod held_idle;
mod held_place;
mod host_red;
mod keyed;
mod knob;
mod process_change;
// promotion's runner starts the pool's builders
mod in_promotion;
mod kept;
mod last_check;
mod later_red;
mod ledger_rows;
mod light;
mod lock_wait;
mod look;
mod looks;
mod measured;
mod mend;
mod merge_back;
mod misses;
mod moved;
mod new_files;
mod old_base_row;
mod old_history;
mod one_id;
mod onto_staging;
mod order;
mod others_files;
mod owed_pass;
mod own_home;
mod own_red;
mod pace;
mod priority;
mod promotion;
mod prose;
mod refused;
mod relaid;
mod repair;
mod replay;
mod rows_again;
mod rule_alone;
mod run_dry;
mod run_stop;
mod shared_red;
mod shelved;
mod soft_cap;
mod spec_cycle;
// a small speed-up, its sum and the judge of it
mod speed_sum;
// `specs/` moved, a day's work after it, and the move undone
mod standalone;
// the world's repository, made once
mod start;
mod step_reader;
mod stood_before;
// a stopped builder's task briefed again first
mod stopped;
mod stray;
mod third_run;
mod tick;
mod tick_lookup;
mod tip_beside;
mod too_early;
mod trial;
mod unnamed_stop;
mod waits;
mod watched;
mod withdrawn;
mod withdrawn_unbuilt;

// `make lane <args>` as asked from `cwd`, through the command's own door, with no knobs and no binary to start.
fn ask(args: &[&str], cwd: &Path) -> Reply {
    let words: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    crate::lane::cli(&words, cwd, Path::new("/no/such/karo-gate"), &|_| None)
}

const STAGING: &str = "refs/heads/staging";
const DEVELOP: &str = "refs/heads/develop";

// The feature every case hands in under, and its spec directory.
const FEATURE: &str = "900";
const SPEC: &str = "specs/open/features/900-flow";

// The feature's open tasks: T01 the one handed in, T02 left open, so T01's tick never closes the feature.
const TASKS: [&str; 2] = [
    "T01 [kind: mechanism/tooling] the flow's first task",
    "T02 [kind: mechanism/tooling] the flow's second task",
];

// The feature's `tasks.md`, which holds no task: each is a file of its own.
const TASKS_MD: &str = "# Tasks - feature 900, the flow test's feature\n\n## Tasks\n";

// The feature's spec, reviewed FAITHFUL, so that a filing onto `staging` does not hold its directory back.
const SPEC_MD: &str =
    "# Feature 900\n\n**Status**: Draft\n**Affects**: tooling\n\n## Review history\n\n- Round 1: spec-fidelity FAITHFUL.\n";

// The feature's plan: no decision and no task section, so no tick asks a plan review of it.
// Its price stands, or the runner asks the session for one (`dispatch::run::priced`).
const PLAN: &str = "# Plan - feature 900, the flow test's feature\n\n**Price**: 9 points, told 2026-12-01T00:00Z\n";

// The gate's tools, a stand-in in the world.
const TOOL: &str = "scripts/gates/karo-gate.sh";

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

// T02's title changed to `title` in the tree `tree`.
fn retitled(tree: &Path, title: &str) {
    let path = tree.join(karo_gate_core::ci::fixtures::task_file(SPEC, "T02"));
    karo_records::features::task_view::set_field(&path, "title", title).unwrap();
}

// What a feature's close check owes, as the gate's programs hand it to the state rule at their start (`close_owed`).
fn close_owed(dir: &Path) -> Result<Vec<String>, String> {
    karo_gate_cohort::close_check::owed(dir, karo_gate_task_base::project::close_owed)
}

// The project's program `name` of its list `kind`, on `staging` and in `w`'s tree: a shell script beside the clone.
fn listed(w: &World, (kind, name): (&str, &str), script: &str) {
    let at = w.root.parent().unwrap().join(format!("{name}.sh"));
    std::fs::write(&at, script).unwrap();
    let line = format!("{name} = \"sh {}\"\n", at.display());
    let list = format!(".settings/project/{kind}.toml");
    put(&w.tree, &list, &line);
    git(&w.tree, &["add", "-A"]);
    git(&w.tree, &["commit", "-qm", "the project's list"]);
    let tip = git(&w.tree, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &tip]);
}

impl World {
    pub fn new(tag: &str) -> Self {
        karo_records::features::ask_close_check(close_owed);
        let dir = TempDir::new(tag);
        start::write_to(dir.path());
        let root = dir.join("clone");
        let common = root.join(".git");
        let coordinator = karo_gate_core::ci::layout_world::coordinator_of(&root);
        let tree = dir.join("t01");
        Self {
            _dir: dir,
            root,
            common,
            coordinator,
            tree,
        }
    }

    // The home its landings and filings are given, whose transcripts are the world's own.
    pub fn home(&self) -> PathBuf {
        self.common.join("home")
    }

    pub fn tip(&self, name: &str) -> String {
        git(&self.root, &["rev-parse", name])
    }

    // The coordinator's own commits that `staging` lacks, fixes made by hand, given their answers as `make hand-fix` keeps them.
    pub fn answered(&self) {
        let own = format!("{STAGING}..HEAD");
        for id in git(&self.coordinator, &["rev-list", "--no-merges", &own]).lines() {
            let row = serde_json::json!({ "commit": id });
            put(
                &self.common,
                &format!("karo-hand-fixes/{id}.json"),
                &row.to_string(),
            );
        }
    }

    // Review-tier `builder`: a task's tick asks its plan review.
    pub fn review_by_builder(&self) {
        let by = karo_lane::tiers::By {
            why: "the flow test asks the plan review",
            who: "t",
            utc: "2026-12-14T00:00:00Z",
        };
        let clone = karo_lane_facts::knobs::clone_of(&self.common);
        let set = |knob, to| karo_lane::tiers::set(&clone, knob, to, by).unwrap();
        set(karo_lane_facts::knobs::REVIEW_TIER, "builder");
        // the lot takes every task, whatever a flow numbers its own
        set(karo_lane_facts::knobs::RULE_JUDGED_ONE_IN, "1");
    }

    // The verdict of `rule-check` on `task`, whose section in the feature at `spec` holds no answer and whose file names no rule.
    pub fn rule_judged(&self, spec: &str, task: &str) {
        use karo_records::features::review_record::{store, value, RULES, RULE_CHECK};
        let dir = self.tree.join(spec);
        let was = value(&dir).unwrap_or_default();
        let mut now = was.clone();
        now[RULES][task] = serde_json::json!({"answers_sha256": karo_base::sha256::hex(b"\n"), "declared": RULE_CHECK, "verdict": "CLEAR", "reviewed": "2026-12-28"});
        store(&dir, &was, &now).unwrap();
    }

    // T01's builder writes its work and runs `make builder-done T=T01 F=900 MSG=...`: the real hand-in, its variables its own.
    pub fn hand_in(&self) -> Reply {
        put(&self.tree, WORK, "the flow's work\n");
        let args = ["T01".to_owned(), FEATURE.to_owned()];
        let var = |name: &str| match name {
            "MSG" => MSG.to_owned(),
            _ => String::new(),
        };
        karo_gate_land::hand_in_with(&args, &self.tree, &var)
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
        self.promote_checks(&[check.to_owned()], code)
    }

    // [`World::promote_check`] with `checks` the tier's.
    pub fn promote_checks(
        &self,
        checks: &[String],
        code: &dyn Fn(&Path, &str) -> (i32, String),
    ) -> bool {
        self.promote_with(checks, code, None)
    }

    // [`World::promote_checks`] with the tier's `second` tree.
    pub fn promote_with(
        &self,
        checks: &[String],
        code: &dyn Fn(&Path, &str) -> (i32, String),
        second: Option<snapshot::Second>,
    ) -> bool {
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
            checks,
            tree: &tree,
            make: &make,
            push: &|_: &Path, _: &str| Err("the flow test pushes nothing to main".to_owned()),
            mirror: &|_: &Path| Ok(()),
            refresh: &|_: &Path| {},
            env: &|_: &str| None,
            second,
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
        karo_records::features::tasks::all_text_at(&self.root, rev, FEATURE)
    }

    // Whether `rev` holds `task` finished, no open file of it left.
    pub fn ticked_at(&self, rev: &str, task: &str) -> bool {
        let at = karo_records::features::spec_dir::rel_at(&self.root, rev, FEATURE);
        let open = karo_gate_core::ci::fixtures::task_file(&at, task);
        let still = !git(&self.root, &["ls-tree", "--name-only", rev, &open]).is_empty();
        !still && karo_records::features::tasks::archived(&self.tasks_at(rev), task)
    }

    // What the hand-ins ended, by the rows of the pool's log that the sampler reads (`usage_log/handed.rs`).
    pub fn ended(&self) -> Vec<String> {
        let log = std::fs::read_to_string(self.common.join(karo_text::names::POOL_LOG));
        let log = log.unwrap_or_default();
        let rows = log.lines().map(|l| serde_json::from_str(l).unwrap());
        rows.filter(|r: &serde_json::Value| {
            ["done", "withdrawn"].contains(&r["event"].as_str().unwrap_or_default())
        })
        .map(|r| r["detail"].as_str().unwrap_or_default().to_owned())
        .collect()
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
        let dir = karo_records::ledger::folder::DIR;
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
    // guards' `checks::passes`, at the agent's return) and its CLEAR recorded outside git (`make plan-verdict`), the same day - so the review ledger owes its row (`reviews`' `ledger-owed --write-plan-reviews`).
    pub fn review_t01(&self) {
        let pass = serde_json::json!({"date": "2026-12-13", "check": "spec-fidelity", "agent": "flow-t01",
            "subject": "MODE 4: PLAN REVIEW of one task's section - feature 900-flow, task T01 (the flow's first task)",
            "segment": 0, "wall": "5 s", "tokens": "1k in (0k cached) / 0.5k out"});
        put(&self.common, "check-passes.jsonl", &format!("{pass}\n"));
        let record = serde_json::json!({"feature": "900-flow",
            "tasks": {"T01": {"verdict": "CLEAR", "reviewed": "2026-12-13"}}});
        let dir = self.tree.join(SPEC);
        karo_records::features::review_record::store(&dir, &serde_json::json!({}), &record)
            .unwrap();
    }

    // The coordinator's filing onto `staging` (a stand-in for `make file-staged`'s by-ref filing): one commit on `staging`'s tip changing
    // feature 900's tasks as `edit` does in the scratch tree it is given, `staging` moved to it.
    pub fn file_tasks(&self, edit: &dyn Fn(&Path)) {
        let filing = self.root.parent().unwrap().join("filing");
        let at = filing.to_string_lossy().into_owned();
        git(
            &self.root,
            &["worktree", "add", "-q", "--detach", &at, STAGING],
        );
        edit(&filing);
        git(&filing, &["add", "-A"]);
        git(
            &filing,
            &["commit", "-qm", "900: its tasks filed (make file-staged)"],
        );
        let to = git(&filing, &["rev-parse", "HEAD"]);
        git(&self.root, &["update-ref", STAGING, &to]);
        git(&self.root, &["worktree", "remove", "--force", &at]);
    }

    // Each task id `rev` holds on more than one line of feature 900's tasks, open or archived (`karo_records::features::tasks::taken`, which
    // the spec lint and the correctness tier's taken-ids check read too).
    pub fn taken_at(&self, rev: &str) -> Vec<String> {
        karo_records::features::tasks::taken(&self.tasks_at(rev))
    }

    // The lane's tree, `.worktrees/land` beside the coordinator's, named the lane's in the registry: made at `origin/main` the first
    // time it is asked, as `make builder-tree-adopt` leaves it.
    pub fn lane(&self) -> PathBuf {
        let lane = self.root.join(karo_text::layout::WORKTREES).join("land");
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
    // lane's `make land` runs it under `KARO_LANE_BATCH` - its gates stand-ins that pass - and its push, `sync-with-main.sh done`, run by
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
        let home = self.home().display().to_string();
        let slug = spec.rsplit('/').next().unwrap_or_default();
        let vars = [
            ("SPECIFY_FEATURE", slug),
            ("SPECIFY_FEATURE_DIRECTORY", spec),
            ("KARO_LANE_BATCH", "lane-1"),
            ("KARO_LAND_ALONE", "1"),
            ("SYNC_BACKUP", "off"),
            ("HOME", &home),
        ];
        let note = format!("{feature} {task}: the flow's work - landed by the lane, batch lane-1");
        let said = karo_gate_land::land_with(&args, &lane, &note, &vars, &self.tools());
        let asked = std::fs::read_to_string(self.pushes()).unwrap_or_default();
        if asked.lines().any(|l| l == "done") {
            Self::push(&lane, &home);
        }
        git(&self.root, &["fetch", "-q", "origin"]);
        said
    }

    // `sync-with-main.sh`'s `push_cmd` in the lane's tree, its gate runs left out (each a stand-in that passes). The push writes no ledger
    // row of its own, so the world asks its ledger check - `ledger-owed --refuse`, as the push's `push-checks` row asks it, in process as
    // the landing asks the ledger - over the tree it pushes: a row the hand-in should have carried and did not fails the world. It then
    // finds the tree clean and pushes HEAD to main.
    fn push(lane: &Path, home: &str) {
        use karo_gate_review_ledger::reviews::ledger_passes::{cli, Env};
        let ledger = lane.join(karo_records::ledger::folder::DIR);
        let ledger = ledger.to_string_lossy().into_owned();
        let args = ["--ledger".to_owned(), ledger, "--refuse".to_owned()];
        let checked = cli(&args, &Env::in_tree(lane, home));
        assert_eq!(checked.code, 0, "{}{}", checked.stdout, checked.stderr);
        // nothing the landing wrote is left uncommitted in the tree it pushes
        assert_eq!(git(lane, &["status", "--porcelain"]), "");
        git(lane, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
    }

    // The file `sync-with-main.sh`'s stand-in logs each call's first argument to.
    fn pushes(&self) -> PathBuf {
        self.root.parent().unwrap().join("tools/pushes")
    }

    // The gate tree's `scripts/` the landing runs: each gate a stand-in that passes, and `sync-with-main.sh` one that logs its
    // call for [`World::push`] to run after.
    fn tools(&self) -> PathBuf {
        let scripts = self.root.parent().unwrap().join("tools/scripts");
        std::fs::create_dir_all(scripts.join("gates")).unwrap();
        for &gate in GATES {
            karo_gate_core::write_executable(
                &scripts.join("gates").join(gate),
                "#!/bin/sh\nexit 0\n",
            );
        }
        let push = format!("#!/bin/sh\necho \"$1\" >> '{}'\n", self.pushes().display());
        karo_gate_core::write_executable(&scripts.join("sync-with-main.sh"), &push);
        scripts
    }
}

// The gates the landing runs from its tools' `scripts/gates/`.
const GATES: &[&str] = &[
    "karo-gate.sh",
    "entry-gate.sh",
    "claims-gate.sh",
    "review-gate.sh",
    "plan-gate.sh",
];

// A hand-in that ended with its commit: exit 0.
fn handed(said: &Reply) {
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
}
