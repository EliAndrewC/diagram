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
- [ ] T02 [kind: mechanism/tooling] 489 plan step 1, the cap (D2, D3; US1, FR-001 to FR-003, FR-010, FR-013): make task-add refuses a feature's 100th task counting every task it holds (TASK_CAP, one setting), refuses any task in a Closed feature, and names the feature's **Successors**: or, with none, the GM's two routes; SC-001
      research: rendering
- [ ] T03 [kind: docs/tooling] 489 plan step 2a, the reader walk recorded (D10; FR-005, FR-008): from speckit.rs feature_dirs/feature/features and builder_queue/policy/spec_reads.rs walked outward through their callers, every reader of a task reference named with what would fail if the closed directory were gone; read-only, its record the list 2d moves onto the resolver
      research: rendering
- [ ] T04 [kind: mechanism/tooling] 489 plan step 2b, the map's reader (D5, D6; FR-004, FR-005): speckit/moved.rs reads specs/task-map.tsv (old to new, outside every feature directory) and resolves an old reference through one or more moves; waits='s qualified form for a bare T<n> in moved material
      research: rendering
- [ ] T05 [kind: mechanism/tooling] 489 plan step 2c, make task-move (D4, D6 to D9, D12; FR-004, FR-006, FR-011, FR-012): a closing feature's open tasks carried into its successors in run-list order, each renumbered by next_id, its line, plan section, plan-review record, queue entry, run-list place and holds moved, every part file read (a duplicate box once), the fill at most 50 (one setting) and never to the cap, further successors claimed, the old box ticked 'Withdrawn <date>: moved to <new>'; red-green on SC-002 and SC-005
      research: rendering
- [ ] T06 [kind: mechanism/tooling] 489 plan step 2d, the readers moved onto the resolver (D10; FR-005, FR-008): every reader step 2a recorded resolves an old reference through speckit/moved.rs; SC-002 in a test feature, and SC-003's scratch clone with the closed directories removed
      research: rendering
- [ ] T07 [kind: local/tooling] 489 plan step 3, the moves (D11; US3, FR-007): run by the session once no pool tree holds a 477 or 485 task and no hand-in of one is unlanded - make task-move F=477 TO=489, then F=485 TO=490, filed by make file-staged; resume on the new references once on develop; 477's and 485's Status Closed naming every successor; SC-003 checked
      research: rendering
- [ ] T08 [detection] [kind: mechanism/tooling] validation switched off on its own (the GM, 2026-12-17, request.md 'validation off, promotion and builders on': 'builders can be started from the run list while promotion is turned on, even if validation is turned off ... a generally useful thing, which is kind of urgently needed right now'): a make tiers switch (validation=on|off, recorded with its reason as every switch) under which the lane's runner keeps running and starting the run list's builders (run-dispatch=runner) and the correctness tier keeps promoting staging to develop, while the landing tier forms no batch, runs no gate attempt and dispatches no fix-up, tier review or repair - a batch already open (lane-569 today) left parked as it stands and resumed when the switch goes back on; make lane, the heartbeat, the watchdog and the pool-idle Stop say validation is off by the switch and call main not moving no stall (the deliberate-stop half 477 T750 owns for holds and pauses - the two kept consistent)
      research: rendering
- [ ] T09 [detection] [blocking] [kind: local/tooling] a correctness-tier repair handed in keyed 'main r<n>' never clears the tier's wait: check-3035's red (rust/gate/crates/rustc tests/pool.rs) filed repair r603 at 15:57Z; its fix c8101e5a3f ('main r603: ...', report l7r-reports/main-r603.md) reached staging, yet the tier's waits line (4190836ae6 on f9f6f87844, repair r603) stood and the runner re-ran the same cut through 7 starts with no snapshot for 3.4 h (2026-12-17 15:57-19:2xZ, found by hand from lane.jsonl); the hand-in of a tier repair records it under the batch that filed it (check-<n> r<n>) and the tier reads it, a test replaying r603's keying
      research: rendering
