# Tasks - feature 511, 502's successor at its task cap (489 D3)

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

## Tasks
<!-- tasks split into tasks/ (477 T330): the open tasks that stood here are in the parts listed below, in order - a task's box is ticked, tagged and withdrawn in its part -->
- `tasks/01-t01-to-t15.md`
- `tasks/02-t17-to-t19.md`
- `tasks/03-t21-to-t30.md`
- `tasks/04-t34-to-t42.md`
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T45 [kind: local/tooling] a resumed snapshot batch passes silently over a remaining change that no hand-in of the pool's log names: again() in rust/gate/crates/lane_snapshot/src/run/snapshot.rs uses filter_map where kept() in run.rs returns an error for the same case; found by reading, not seen to happen
      research: rendering
- [ ] T46 [bugfix] [kind: local/tooling] a snapshot whose red did not come back when run again is promoted with an empty `reported` list: `again` in rust/gate/crates/lane_tier/src/snapshot/red/stray.rs passes `&[]` to `snapshot::green`, so the `moved` line does not name a lint-changed red of the snapshot's own run, which REPORTED in snapshot.rs says it names (read, not run)
      research: rendering
- [ ] T41 [kind: local/tooling] four possible faults of the filing onto staging, found by reading in 505 T15 and not run: (1) make tick (rust/gate/crates/land_filing/src/file_staged/tick.rs, filed) never asks rolled::carried, so a request.md, money backfill or crate index a clone commit already carried past the md-size bar is filed whole where make file-staged rolls it over; (2) make tick --archive writes tasks-done.md in the clone, beside the one-writer rule of file_staged/settled.rs; (3) rolled::whole_in (rust/gate/crates/land_filing/src/file_staged/rolled.rs) reads an old revision at the working tree's specs/ layout (spec_dir::rel) while tasks_at and at_head ask rel_at, so a feature that moved between the layouts would read empty there; (4) the index roll-over's line says past the md-size bar also where an index within it only moved a claimed row
      research: rendering
- [ ] T47 [kind: local/tooling] the preflight's refusal of probe test files (stray_probes, rust/gate/crates/measure/src/preflight.rs) guards against nothing: it looks for tests/**/test_zz_probe*.py, which it says runs in the full suite, and no Python test runs since pytest left; take it out with its test and the words of GATE_PREFLIGHT_FIRST.cheap_first, or make it look for what a diagnosis leaves now
      research: rendering
      folded in: the gate's tree check goes blind where a changed tracked file is deleted: preflight::hash_paths (rust/gate/crates/measure/src/preflight.rs) gives git hash-object --stdin-paths a path git diff --name-only lists but the disk lacks, git exits 128, and every changed file's hash becomes '?' in both snapshots, so an edit made to one while the gate runs is not seen; hash the files that exist and name a deleted one as absent
      folded in: the gate's tree check lets a change to the active feature's tasks.md and its parts through as a file no phase reads (FEATURE_RECORDS and plainly_unseen, rust/gate/crates/measure/src/preflight.rs; GATE_PREFLIGHT_FIRST.unseen_changes), but the static checks' spec-lint --delta reads them (rust/gate/crates/checks/src/checks/spec_lint.rs: stale tasks, duplicate ids): settle whether they are seen, or say why they may move
- [ ] T50 [kind: local/tooling] make done's run log can never hold failed_tests, failed_names, plan_mode, plan_reason, selected or collected: rust/gate/crates/measure/src/measure/runstats.rs reads test and uncovered marks from gate-failures and a selection result from gate-baseline/result.json, and nothing in the repository writes either - write them again, or delete the reading and its comments (found by reading, 505 T21)
      research: rendering
- [ ] T51 [kind: local/tooling] make audit's plan-gate escape class 'a plan or its review record missing, no block listed' (Class::NoBlock, rust/gate/crates/measure/src/measure/audit/held.rs) also counts a tier review's holds and an owed procedure close-out, which list no blocks - reword the label or split the class (found by reading, 505 T21)
      research: rendering
- [ ] T52 [kind: local/tooling] measure push-check-times' total counts the push's checks about twice: rust/gate/crates/measure/src/measure/push_check_times.rs (report) adds the one-process run of all the checks to each check's own run, the rows push::timing_rows gives (rust/gate/crates/cohort/src/push.rs) (found by reading, 505 T21)
      research: rendering
- [ ] T63 [bugfix] [kind: local/tooling] a filing onto staging is refused where it adds a link to a research question that staging does not hold (check research-pointers over the filing's own files, a second or two), and an arbiter ruling or a page session's handoff names such a page by its number: on 2026-12-23 at 6:48 AM ET one line of 513's handoff naming 0456, a page still in its checks, turned check-3671 red after 26 minutes with 502 T26 in it, and two more stood in 510's arbiter.jsonl
      research: rendering
