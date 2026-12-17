# Tasks - feature 489, lane and builder follow-ups, second feature: the 100-task cap, the move tool, and 477 and 485 closed by it

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md`; `spec.md` (FAITHFUL, 2026-12-16 round 3); `plan.md` (FAITHFUL, 2026-12-16 round 3), its decisions D1 to D13 and its parts `plan/decisions-01-d1-to-d10.md`, `plan/decisions-02-d11.md`.

**What is filed now**: the plan's steps ("The steps, as units for `make task-add`") are filed with `make task-add`, each its own task; a tooling defect found while 477 is closing is filed here too, since 489 is 477's successor and 477 takes no new task.

## Occasions

- none: no map, sheet, glyph or placement changes

## Tasks
- [ ] T01 [detection] [bugfix] [kind: local/tooling] a hook never compiles (the GM, 2026-12-17: 'skip the hook if it's not compiled while then checking to see if a compile is in process, and then if it's not, then we can kick one off ... it's okay if we skip a few hooks at the very beginning of a session in a new container'): in a fresh container the PreToolUse hook on an Agent dispatch ran 18:27:57-18:33:50Z (cancelled), compiling /diagram's l7r-gate in the foreground because review_round_hooks (active_task) and check_bundle_hooks call shared tool.rs ask_gate, which builds a missing or stale gate; every hook-time gate query moves to the never-build path (ask_gate_built, 477 T180's) that answers from the binary there is or skips, plus one detached build when none runs, as the guard binary already does (451 T452); measured cost: three tool-profile copies of the guard and gate crates on 2026-12-17 (l7r-tools 1.7 GB, l7r-cargo-target/diagram 1.8 GB, coordinator 1.6 GB) - whether hooks can answer from the one shared good build (~/.cache/l7r-tools/good) instead of a per-tree build is the plan's to weigh
      research: rendering
      folded in: [kind: local/tooling] add '.tools-cache/' to .gitignore beside '.cargo-cache/' (with a two-line why: the tool binaries' build, ~/.cache/l7r-tools, mounted from .tools-cache by CLAUDE.md's container-mounts line since 2026-12-17, the GM) - the coordinator may not edit .gitignore
- [ ] T03 [kind: docs/tooling] 489 plan step 2a, the reader walk recorded (D10; FR-005, FR-008): from speckit.rs feature_dirs/feature/features and builder_queue/policy/spec_reads.rs walked outward through their callers, every reader of a task reference named with what would fail if the closed directory were gone; read-only, its record the list 2d moves onto the resolver
      research: rendering
- [ ] T04 [kind: mechanism/tooling] 489 plan step 2b, the map's reader (D5, D6; FR-004, FR-005): speckit/moved.rs reads specs/task-map.tsv (old to new, outside every feature directory) and resolves an old reference through one or more moves; waits='s qualified form for a bare T<n> in moved material
      research: rendering
- [ ] T05 [kind: mechanism/tooling] 489 plan step 2c, make task-move (D4, D6 to D9, D12; FR-004, FR-006, FR-011, FR-012): a closing feature's open tasks carried into its successors in run-list order, each renumbered by next_id, its line, plan section, plan-review record, queue entry, run-list place and holds moved, every part file read (a duplicate box once), the fill at most 50 (one setting) and never to the cap, further successors claimed, the old box ticked 'Withdrawn <date>: moved to <new>'; red-green on SC-002 and SC-005
      research: rendering
      folded in: [kind: mechanism/tooling] T02's count (rust/gate/crates/task/src/task_add/id.rs count) subtracts the ids specs/task-map.tsv records as moved out of a feature (489 D2's last clause), once the map's reader (T04) and the move exist
- [ ] T06 [kind: mechanism/tooling] 489 plan step 2d, the readers moved onto the resolver (D10; FR-005, FR-008): every reader step 2a recorded resolves an old reference through speckit/moved.rs; SC-002 in a test feature, and SC-003's scratch clone with the closed directories removed
      research: rendering
- [ ] T07 [kind: local/tooling] 489 plan step 3, the moves (D11; US3, FR-007): run by the session once no pool tree holds a 477 or 485 task and no hand-in of one is unlanded - make task-move F=477 TO=489, then F=485 TO=490, filed by make file-staged; resume on the new references once on develop; 477's and 485's Status Closed naming every successor; SC-003 checked
      research: rendering
- [ ] T08 [detection] [kind: mechanism/tooling] validation switched off on its own (the GM, 2026-12-17, request.md 'validation off, promotion and builders on': 'builders can be started from the run list while promotion is turned on, even if validation is turned off ... a generally useful thing, which is kind of urgently needed right now'): a make tiers switch (validation=on|off, recorded with its reason as every switch) under which the lane's runner keeps running and starting the run list's builders (run-dispatch=runner) and the correctness tier keeps promoting staging to develop, while the landing tier forms no batch, runs no gate attempt and dispatches no fix-up, tier review or repair - a batch already open (lane-569 today) left parked as it stands and resumed when the switch goes back on; make lane, the heartbeat, the watchdog and the pool-idle Stop say validation is off by the switch and call main not moving no stall (the deliberate-stop half 477 T750 owns for holds and pauses - the two kept consistent)
      research: rendering
- [ ] T12 [kind: local/tooling] flow case: a tier repair handed in keyed 'main r<n>' (repair_of r<n>, no handed_in) lifts the correctness tier's wait on the change it repairs and the promotion moves develop - the flow world (rust/gate/crates/lane/src/flow/tests.rs) hands in only as 900 T01, so it needs an ejected repair commit and a pool tree held as main r<n>; 489 T09 pinned it in snapshot/tests/waits.rs's r603 replay only
      research: rendering
- [ ] T10 [kind: mechanism/tooling] 489 D1's filers that cannot choose, after T02's cap: the lane's carry (rust/gate/crates/lane/src/review/carry.rs through task_add::cli_wrote_by) on a task-add refusal that names successors files into the last one on the **Successors**: line whose spec is not Closed (today it keeps the finding deferred, so every lane finding for 477 - 600+ tasks, past the cap - stays deferred once T02 lands), and scripts/container/builder/common.md's filing rule tells a builder the same
      research: rendering
- [ ] T11 [kind: local/tooling] l7r_shared::checks::arbiter::LANE_FEATURE is still 477 (rust/guard/shared/src/checks/arbiter.rs:120): make task-add F=main's message names F=477, which T02's cap refuses (477 holds 600+ tasks), and the arbiter's lane asks are recorded in 477's directory, which 489 FR-008 says no live work reads after the move - moved to 489 with 477's close (D11 (f))
      research: rendering
