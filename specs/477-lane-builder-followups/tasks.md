# Tasks - feature 477, the lane and builder follow-ups: what features 468 and 470 leave open, and the findings on their changes

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-06); features 468's and 470's `tasks.md` and `plan.md`, which the moved tasks come from. This feature's spec is `spec.md`.

**Moved from 470 on 2026-12-06**: 1 box, 470 T86, under the id `make task-add` gave it here. It names its 470 id, `(470 T86)`, first after its own id; its plan section moved whole into this feature's `plan.md` under the new id; its 470 box ticked with the pointer `moved to 477 T<n>`. **A bare `T<n>` in a moved line or section means the task of that number in the feature it moved from**; this feature's own tasks are its boxes' ids, `477 T<n>` where the two could be confused. The move qualified only what the scheduler reads as a box of this feature - `after T<n>` - to the task it meant (`after 470 T59`).

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` and `rust/guard/shared/src/**` but their
tests, `scripts/hooks/*.sh`, the root `Makefile`; `guard_file_hooks.rs`'s `named`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

<!-- tasks split into tasks/ (477 T330): the open tasks that stood here are in the parts listed below, in order - a task's box is ticked, tagged and withdrawn in its part -->
- `tasks/01-t31-to-t368.md`
- `tasks/02-t369.md`
- `tasks/03-t370-to-t406.md`
- `tasks/04-t421-to-t469.md`
- `tasks/05-t468-to-t476.md`
- `tasks/06-t477-to-t490.md`
- `tasks/07-t492.md`
- `tasks/08-t493-to-t509.md`
- `tasks/09-t514-to-t569.md`
- `tasks/10-t570.md`
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T567 [kind: local/tooling] coordinator_hooks/archive_merge.rs's feature_of matches only specs/<f>/archive and below, so during a merge an escaped git write naming an ancestor of an archive - COORDINATOR_EDIT_OK="resolving the merge" git checkout --theirs . (or specs, or specs/<f>) - passes ([] from the guard, probed 2026-12-15 by a throwaway case in tests/archive_merge.rs on 477 T562's fix) and hand-merges every archive under it, which T451 refuses with no escape; decide whether a merge-time write of an ancestor holding an archive is refused with the abort-then-archive-split route (found by 477 T562's plan review aside)
      research: rendering
- [ ] T568 [kind: mechanism/tooling] specs/*/arbiter.jsonl under merge=union (477 T565): an eject's untick (land/eject_revert/untick.rs) takes a done row out of the file's end, and a merge whose other side appended a row after it hands union a conflict hunk whose union keeps the removed row, so the ejected task's tooling fix reads settled again - reproduce with a git fixture (base [..X], ours [..], theirs [..X,Y]) and, where it holds, have the untick or the merge drop the row again
      research: rendering
- [ ] T571 [kind: local/tooling] the third post-T560 pool-idle hold, 13:33:49Z 2026-12-15, is unexplained (found by 477 T569): the watchdog had woken and exited at 13:33:26Z, the Stop began 13:33:41.8Z, the lane rule held at 13:33:49.5Z, and no watchdog start came from the Stop's own entry - the next start, 13:33:54Z, was the session's hand start (transcript c6fd72d1, watchdog.jsonl); find why the Stop's --watchdog-start took no lock within 12 s (a gate build or tools wait under l7r-gate.sh, the entry not run, or its process not yet in /proc when the lane rule read) with a test
      research: rendering
- [ ] T574 [kind: local/tooling] the Rust checks run 'cargo test --doc' for crates that hold no doctest (the GM, 2026-12-15, asking whether a second kind of test should exist): the workspace's 34 doc-comment fences are 17 ```text pairs, which rustdoc never runs, so rustc/run.rs:231 (with("--doc")) and rustc/side.rs:119 ('test --doc --quiet') spend a cargo invocation per crate per check run on zero tests - remove the doc-test step (measure the seconds it took per crate before and after), and have a check refuse a new runnable doctest (a fenced block in a doc comment that is not text) so tests stay one kind, naming the unit-test route
      research: rendering
- [ ] T575 [kind: local/tooling] make task-add (since 477 T542 commits and files its stub) leaves the plan.md index staged with the stub REMOVED while the work tree and HEAD hold it: twice on 2026-12-15 (T569/T570/T59/T60 at ~13:4xZ, T574 at ~14:3xZ), each blocking the next make file-staged as 'unfinished work in the clone' until 'git restore --staged' - the index left matching HEAD after its commit, with a test that a task-add then a file-staged files clean
      research: rendering
- [ ] T576 [kind: local/tooling] one Rust comment form: plain // everywhere (the GM, 2026-12-15: "there are big costs over time to having multiple ways of doing things in a project ... if the //! parsers are a real cost then is it really not worth a small one-time cost to get rid of them?"): the five gate modules that key on //! module headers (checks process_idents/settings.rs, claims commands/more.rs, claims process/found.rs, claims units.rs, tree stamp.rs) read a file's module header as its top-of-file // comment block; one mechanical sweep converts the workspace's ~53,000 /// and ~22,000 //! lines to // (builders skip comment-only changes, 485 T58; one full rebuild at promotion); a check refuses a new /// or //! naming the // form; clippy's doc lints become moot. Held until the citation trials finish and the GM rules on the rollout (memory pressure and the trials' builders first)
      research: rendering
- [ ] T572 [kind: local/tooling] the develop-wait follow-up owed lines of a batch already refused (runner/run/unowned/develop.rs's poll: 'develop's tip X refuses it too', written stopped:true, and 'develop's tip X answers it - the batch ended ... re-forms on it by itself') each wake the session though they owe no act now - lane-508 woke the watchdog at 13:33:59Z and 13:52:01Z 2026-12-15 on lane.jsonl lines 27542 and 27593, the session having acted on the refusal at 13:27:37Z; rule whether they are INFO (lane_wake::INFO) or keep waking; left by 477 T570, which stops only the runner-stop restatement of a line a wake already said
      research: rendering
- [ ] T573 [kind: mechanism/tooling] test-l7r-guard.sh's detached-build and link-heal checks go red in the correctness tier's tree alone, and T82's diagnostic now names why: the detached build's stderr is /dev/null (NOT build.log), though build() launches it with >> build.log 2>&1 (scripts/hooks/l7r-guard.sh lines 190, 206-212) - 28 of 192 failed in check-2760 (14:19Z 2026-12-15, ejecting 485 T58, whose files touch no hook) and 30 in the kept log of 2026-12-14T01:56Z; the same suite green in pool tree b5 with T58 applied (345.0 s, 2026-12-15). Find what turns fd 2 to /dev/null between the setsid launch and the readlink in the tier's environment (an inherited descriptor the close loop at line 206 meets? the runner's env?), fix it, and stop the tier ejecting a task for this red (found by 485 T58 repair r541)
      research: rendering
- [ ] T577 [kind: docs/tooling] what causes our merge conflicts, ranked (the GM, 2026-12-15: "look at whatever things are our biggest source of merge conflicts and fix it, because I keep seeing that come up constantly and it's obviously costing a lot of time, turns, and tokens"): over the span since 486 landed - from 2026-12-15T00:00Z through the end of the day (the GM, 2026-12-15: "You should not be considering the last week because we made huge changes just yesterday! But everything from overnight and throughout the day today. Maybe do this task last to get more good data"), count every merge stop - file-staged STOPPED lines, sync-in merge stops, the runner's tree-handout refusals on a sync merge, builder-done carry conflicts, the coordinator's hand merges (CARRY_HERE_OK commits) - by FILE and by CAUSE (two appends to one file; a plan or ledger roll-over on both sides; a criss-cross merge; a stale index; a part rename), with the turns and minutes each cost where the logs show it; then propose the structural fix per top cause (e.g. one file per task line or plan section in place of shared tasks.md/plan.md, union merge for append-only files, roll-overs done by one writer), sized; observed on 2026-12-15 alone: specs/*/tasks.md, plan.md and its plan/ parts, arbiter.jsonl (now union, 477 T565), review-ledger parts - at least 12 hand merges and 4 runner stalls
      research: rendering
- [ ] T578 [kind: local/tooling] the conflict-marker guard refuses a 'git add' of a file holding <<<<<<< / ======= but not a 'git commit' (or 'commit -a', or a merge's 'commit --no-edit') whose index already holds such a file: on 2026-12-15 ~14:5xZ the coordinator's sync-in merge left specs/477-lane-builder-followups/plan.md staged with two <<<<<<< HEAD lines and a ======= (T575's section body lost), a 'git commit' took it (1ca33c1dc9), make file-staged filed it, and only a plan review found it (lane-511's plan gate refused meanwhile) - the guard reads the index at every commit, with a test
      research: rendering
- [ ] T579 [kind: local/tooling] the lane runner re-runs an open batch's frozen snapshot on every restart though every refusing row names no change of the batch (the round arbiter, ask:lane-511-stale, process-fault, tooling_fix ~60 min): lane-511 was refused 5 times (477's plan gate on T566's stub; push-checks' missing audit for T569's STANDBY_S, both answered on develop 1c9dca47d6) and the runner died 3 times in an hour, landing nothing, until it gave up at 15:00:24Z 2026-12-15 - a batch refused only on rows naming none of its changes is ended (nothing ejected) and its hand-ins re-formed on develop's tip at the next restart or attempt; red test: a two-change batch refused on a foreign row develop has since answered
      research: rendering
- [ ] T581 [kind: local/tooling] a feature's spec-fidelity round count does not reset when an amendment closes FAITHFUL: 483's 2026-12-15 amendment closed FAITHFUL at round 7 (ebfe663188, on ask:...#10@7), and the next amendment the same day (matching 485 T54's build) was refused as round 8 of pass 10, past the five-round cap, owing a third arbiter ruling for its first review - a FAITHFUL verdict ends the pass, the next amendment's first dispatch is round 1 of a new pass, with a test
      research: rendering
- [ ] T582 [kind: local/tooling] a closed repair's pool tree stays held: /diagram/.worktrees/b2 was held by 'main r521' from 2026-12-14T18:32:51Z to 2026-12-15 ~16:0xZ (over 21 hours) after r521 closed, clean and with no process, counting against the builder cap (2 under memory pressure) while 477 T579 - the open arbiter fix that blocks every 477 tick - could get no tree; the watchdog's orphan reader (477 T547, T487) did not free it - a repair's tree is released when the repair closes, and the watchdog frees a held tree whose repair is closed
      research: rendering
- [ ] GM review (make gm-reviewed F=477) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
