# 492-lane-builder-followups-3 - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-20 -->
### T02 (477 T758, moved: the status line's builders active still missed a session's in-process builder between its make runs, left by 477 T745)

- **Approach**: the event log's writer (`rust/guard/shared/queue/src/guards/event_log_hooks/dispatches.rs`) keeps, at an Agent call's `PreToolUse` whose prompt's first line is a `BUILDER-BRIEF` naming an absolute `TREE=<path>`, that tree at `<events dir>-dispatches/<sid>.trees/<call id>`; each line of an agent (`agent_id`) then carries it as `tree`, found by the agent's meta file's `toolUseId` (`filed.rs`'s new `meta_call`, the meta read shared with `meta_brief`). `lane`'s `segment/active.rs` counts a held tree whose path a recent line carries as its `tree` exactly as one it names as its `clone`, whatever task or feature file the line is filed under. The fault was seen happen (477 T745: the line read 2 / 5 at ~14:55Z 2026-12-17 with 5 builders at work, one a session's in-process builder), so the tests were written with the code, not red-first. A real meta file's fields (`toolUseId`, `description`, `agentType`) observed 2026-12-20, method: `cat` of the three newest subagent meta files under `~/.claude/projects/*/*/subagents/`.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: one change, no steps | n/a | n/a | n/a | n/a |

### T02 Approach (checklist part A)

1. **The goal, in the world.** The status line's `Y / X builders active` counts a session's in-process builder while it works, not only while one of its make runs writes a `Phase` line.
2. **The constraints.** 477 T417's count (`active.rs`'s header), 477 T745's two signs kept; the event-log hook never refuses and never prints (`HOOK_EVENTS_LOGGED`).
3. **Where each comes from.** G: the GM 2026-12-12 on `Y / X builders active` (477 T417). O: 477 T745's 2 / 5 at ~14:55Z 2026-12-17.
4. **Do they describe the world here?** Yes: `active.rs` at develop's 2066a76a2d reads only `task`, `clone` and `/proc` cwds; the brief's first line carries `TREE=` (this task's own brief).
5. **The order.** None: the writer and the reader land in one commit; a line written before carries no `tree` and counts as before.
6. **The exits.** Green: `make builder-checks` over `rust/guard/shared/queue` and `rust/gate/crates/lane` clean, the event-log suite green. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `tests/tree.rs` (a builder's line carries its brief's tree; a review's, a mid-prompt marker, a relative tree, no tree, the main session's line, no meta file and a call id not a plain name carry none) and `segment/tests/active.rs`'s `a_held_tree_is_active_by_a_recent_line_carrying_it_as_its_builder_s_tree` (b2 counted by a line filed under another feature and task), both green 2026-12-20.
10. **Before moving a constant.** n/a: `LIVE_S` and `TAIL` unchanged.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The status line's builders active read one fewer than the builders at work while an in-process builder thought or read between make runs, up to `LIVE_S` (900 s, GUESS) at a time (477 T745's 2 / 5 observed 2026-12-17, method: the status line against the builders at work).

**Found and left?** none. (A brief a prompt only names as a file has no `BUILDER-BRIEF` first line, so its builder is counted as before, by its make runs; no such dispatch was found - `make builder-brief` prints the block inline for the prompt.)

**Performance work?** no - one more meta-file read and one missing-file open on each subagent line (the meta file is already read for its `description`).

**Decided by a measurement?** no

<!-- plan-archive: 477 T733 to 477 T753 moved to plan-done.md, 2026-12-18 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-24 -->
### T40 (477 T486's after-reading, filed as 477 T490)

- **Approach**: no code changes. 477 T459's method (`wakes.sh`, unchanged) is run over 2026-12-13T16:24:20Z, when the landing tier's
  runner first ran T486's rules, to 2026-12-15T05:33:35Z, when 477 T546 changed them, and over the part of it after T486 reached
  origin/main (2026-12-14T10:09:42Z). The figures, measured 2026-12-24 (after.sh over the transcript, the lane log and git): 4.9 wakes per task
  ticked on origin/main (296 wakes, 60 tasks) and 2.4 (119, 49), against T459's 1.5, and 19 of 234 lines that would have woken were
  silenced (8%), against the replay's 18%. The record is `docs/records/measurements/2026-12-24/492-t40-owed-wakes-after/results.md`.
- **Decision**: T486's rules and `run-dispatch=runner` stay, though T486's falsifier (1.5 or more) is met by its number: each rule
  only takes wakes away, and the rise is the GM's messages and the landing and correctness tiers' own lines. The falsifier becomes
  waking run-list lines a run-list end above T459's 0.67 (0.62 here), or a wake the session owed missed.

### T40 Approach (checklist part A)

1. **The goal, in the world.** Whether the coordinating session is woken less for what owes it nothing is known, not guessed.
2. **The constraints.** Read-only; T459's method unchanged, so the two readings compare; no code changes.
3. **Where each comes from.** G: RN-191 (the session woken only for what it owes); O: 477 T459's reading and 477 T486's replay.
4. **Do they describe the world here?** Yes: the same transcript and lane log hold both windows, and the script re-run over T459's
   window gives its wakes again.
5. **The order.** After T486 landed and the runner restarted on it; before nothing.
6. **The exits.** Green: the reading recorded and its decision entry written. Red: what failed recorded and the task set
   down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The record's Figures table answers the line's question against both earlier figures.
10. **Before moving a constant.** n/a: the falsifier's line moves, no setting does.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a fix: a measurement.

### T40 Filing checklist (in place of the plan review)

1. **Every figure the line names.** The after-reading, measured 2026-12-24 (after.sh over the transcript, the lane log and git): 4.9 and
   2.4 wakes per task (the record's Figures), against 477 T459's 1.5: the
   same script over its own window gives 23 wakes and 16 ticks, 1.4, one tick more than T459 counted, and against T486's replay (13 of 71,
   18%): 19 of 234, 8%, its rules' table.
2. **The population and the share sampled.** All of it: every wake of the coordinator's transcript, every `owed` line and `run-` move
   of the lane log, and every tick on origin/main in each window. The window is the whole time the rules ran before the next change.
3. **What it must run before.** Nothing waits for it; it waited for T486 to land and the runner and lane wait to restart on it.
4. **What is left and where filed.** `Nothing left.`

**Found and left?** none - the two owed lines said again for each snapshot in that window (`check-red`, `reverts-develop`) no longer
repeat in the lane log, observed 2026-12-24, method: `jq` over its owed lines of 2026-12-17 to 24.

**Performance work?** no

**Decided by a measurement?** kept as they are, the falsifier restated: `docs/process/audits/run-dispatch.md`, its 492 T40 paragraph,
naming `docs/records/measurements/2026-12-24/492-t40-owed-wakes-after/results.md`.

