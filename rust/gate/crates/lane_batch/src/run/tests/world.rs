// THE WORLD A BATCH RUN IS TESTED IN (476 T35, out of `tests.rs` for its size): the stand-in `make land`, `make carry` and
// `make arbiter-ask` of the clone's Makefile, and [`world`], which makes the scratch world in the develop branch layout.

use super::*;

// The gate's red test of the crate `lib/two`, as `make done` writes it in the lane's tree (`@T@` and `@TREE@` the stand-in's): one
// whole line, its newline its own (461 T199: without it a later attempt's line of the same batch was glued onto this one in the
// event log and never read, so a test asserting a later run's red read it green unless the test added the newline itself).
pub(super) const PHASE: &str = concat!(
    r#"{"ev":"Phase","src":"rust","step":"test","t0":"@T@","t1":"@T@","code":101,"clone":"@TREE@","crates":["lib/two"]}"#,
    "\n"
);

// A task's `phase-<task>` file in the common directory: its line written to the feature's event log as the checks write theirs,
// stamped now and in the tree the landing runs in, and the landing red; a `kill` file: `make` itself killed, so no exit code; a
// `refuse` file: the first pass's refusal, its text printed and the landing red (with `refuse-once`, at the first attempt alone); a
// `refuse-<task>` file: that refusal wherever the set holds the task; a `tick` file: the task it names ticked on `origin/main` by
// hand from the clone, once, as the attempt runs (461 T79: a task landed from another commit mid-batch); a tracked
// `specs/<feature>/archive/refuse.md` in the tree: its text the first pass's refusal, the landing red (465 T11: a spec defect the
// tree itself holds, so a tree that drops the file passes).
pub(super) const RED_LINES: &str = concat!(
    "\t",
    r#"@for f in specs/*/archive/refuse.md; do if [ -f "$$f" ]; then cat "$$f"; exit 1; fi; done"#,
    "\n",
    "\t",
    r#"@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f "$$c/tick" ]; then t=$$(cat "$$c/tick"); rm "$$c/tick"; sed -i "s/^- \[ \] $$t /- [x] $$t /" "$$c/../.worktrees/coordinator/specs/461-x/tasks.md"; git -C "$$c/../.worktrees/coordinator" commit -qam "461-x: $$t ticked by hand"; git -C "$$c/../.worktrees/coordinator" push -q origin HEAD:main; fi"#,
    "\n\t",
    r#"@c=$$(git rev-parse --path-format=absolute --git-common-dir); fail=; for t in $(T); do if [ -f "$$c/phase-$$t" ]; then mkdir -p "$$c/l7r-events"; now=$$(date -u +%Y-%m-%dT%H:%M:%S.%N | cut -c1-23)Z; sed "s|@TREE@|$$(pwd)|; s|@T@|$$now|g" "$$c/phase-$$t" >> "$$c/l7r-events/$$SPECIFY_FEATURE.jsonl"; fail=1; fi; done; [ -z "$$fail" ]"#,
    "\n\t",
    r#"@if [ -f "$$(git rev-parse --git-common-dir)/kill" ]; then kill -9 $$PPID; fi"#,
    "\n\t",
    r#"@c=$$(git rev-parse --git-common-dir); if [ -f "$$c/refuse" ]; then cat "$$c/refuse"; if [ -f "$$c/refuse-once" ]; then rm "$$c/refuse" "$$c/refuse-once"; fi; exit 1; fi"#,
    "\n\t",
    r#"@c=$$(git rev-parse --git-common-dir); for t in $(T); do if [ -f "$$c/refuse-$$t" ]; then cat "$$c/refuse-$$t"; exit 1; fi; done"#,
    "\n"
);

// A `push-fail` file in the common directory: the push fails after a green gate, as the landing's own push says it (`land: the
// push failed (exit 1) - ...`, `land.rs`); with `push-fail-once`, at the first attempt alone, another writer's commit pushed to
// `origin/main` meanwhile, so only a tree brought to the new main pushes the second time.
pub(super) const PUSH_LINES: &str = concat!(
    "\t",
    r#"@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f "$$c/push-fail" ]; then echo "land: the push failed (exit 1) - its ticks reverted" >&2; if [ -f "$$c/push-fail-once" ]; then rm "$$c/push-fail" "$$c/push-fail-once"; git -C "$$c/../.worktrees/coordinator" commit -q --allow-empty -m other; git -C "$$c/../.worktrees/coordinator" push -q origin HEAD:main; fi; exit 1; fi"#,
    "\n"
);

// A `carry-fails-<sha>` file in the common directory: that commit's carry stops with no conflicting path, as one whose end was not verified; a
// `carry-refused` file (`carry-refused-<sha>`: that commit's carry alone, 461 T156): the carry refuses the lane's tree before it picks
// anything, as the real one does a tree holding unfinished work; a `clash-<sha>` file holding a count: that commit's carries after that many stop in conflict (461 T25), its first file committed
// otherwise in the lane's tree just before the pick.
pub(super) const CARRY_LINES: &str = concat!(
    "\t",
    r#"@if [ -f "$$(git rev-parse --git-common-dir)/carry-fails-$(COMMIT)" ]; then echo 'land: the carry did not end verified' >&2; exit 1; fi"#,
    "\n\t",
    r#"@c=$$(git rev-parse --git-common-dir); if [ -f "$$c/carry-refused" ] || [ -f "$$c/carry-refused-$(COMMIT)" ]; then echo "carry: refused - nothing carried; $$(pwd) holds unfinished work:" >&2; exit 2; fi"#,
    "\n\t",
    r#"@c=$$(git rev-parse --git-common-dir); k="$$c/clash-$(COMMIT)"; if [ -f "$$k" ]; then n=$$(cat "$$k"); if [ "$$n" -gt 0 ]; then echo $$((n-1)) > "$$k"; else f=$$(git diff-tree --no-commit-id --name-only -r $(COMMIT) | head -1); echo clash > "$$f"; git add -A; git commit -qm clash; fi; fi"#,
    "\n"
);

// A `probe-lock` file in the common directory: the landing writes to `probed` whether the lane's tree's lock is held while it runs
// (461 T113), then the holder's words.
pub(super) const PROBE_LINES: &str = concat!(
    "\t",
    r#"@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f "$$c/probe-lock" ]; then if flock -n "$$c/land-alone.lock" true; then echo free; else echo held; fi > "$$c/probed"; cat "$$c/land-alone.lock" >> "$$c/probed"; fi"#,
    "\n"
);

// `make land`'s first pass alone (`L7R_LAND_FIRST_PASS`, 464 T67, as the snapshot's gated attempt asks it): each run's tasks kept in
// the common directory's `first-passes`, and the `refuse` and `refuse-<task>` files' refusals said there as the landing's first pass
// says them; else clean.
pub(super) const FIRST_LINES: &str = concat!(
    "\t",
    r#"@c=$$(git rev-parse --git-common-dir); echo "$(T)" >> "$$c/first-passes"; if [ -f "$$c/refuse" ]; then cat "$$c/refuse"; if [ -f "$$c/refuse-once" ]; then rm "$$c/refuse" "$$c/refuse-once"; fi; exit 1; fi; for t in $(T); do if [ -f "$$c/refuse-$$t" ]; then cat "$$c/refuse-$$t"; exit 1; fi; done; echo "land: the first pass is clean""#,
    "\n"
);

// The stand-in Makefile: `make carry` a cherry-pick, `make land` (its first pass above) says what it was given and pushes. It ticks
// nothing, as the real landing ticks nothing (`land/ticks.rs`, TASK_TICK_BRANCH.landing_ticks_nothing): until 485 T150 it ticked
// each `T=`, and the batch tests asserted a tick the real `make land` no longer writes.
pub(super) const MAKEFILE: &str = "carry:\n@CARRY@\tgit cherry-pick $(COMMIT)\nland:\nifdef L7R_LAND_FIRST_PASS\n@FIRST@else\n\t@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f \"$$c/arrives\" ]; then mv \"$$c/arrives\" \"$$c/builder-pool.log\"; fi\n@PROBE@@RED@\t@if [ -f \"$$(git rev-parse --git-common-dir)/red\" ]; then echo red; exit 1; fi\n\t@echo \"land F=$(F) T=$(T) NOTE=$(NOTE) batch=$$L7R_LANE_BATCH spec=$$SPECIFY_FEATURE alone=$$L7R_LAND_ALONE backup=$$SYNC_BACKUP\"\n@PUSH@\tgit push -q origin HEAD:main\n\t@if [ -f \"$$(git rev-parse --git-common-dir)/merged\" ]; then exit 3; fi\nendif\n";

// The round arbiter's ask (461 T18), as the lane runs it in its tree: its words kept in the common directory's `asked` file, the
// bundle named on stdout; with an `ask-fails` file there, refused; with an `ask-silent` file, done with no bundle named.
pub(super) const ASK: &str = concat!(
    "arbiter-ask:\n\t",
    r#"@c=$$(git rev-parse --git-common-dir); printf '%s\n' "SUBJECT=$(SUBJECT) FILES=$(FILES) spec=$$SPECIFY_FEATURE dir=$$SPECIFY_FEATURE_DIRECTORY" '$(WHY)' >> "$$c/asked"; if [ -f "$$c/ask-fails" ]; then echo refused >&2; exit 1; fi; if [ -f "$$c/ask-silent" ]; then exit 0; fi; echo "bundle: /tmp/arbiter-$(SUBJECT)/MANIFEST.md""#,
    "\n"
);

// The world in the develop branch layout (`l7r_shared::layout`, [`Shape::Layout`](l7r_shared::layout::Shape::Layout); 476 T35, step
// 11's unit R-T10): the main checkout `repo` and the coordinator's tree `repo/.worktrees/coordinator` named in the pool's
// registry beside the lane's tree, so the runner reads its `specs/`, rulings and `origin/main` where the session keeps them. The
// coordinator's tree is `l7r_gate_core::ci::layout_world::coordinator_tree`'s, then put on `main`, which the checkout left (476 T37, in place
// of this module's own `tests/layout.rs`).
pub(super) fn world(tag: &str) -> World {
    let dir = scratch(tag);
    let origin = dir.path().join("origin.git");
    let clone = dir.path().join("repo");
    std::fs::create_dir_all(&clone).unwrap();
    git(
        dir.path(),
        &[
            "init",
            "-q",
            "--bare",
            "-b",
            "main",
            &origin.to_string_lossy(),
        ],
    );
    git(&clone, &["init", "-q", "-b", "main"]);
    git(&clone, &["config", "user.email", "t@t"]);
    git(&clone, &["config", "user.name", "t"]);
    put(
        &clone,
        "Makefile",
        &(MAKEFILE
            .replace("@FIRST@", FIRST_LINES)
            .replace("@RED@", RED_LINES)
            .replace("@PUSH@", PUSH_LINES)
            .replace("@CARRY@", CARRY_LINES)
            .replace("@PROBE@", PROBE_LINES)
            + ASK),
    );
    put(
        &clone,
        "specs/461-x/tasks.md",
        "- [ ] T01 one\n- [ ] T02 two\n- [ ] T03 three\n- [ ] T04 four\n- [ ] T05 five\n- [ ] T06 six\n- [ ] T07 seven\n",
    );
    // a second feature, for a batch of several (461 T101): its tasks' ids the first's
    put(
        &clone,
        "specs/462-y/tasks.md",
        "- [ ] T01 one\n- [ ] T02 two\n",
    );
    git(&clone, &["add", "-A"]);
    git(&clone, &["commit", "-qm", "the world"]);
    git(
        &clone,
        &["remote", "add", "origin", &origin.to_string_lossy()],
    );
    git(&clone, &["push", "-q", "origin", "main"]);
    git(&clone, &["fetch", "-q", "origin"]);
    let land = clone.join(l7r_shared::layout::WORKTREES).join("land");
    git(
        &clone,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &land.to_string_lossy(),
            "origin/main",
        ],
    );
    let common = clone.join(".git");
    let held_by_lane = Tree {
        tree: land,
        feature: String::new(),
        tasks: vec![builder_pool::LANE.to_owned()],
        since: "2026-11-28T00:00:00Z".to_owned(),
    };
    builder_pool::write(&common, &[held_by_lane]).unwrap();
    let checkout = clone;
    git(&checkout, &["checkout", "-q", "--detach"]);
    let clone = l7r_gate_core::ci::layout_world::coordinator_tree(&checkout);
    git(&clone, &["checkout", "-q", "main"]);
    assert_eq!(
        l7r_shared::layout::Layout::from_common(&common).coordinator(),
        clone
    );
    World {
        dir,
        clone,
        checkout,
        common,
    }
}
