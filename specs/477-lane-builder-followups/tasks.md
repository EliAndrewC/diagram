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
- [ ] T572 [kind: local/tooling] the develop-wait follow-up owed lines of a batch already refused (runner/run/unowned/develop.rs's poll: 'develop's tip X refuses it too', written stopped:true, and 'develop's tip X answers it - the batch ended ... re-forms on it by itself') each wake the session though they owe no act now - lane-508 woke the watchdog at 13:33:59Z and 13:52:01Z 2026-12-15 on lane.jsonl lines 27542 and 27593, the session having acted on the refusal at 13:27:37Z; rule whether they are INFO (lane_wake::INFO) or keep waking; left by 477 T570, which stops only the runner-stop restatement of a line a wake already said
      research: rendering
- [ ] T573 [kind: mechanism/tooling] test-l7r-guard.sh's detached-build and link-heal checks go red in the correctness tier's tree alone, and T82's diagnostic now names why: the detached build's stderr is /dev/null (NOT build.log), though build() launches it with >> build.log 2>&1 (scripts/hooks/l7r-guard.sh lines 190, 206-212) - 28 of 192 failed in check-2760 (14:19Z 2026-12-15, ejecting 485 T58, whose files touch no hook) and 30 in the kept log of 2026-12-14T01:56Z; the same suite green in pool tree b5 with T58 applied (345.0 s, 2026-12-15). Find what turns fd 2 to /dev/null between the setsid launch and the readlink in the tier's environment (an inherited descriptor the close loop at line 206 meets? the runner's env?), fix it, and stop the tier ejecting a task for this red (found by 485 T58 repair r541)
      research: rendering
- [ ] T583 [kind: local/tooling] a snapshot batch stopped on rows naming no change of it with a row beside naming one (477 T153's stop) re-runs its frozen snapshot at every restart while develop stands at that snapshot, which no run can pass: lane-511's attempts 1-4 (14:50Z-14:56Z 2026-12-15) ran before develop's 1c9dca47d6 at 14:57:54Z - runner/run/unowned/past.rs's stale-stop could hold it, no attempt run, until develop moves (as 477 T151's develop wait holds a rowless one); 477 T579's plan review's aside
      research: rendering
- [ ] T585 [kind: local/tooling] the conflict-marker guard's index read (rust/guard/shared/src/guards/conflict_marker_hooks.rs, index_conflicted, 477 T578) skips every commit naming paths, so a 'git commit -i <paths>' (or --include) whose OTHER staged files hold a conflict mended in the work tree alone is read only by the work tree and passes: -i commits those staged copies too; treat -i/--include as the default commit for the index read, with a test (the plan review's aside, round 2, 2026-12-15)
      research: rendering
- [ ] T586 [kind: local/tooling] the runner's repair brief embeds the tier's whole refusal line, so a long one keeps the builder from starting: check-2820's red on 485 T76 (2026-12-16 ~00:2xZ) listed every file a stacked revert would touch - after 477 T580's comment sweep, most of the tree, an 857 KB lane line - and the runner's brief for integrate repair r554 failed 'claude could not start: Argument list too long (os error 7)', holding tree b2 with no builder; a hand brief of the same repair was 3.5 KB - the runner caps what it carries of the refusal (the files counted, a path to the log) and passes the brief by file or stdin, never argv; and the lane line itself is capped the same way
      research: rendering
- [ ] T587 [kind: local/tooling] since 477 T580's comment sweep (every /// and //! to //, ~2,900 files) the correctness tier cannot revert an eject: its stacked revert reaches files the ejected change never touched (r554 for 485 T76 would have touched 2,917 files and was fixed on top instead; check-2824/2825 on 485 T82 is stuck the same way and owes ask:tier-485-T82-stuck) - an eject whose stacked revert reaches beyond its own files becomes an integrate repair that fixes the red on top of staging (no revert), and a revert stopping on a comment-form-only difference takes the other side as T580 did (make comment-form-fix), with a test
      research: rendering
- [ ] T589 [kind: structural/tooling] one file per plan section and per task line (specs/<f>/plan/T<n>.md) in place of plan.md, tasks.md and their numbered parts, so no roll-over exists and a new section is a new file (a phase of 486, one writer one home) - plan-section, decide, plan-delta, the archive, spec-lint, md-size and the carry rules read the files; 477 T577 (docs/records/measurements/2026-12-15/477-t577-merge-stops/results.md): ends causes 1 and 6 of 2026-12-15's merge stops (12 roll-over episodes, 2 task-add stub collisions)
      research: rendering
- [ ] T590 [kind: mechanism/tooling] overlapping code held apart at handout: a task line's named paths become queue.txt's files= at make task-add, the tree handout waits while a tree in flight holds one, and a landing batch's fix-up commit is carried onto staging at once so take-main never meets the same block twice - 477 T577 (docs/records/measurements/2026-12-15/477-t577-merge-stops/results.md): 6 episodes on 2026-12-15 (r528 the same fix made twice by fix-up r527 on main and r526 on staging; r532; 477 T576, 485 T78 USAGE, T79), about 29 repair-builder minutes and a builder lost at the context cap
      research: rendering
- [ ] T592 [kind: local/tooling] the hand-in's carry has no rule for docs/process/claims-blocks.json and claims-index.json ('a file the carry has no rule for'): give them refs.json's regenerate rule - 477 T577 (docs/records/measurements/2026-12-15/477-t577-merge-stops/results.md): 485 T64 and T65's hand-ins stopped on them on 2026-12-15 (B6, B7, 15.5 min for T65) - SCOPE (the session, 2026-12-16 after the GM: "generated files could surely avoid them since we design the generation process"): neither file can simply be regenerated - claims-index.json holds review state (each claim's checked date, code and block hashes), claims-blocks.json is a content store keyed by block hash - so give both a keyed JSON merge driver instead: claims-blocks takes the union of keys (a hash names one text, so the two sides never disagree); claims-index takes the union of claims, and a claim changed on both sides keeps the later `checked` (or both entries' blocks where dates tie); with tests on B6 and B7 and a check that no other generated, committed file is left with no rule
      research: rendering
- [ ] T593 [kind: mechanism/tooling] a tree-wide sweep (477 T580's comment form, 2,930 files) is handed in alone on a drained pool, and the carry resolves a ///-or-//! conflict by taking the other side and running make comment-form-fix - 477 T577 (docs/records/measurements/2026-12-15/477-t577-merge-stops/results.md): the sweep's own hand-in stopped on 20+ files, 485 T77's after it on ///, and r554's eject revert would have touched 2,917 files
      research: rendering
- [ ] T594 [kind: local/tooling] the run list hands out a task already built and ticked: 485 T92 was built and ticked inside 485 T94 (c0d2e7a01d), yet the runner briefed T92 a builder and a tree (2026-12-16 ~00:48Z), which found nothing to do - a task whose box is ticked on staging, or whose done ref stands, is never offered, whether or not its done ref has been carried, with a test
      research: rendering
- [ ] T595 [kind: local/tooling] the tick writes a multi-line note's later lines unindented in tasks.md (rust/gate/crates/task/src/tick.rs): seen in land's file_staged/tests/tick.rs, 'and more' at column 0 under the T10 box - no list line, so a merge beside an archive hunk (the filing's one-writer archive, 477 T588) stops on it; the test ticks T11 instead to avoid it
      research: rendering
- [ ] T596 [kind: structural/tooling] task_add::wrote::Wrote.moved and the lane's handling of it (lane review/own.rs moved, carry.rs Refused.moved, at_once.rs) are never filled by a filing since 477 T588 (a filing archives nothing): remove them, or keep them for another writer
      research: rendering
- [ ] T597 [kind: local/tooling] a recorded watchdog-stop does not hold across turns: after make watchdog-stop REASON='the weekly soft cap is reached' (2026-12-16 ~02:5xZ and again ~03:5xZ) the Stop hook's watchdog entry started it again at the next turn end and woke the session on free trees each turn (T586, T587, r560) while no new work could start - a recorded stop holds until make watchdog (or a usage-cap change) lifts it, and the Stop entry names the stop instead of starting it, with a test
      research: rendering
- [ ] T598 [kind: local/tooling] the builder-brief Agent guard refuses make builder-brief's own integrate-repair line: main r560's brief (2026-12-16 ~04:0xZ) was BLOCKED for 'your tree stands at staging's tip, origin/main ... merged in uncommitted' as building on another task's commit - an integrate repair's line (REPAIR r<n> ... integrate:) is the brief's own and passes, with a test
      research: rendering
- [ ] T599 [kind: local/tooling] two lane fix-ups made the same repair and collided at the main take: lane-529's r557 (missing_errors_doc/missing_panics_doc allows in rust/Cargo.toml, rust/guard/Cargo.toml, rust/phases/Cargo.toml, carried onto staging as 50d88131fa) and lane-530's r558 (3f5af6b4d7, the same allows plus procedure/take/tests.rs lines, landed on main) - taking main into staging stopped on all five files (integrate repair r560, 2026-12-16 ~03:50Z) and every new builder tree was refused until it was mended - (a) a batch's fix-up first takes any fix-up commit already carried onto staging since its batch was cut, re-running the red before fixing anything; (b) a take-main conflict whose two sides added the same lines (or one side a subset of the other) resolves to the union without a repair, with a test for each
      research: rendering
- [ ] T600 [kind: local/tooling] builder-brief's already-built check refuses a task that only cites a repair as evidence: 477 T586 and 485 T123 (both naming repair r554, done 5ce1b38cc0) and 477 T599 (naming r560, done 47c0b4784e) were each refused by the runner on every retry though no repair built them - the check reads a repair as the task's own only where the line says it does that repair's work (a 'repair r<n>' heading or 'fix r<n>'), not where it names r<n> in its evidence, with a test on those three lines
      research: rendering
- [ ] T601 [kind: local/tooling] the plan review's round cap counts a new repair section as the next round of the task whose commit the reds trace to: main r560's '### T76 repair r560' plan section was taken as 485 T76's round 3 (2026-12-16 ~04:1xZ) and cost an arbiter call though it was its first review - a repair section's review rounds count from its own heading, with a test
      research: rendering
- [ ] T602 [kind: local/tooling] make builder-next and the watchdog name a different pick from make builder-brief's scheduling policy: at 2026-12-16 ~04:3xZ builder-next and the watchdog offered 477 T587 (place 134 of the run list) while builder-brief refused it for 477 T600 (place 2) - builder-next skips a pick the already-built check would refuse (or one whose tree is refused) and names the one builder-brief will take, sharing one function with the policy check, with a test
      research: rendering
- [ ] GM review (make gm-reviewed F=477) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
