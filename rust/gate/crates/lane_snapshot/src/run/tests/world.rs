// The world a batch run is tested in: the stand-in `make land`, `make carry` and `make arbiter-ask` of the clone's Makefile, and
// [`world`], which makes the scratch world in the develop branch layout.

use super::*;

// The gate's red test of the crate `lib/two`, as `make done` writes it in the lane's tree (`@T@` and `@TREE@` the stand-in's): one
// whole line, its newline its own. Without it a later attempt's line of the same batch would be glued onto this one in the event
// log and never read, and a test asserting a later run's red would read it green.
pub(super) const PHASE: &str = concat!(
    r#"{"ev":"Phase","src":"rust","step":"test","t0":"@T@","t1":"@T@","code":101,"clone":"@TREE@","crates":["lib/two"]}"#,
    "\n"
);

// A task's `phase-<task>` file in the common directory: its line written to the feature's event log as the checks write theirs,
// stamped now and in the tree the landing runs in, and the landing red; a `kill` file: `make` itself killed, so no exit code; a
// `refuse` file: the first pass's refusal, its text printed and the landing red (with `refuse-once`, at the first attempt alone); a
// `refuse-<task>` file: that refusal wherever the set holds the task; a tracked `specs/open/features/<feature>/archive/refuse.md` in the tree:
// its text the first pass's refusal, the landing red (a spec defect the tree itself holds, so a tree that drops the file passes).
pub(super) const RED_LINES: &str = concat!(
    "\t",
    r#"@for f in specs/open/features/*/archive/refuse.md; do if [ -f "$$f" ]; then cat "$$f"; exit 1; fi; done"#,
    "\n",
    "\t",
    r#"@c=$$(git rev-parse --path-format=absolute --git-common-dir); fail=; for t in $(T); do if [ -f "$$c/phase-$$t" ]; then mkdir -p "$$c/karo-events"; now=$$(date -u +%Y-%m-%dT%H:%M:%S.%N | cut -c1-23)Z; sed "s|@TREE@|$$(pwd)|; s|@T@|$$now|g" "$$c/phase-$$t" >> "$$c/karo-events/$$SPECIFY_FEATURE.jsonl"; fail=1; fi; done; [ -z "$$fail" ]"#,
    "\n\t",
    r#"@if [ -f "$$(git rev-parse --git-common-dir)/kill" ]; then kill -9 $$PPID; fi"#,
    "\n\t",
    r#"@c=$$(git rev-parse --git-common-dir); if [ -f "$$c/refuse" ]; then cat "$$c/refuse"; if [ -f "$$c/refuse-once" ]; then rm "$$c/refuse" "$$c/refuse-once"; fi; exit 1; fi"#,
    "\n\t",
    r#"@c=$$(git rev-parse --git-common-dir); for t in $(T); do if [ -f "$$c/refuse-$$t" ]; then cat "$$c/refuse-$$t"; exit 1; fi; done"#,
    "\n"
);

// A `push-fail` file in the common directory: the push fails after a green gate, as the landing's own push says it (`land: the
// push failed (exit 1) - ...`, `land.rs`).
pub(super) const PUSH_LINES: &str = concat!(
    "\t",
    r#"@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f "$$c/push-fail" ]; then echo "land: the push failed (exit 1) - its ticks reverted" >&2; exit 1; fi"#,
    "\n"
);

// A `carry-refused-<sha>` file in the common directory: that commit's carry refuses the lane's tree before it picks anything, as
// the real one does a tree holding unfinished work.
pub(super) const CARRY_LINES: &str = concat!(
    "\t",
    r#"@if [ -f "$$(git rev-parse --git-common-dir)/carry-refused-$(COMMIT)" ]; then echo "carry: refused - nothing carried; $$(pwd) holds unfinished work:" >&2; exit 2; fi"#,
    "\n"
);

// A `probe-lock` file in the common directory: the landing writes to `probed` whether the lane's tree's lock is held while it runs,
// then the holder's words.
pub(super) const PROBE_LINES: &str = concat!(
    "\t",
    r#"@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f "$$c/probe-lock" ]; then if flock -n "$$c/land-alone.lock" true; then echo free; else echo held; fi > "$$c/probed"; cat "$$c/land-alone.lock" >> "$$c/probed"; fi"#,
    "\n"
);

// `make land`'s first pass alone (`KARO_LAND_FIRST_PASS`, as the snapshot's gated attempt asks it): each run's tasks kept in the
// common directory's `first-passes`, and the tree's `refuse.md`, the `refuse` and `refuse-<task>` files' refusals said there as the
// landing's first pass says them; else clean.
pub(super) const FIRST_LINES: &str = concat!(
    "\t",
    r#"@c=$$(git rev-parse --git-common-dir); echo "$(T)" >> "$$c/first-passes"; for f in specs/open/features/*/archive/refuse.md; do if [ -f "$$f" ]; then cat "$$f"; exit 1; fi; done; if [ -f "$$c/refuse" ]; then cat "$$c/refuse"; if [ -f "$$c/refuse-once" ]; then rm "$$c/refuse" "$$c/refuse-once"; fi; exit 1; fi; for t in $(T); do if [ -f "$$c/refuse-$$t" ]; then cat "$$c/refuse-$$t"; exit 1; fi; done; echo "land: the first pass is clean""#,
    "\n"
);

// The stand-in Makefile: `make carry` a cherry-pick, `make land` (its first pass above) says what it was given and pushes. It ticks
// nothing, as the real landing ticks nothing (`land/ticks.rs`, TASK_TICK_BRANCH.landing_ticks_nothing), so that no test asserts a
// tick the real one never writes.
pub(super) const MAKEFILE: &str = "carry:\n@CARRY@\tgit cherry-pick $(COMMIT)\nland:\nifdef KARO_LAND_FIRST_PASS\n@FIRST@else\n@PROBE@@RED@\t@if [ -f \"$$(git rev-parse --git-common-dir)/red\" ]; then echo red; exit 1; fi\n\t@echo \"land F=$(F) T=$(T) NOTE=$(NOTE) batch=$$KARO_LANE_BATCH spec=$$SPECIFY_FEATURE alone=$$KARO_LAND_ALONE backup=$$SYNC_BACKUP\"\n@PUSH@\tgit push -q origin HEAD:main\nendif\n";

// The round arbiter's ask, as the lane runs it in its tree: its words kept in the common directory's `asked` file, the bundle named
// on stdout.
pub(super) const ASK: &str = concat!(
    "arbiter-ask:\n\t",
    r#"@c=$$(git rev-parse --git-common-dir); printf '%s\n' "SUBJECT=$(SUBJECT) FILES=$(FILES) spec=$$SPECIFY_FEATURE dir=$$SPECIFY_FEATURE_DIRECTORY" '$(WHY)' >> "$$c/asked"; echo "bundle: /tmp/arbiter-$(SUBJECT)/MANIFEST.md""#,
    "\n"
);

// The world in the develop branch layout (`karo_text::layout`, [`Shape::Layout`](karo_text::layout::Shape::Layout)): the main
// checkout `repo` and the coordinator's tree `repo/.worktrees/coordinator` named in the pool's registry beside the lane's tree, so
// the runner reads its `specs/`, rulings and `origin/main` where the session keeps them. The coordinator's tree is
// `karo_gate_core::ci::layout_world::coordinator_tree`'s, then put on `main`, which the checkout left.
//
// It stands on the ground that the crate running these tests gives it: the real git, or the one in memory (`lane_batch`'s
// `src/tests/held.rs`, which does these recipes in Rust, so one changed here is changed there).
pub(in super::super) fn world(tag: &str) -> World {
    let (dir, ground) = super::super::ground::ground(tag);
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
    karo_gate_core::ci::fixtures::tasks(
        &clone,
        "specs/open/features/461-x",
        &[
            "T01 one",
            "T02 two",
            "T03 three",
            "T04 four",
            "T05 five",
            "T06 six",
            "T07 seven",
        ],
    );
    // a second feature, for a batch of several features, its task ids the same as the first's
    karo_gate_core::ci::fixtures::tasks(
        &clone,
        "specs/open/features/462-y",
        &["T01 one", "T02 two"],
    );
    git(&clone, &["add", "-A"]);
    git(&clone, &["commit", "-qm", "the world"]);
    git(
        &clone,
        &["remote", "add", "origin", &origin.to_string_lossy()],
    );
    git(&clone, &["push", "-q", "origin", "main"]);
    git(&clone, &["fetch", "-q", "origin"]);
    let land = clone.join(karo_text::layout::WORKTREES).join("land");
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
    let clone = karo_gate_core::ci::layout_world::coordinator_tree(&checkout);
    git(&clone, &["checkout", "-q", "main"]);
    assert_eq!(
        karo_text::layout::Layout::from_common(&common).coordinator(),
        clone
    );
    World {
        dir,
        clone,
        checkout,
        common,
        _ground: ground,
    }
}

// Feature 461-x's tasks as `origin/main` holds them, a box a line, open or finished.
pub(super) fn main_boxes(w: &World) -> String {
    karo_records::features::tasks::all_text_at(&w.clone, "origin/main", "461")
}
