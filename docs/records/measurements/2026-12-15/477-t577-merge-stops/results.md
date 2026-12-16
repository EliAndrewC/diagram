# 477 T577: what caused the merge stops of 2026-12-15, ranked

<!-- PROCESS: NONE -->

The GM, 2026-12-15: "look at whatever things are our biggest source of merge conflicts and fix it, because I keep seeing that come
up constantly and it's obviously costing a lot of time, turns, and tokens" - and on the span: "everything from overnight and
throughout the day today". The span: 2026-12-15T00:00Z to 2026-12-16T00:00Z. It was measured at 2026-12-16T00:46Z by
`stops.sh` (beside this file): `A=2026-12-15T00:00:00Z B=2026-12-16T00:00:00Z bash stops.sh`. The script read 384 transcripts
and the lane's `lane.jsonl` and `repairs.jsonl` in the git common directory's `l7r-lane/`. Each stop below was then read in its
transcript and classified by hand. Source reads that only print the messages' text (a grep of `file_staged.rs`, a guard-test
listing) were dropped. Minutes are wall clock, from the first stop to the next successful `file-staged`, `handed in to the lane`
or run-dispatch. Calls are the tool calls in that window. Tokens (the coordinator's alone) are the summed
`cache_read_input_tokens` of its assistant messages in the window; across its 963 messages of the day the mean was 573k a
message.

## The count

**27 episodes in the span, 51 stop lines.** An episode is one conflict, met once or several times, by one or more parties. A stop line is one printed stop; the coordinator's 29 include a few that are the same stop read twice from its scratch file.

| party | episodes | stops | minutes | calls | coordinator tokens (cache read) |
|---|---|---|---|---|---|
| the coordinator (file-staged STOPPED, sync-in stops, its hand merges, its hand-ins of procedure tasks) | 7 | 29 | 21.6 | 93 messages | 53.8M |
| the runner's handout refusals on the clone's sync merge | 4 (the same conflicts as C1-C7, met from the runner's side) | 5 | 6.1 of a tree idle | - | - |
| builders' hand-in carry stops (`hand-in: STOPPED ... a conflict no rule resolves`) | 11 | 12 | about 67 | about 140 | - |
| the lane: take-main conflicts and eject reverts that stopped | 5 | 5 | r528's repair 23, r532's 6 (after a 13-minute wait for dispatch) | - | - |
| after the span: 485 T77's hand-in, 2026-12-16 00:09Z (the sweep's `///`) | 1 | 1 | 2.3 | 5 | - |

The coordinator made 9 conflicted hand merges (`CARRY_HERE_OK` merges committed after a conflict: 04:06, 05:57, 13:01, 13:02,
13:39, 14:48, 14:49, 14:53, 14:54). With the builders' 11 resolutions by hand, that is 20 hand merges, against the task line's
"at least 12". The runner was refused a tree on a merge for 4 tasks (477 T543, T548, 485 T53, T59), matching the task line's 4
stalls. One hand merge LOST a file: trial 4's figures file. The command that wrote it was refused by the conflict-marker guard on
`arbiter.jsonl` (13:01:31), the next command's `git add ... 2>/dev/null` passed over it, and it was restored from the session's
record on 2026-12-16 at 00:35Z.

Left out of the count: the runner's 5 refusals that name unfiled coordinator commits ("the clone's HEAD holds N commit(s)
refs/heads/staging lacks"), which are not merges; r538 (10:55Z), a rust-changed red and not a conflict; and the conflicts the
carry's rules resolved unseen. `plan-review.json` stood in 11 builder stops but every time as "its rule would resolve it", never
the stop itself.

## Every episode

The coordinator (C), the runner (R, the same conflict as the C it names), the builders (B) and the lane (L):

| # | time Z | who | file(s) that stopped | cause | cost |
|---|---|---|---|---|---|
| C1 | 04:05-04:08 | coordinator, filing 477 T544's withdrawal | `docs/records/review-ledger/2026-12-29.md` (added by one side); then 477 `plan.md` (two roll-overs of the same sections: parts 86-t531-to-t537 / 87-t538 against staging's 85 / 86-t531-to-t536) | ledger file roll-over on both sides; plan roll-over on both sides | 10 messages, 2.7 min, 9.4M |
| C2 | 05:56-05:57 | coordinator, filing a task-add | 477 `plan.md` (the heading `### T551 (<why...>)` twice), roll-over parts 88 / 89 duplicated | the clone's task-add stub; plan roll-over on both sides | 8, 1.5 min, 1.4M |
| R2 | 05:57:14 | runner, 477 T548 | the same | the same | tree idle 0.6 min |
| R1 | 05:39:09 | runner, 477 T543 | file-staged NOT VERIFIED: the sync merge's first parent is not staging's tip | merge shape (criss-cross) | tree idle 1.0 min |
| C3 | 07:34-07:38 | coordinator, handing in 485 T24 in b5 | `docs/process/GATE_PREFLIGHT_FIRST/refs.json`, plus 2 files the resolution dropped (NOT VERIFIED) | generated file; a dropped change | 18, 4.8 min, 5.1M |
| C4 | 10:55 | coordinator, handing in 485 T39 | `no_poll_hooks/waiter.rs` dropped (NOT VERIFIED) | a dropped change | 3, 0.5 min, 1.4M |
| C5 | 13:01-13:02 | coordinator: its sync-in, then file-staged | 485 `arbiter.jsonl`, twice (a virtual merge base holding its own conflict) | criss-cross on an append-only file (union since 477 T565) | 6, 1.1 min, 3.4M; a file lost (above) |
| R3 | 13:01:26 | runner, 485 T53 | the same | the same | tree idle 1.1 min |
| C6 | 13:37-13:39 | coordinator, file-staged | 477 `plan/89-t552-to-t557.md` (added by one side), then `plan.md`, the part (add/add) and `tasks.md` | plan and tasks roll-over on both sides | 6, 1.7 min, 3.8M |
| R4 | 13:35:55, 13:38:02 | runner, 485 T59 | the same | the same | tree idle 3.4 min |
| C7 | 14:47-14:57 | coordinator: sync-in, file-staged five times, three hand merges | 477 `plan.md` (sync-in roll-over clash; then criss-cross twice); 477 and 485 `plan.md` and `tasks.md`; 485 task id T05 on two task lines; three 477 plan sections laid twice by the hand merge (spec lint); an orphan part `plan/92-t570-to-t571.md` | plan and tasks roll-over on both sides, each hand merge a new merge base (criss-cross), the merges' own leftovers | 42, 9.3 min, 29.3M |
| B1 | 06:43-06:56 | 477 T548 | `rust/guard/guide/06-guards-more.md` (a table row both sides appended) | two appends to one file | 38 calls, 12.7 min |
| B2 | 13:30-13:31 | 485 T55 | 485 `plan.md`: the builder changed `### T55 Approach`, which the clone's archive move removed | plan archive move on one side, edit on the other | 5, 1.0 min |
| B3 | 14:31-14:35 | 485 T56 | 485 `plan.md`, `plan/18-t54-to-t55.md` (added by one side) | plan roll-over on both sides | 13, 4.5 min |
| B4 | 14:38-14:40 | 485 T58 | 477 `plan.md`, `plan/92-t570-to-t574.md` (added by one side), `tasks.md` | plan and tasks roll-over | 6, 1.4 min |
| B5 | 16:11 | 477 T576 | `checks/process_idents/summary.rs` and its test | two tasks editing one function | the builder ended at the context cap; a second builder 16:13-16:17 (10 calls), a third resume at 18:32 |
| B6 | 20:03-20:05 | 485 T64 (its close-out agent) | `docs/process/claims-blocks.json` ("a file the carry has no rule for") | generated file | about 1.4 min to the next hand-in result |
| B7 | 21:20-21:36 | 485 T65 | `COMPILER_RUNS_SUPERVISED/refs.json`, `tasks/02-t61-to-t87.md` (added by one side); then `claims-blocks.json` and `claims-index.json` (no rule) | generated files; tasks roll-over | 26, 15.5 min |
| B8 | 21:37-21:40 | 485 T111 | 485 `plan.md`: `### T111 Approach` changed by the builder, removed by the clone | plan archive move on one side, edit on the other | 8, 2.7 min |
| B9 | 22:54-23:00 | 477 T580 (the comment sweep, 2,905 files) | 20+ Rust files: `lane.rs`, `watchdog.rs` (`//!`), `watchdog/find.rs` (`///`) and more | the sweep against the work landed since its base | 6, 6.5 min |
| B10 | 23:39-23:50 | 485 T78 | `plan/src/plan.rs`'s `USAGE` (485 T76 had added to it) | two tasks appending to one code list | 7, 11.2 min |
| B11 | 23:50-23:54 | 485 T79 | `plan/procedure/close.rs`'s `format_refusal` | two tasks editing one function | 11, 4.3 min |
| L1 | 03:50 | take-main, repair r528 | 4 lane files (`revive/tests.rs`, `supervise.rs`, `supervise/tests.rs`, `wake.rs`) | the same fix made twice: fix-up r527 on main, r526's re-apply of 486 T12 on staging | repair builder about 23 min |
| L2 | 04:57 | eject revert, repair r529 (486 T12) | the same three lane files | follows from L1 | a repair |
| L3 | 06:56 | take-main, repair r532 | `lane/src/watchdog.rs` | main's fix-up r531 against staging's 477 T548, the same block | dispatched after 13 min; repair 6 min |
| L4 | 23:05 | eject revert, repair r554 (485 T76) | `plan.rs`, `close/scope.rs`; the stacked revert would touch 2,917 files | the sweep (477 T580) | fixed on top instead of reverted |
| L5 | 23:41 | eject revert, repair r555 (477 T580) | `GUARD_MESSAGE_TERSE/refs.json` | generated file | moot (already mended) |

## By file

Counted by episode. An episode that names several kinds of file counts once under each.

| file | episodes | which |
|---|---|---|
| `specs/*/plan.md` and its `plan/` parts | 10 | C1, C2, R2, C6, R4, C7, B2, B3, B4, B8 |
| `specs/*/tasks.md` and its `tasks/` parts | 4 | C6, C7, B4, B7 |
| Rust code | 8 | L1, L2, L3, L4, B5, B9, B10, B11 |
| generated indexes (`refs.json`, `claims-blocks.json`, `claims-index.json`) | 4 | C3, B6, B7, L5 |
| `specs/485-*/arbiter.jsonl` | 2 | C5, R3 |
| NOT VERIFIED (a change the resolution dropped) | 3 | C3, C4, R1 |
| `docs/records/review-ledger/<day>.md` | 1 | C1 |
| `rust/guard/guide/06-guards-more.md` | 1 | B1 |

## By cause, ranked by cost

An episode is counted under each cause it had (C1, C2, C5, C7, B7 and R3 had more than one), so the causes sum past the 27 episodes. C4, a change the resolution dropped, fits none of them.

1. **A plan or tasks roll-over, or an archive move, made on both sides.** 12 episodes: C1, C2, C6, C7, R2, R4, B2, B3, B4, B7 (its
   part), B8, and C2's duplicated parts. Each side numbers its own `plan/<n>-t<a>-to-t<b>.md` and `tasks/<n>-...` parts when
   `md-size` pushes a file past its cap, and moves ticked sections to the archive. Two sides that both rolled over hold the same
   sections in differently named parts (add/add, or added by one side), and an edit of a section meets its removal. Cost: the
   coordinator's C1, C2, C6 and C7, 66 messages, 15.2 minutes and 43.9M cache-read tokens (82% of its merge cost); builders B2, B3,
   B4 and B8, 9.6 minutes; the runner, 4.0 minutes of a tree idle. (82% is of the coordinator's merge tokens; of its messages it is 71%, 66 of 93.)
2. **Code edited by two pieces of work at once.** 6 episodes: L1, L2, L3, B5, B10, B11. Two tasks in flight edit one function or one
   list (`USAGE`). Or a landing batch's fix-up commits onto main and comes back by take-main while staging has moved the same
   block (r528: the same fix made twice). Cost: two integrate repairs (about 29 builder minutes), a builder lost at the context
   cap with two re-dispatches (T576), and 15.5 minutes of hand-ins.
3. **Criss-cross merges in the coordinator's clone.** 7 stops in 4 episodes: C5 (2), C7 (3), R1, R3. The clone merges staging by
   hand, files, and merges again. Each hand merge is a new merge base, so the next filing's merge has two, and git's virtual base
   holds a conflict of its own. Most of C7's 9.3 minutes went here, after the first conflict: the conflict multiplied itself
   (task id T05 on two lines, three sections laid twice, an orphan part).
4. **Generated files regenerated on both sides.** 4 episodes: C3, B6, B7, L5. `refs.json` has a carry rule (485 T115 is open on
   its fault). `claims-blocks.json` and `claims-index.json` have none.
5. **The comment sweep against work in flight.** 3 episodes: B9, L4, and 485 T77 after the span. One commit of 2,930 files
   conflicts with every hand-in based before it, and an eject's stacked revert behind it reaches the whole tree (477 T586 and T587
   are open on the revert side).
6. **The clone's own task-add writes.** 2 episodes: C2 (a stub heading twice) and C7 (an id on two lines, sections laid twice).
   This is the class of the archived 477 T542.
7. **Two appends to one file under a text merge.** 3 episodes: C5/R3 (`arbiter.jsonl`, union since 477 T565), C1 (the review
   ledger's day file, created on both sides) and B1 (a guide table row).

## The structural fix for each top cause, sized

1. **Roll-overs by one writer, then one file per section.** The quick step (2 tasks): no roll-over and no archive move happens in a
   clone or a builder's tree. `make task-add`, `make tick` and the hand-in write into `plan.md` and `tasks.md` alone, and only the
   writer onto staging rolls over - `file-staged` and the hand-in's commit, under the lane's lock - after the merge, on the merged
   file. A part file is then never created on two sides. The full step (a phase of 486, "one writer, one home"; about 10 tasks):
   one file per plan section and per task line (`specs/<f>/plan/T<n>.md`), with no numbered parts and no size roll-over at all.
   That ends causes 1 and 6 together: a new section is a new file, and a duplicated id is a clean add/add on one name that the
   lint names. Cost: `plan-section`, `decide`, `plan-delta`, the archive, spec-lint, md-size and the carry's rules all read the
   files. Filed: T588 (one writer) and T589 (one file per section).
2. **Overlapping code held apart at handout.** A task line's named paths become the queue's `files=` at `task-add` (the field
   exists, mostly `-`), and the handout waits while a tree in flight holds one of them. Separately, a landing batch's fix-up is
   carried onto staging at once, so take-main never meets it twice. 2 tasks. Filed: T590.
3. **The clone files without merging.** `file-staged` replays the clone's own commits onto staging's tip (cherry-pick, each kept)
   and then moves the clone's detached HEAD onto the new tip. Every commit stays on staging, nothing is rewritten, and the clone
   never holds a merge of its own, so no second merge base ever forms. 1 to 2 tasks in `land/file_staged.rs`. Filed: T591.
4. **A carry rule for every generated file.** `claims-blocks.json` and `claims-index.json` get the regenerate rule that
   `refs.json` has (and 485 T115 mends that rule). 1 task. Filed: T592.
5. **A sweep runs on a drained pool.** A tree-wide rewrite is handed in alone, when no tree is held, and the carry resolves a
   `///`/`//!` conflict by taking the other side and running `make comment-form-fix` (the fix 477 T580's builder made by hand).
   1 task. Filed: T593.
