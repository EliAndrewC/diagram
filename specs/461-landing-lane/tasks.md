# Tasks - feature 461, the landing lane

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `plan.md` (CLEAR at round 3: D1-D15 and its phases 0 to 5), `spec.md` (US1-US5, FR-001 to FR-010), `data-model.md`,
`contracts/lane-cli.md`, `quickstart.md`, `research.md` (R1-R3).

Every task is tooling, so every task is `research: rendering`. Each task is one plan phase item, sized for one builder (at most three
jobs, `scripts/container/builder-brief.md`), and leaves the session a working route when it lands (plan, "The phases - each usable
on its own"). Each line names its files, its D-numbers, its Verify (the plan's) and its order. A task whose files include a HELD
file (`rust/guard/src/**` but its tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit
FILE=<file> WHY="<reason>"` for each before the first edit. Each new refusal's test is written first and seen red, then the check
deleted and the test seen red again (constitution XVIII). New code owes 100% line coverage from its own tests (plan, X). American
spellings, hyphens only.

**Ready now** (nothing blocks them): T01, T03, T04, T05. T02 is ready once T01 lands. Every other phase-1 task waits on T05, the
baseline taken before the first code edit (plan, XIII).

**The 451 parts this feature takes over** (spec, "Taken over from feature 451"), each carried by the task named: T302 part 1 (T03
confirms it), T302 part 4 (T30), T307 part 2 (T06), T307 part 3 (T14), T307 part 1 and the T307 box (T27), T308 (T16), T405 (T28),
T415 (T26). Not taken over but answered: 451 T525, its removal replaced by D1, carried by T30. Their 451 boxes were closed at the move
of 2026-11-27 (feature 462, FR-003), each pointing to the task here that carries it; T302's parts 2 and 3 moved to feature 462 as
`451 T302`.

## Occasions

- none: tooling only - the gate's land, task, tree and new lane crates, the guard's shared queue and its gate-write, pool-idle,
  stall-watchdog and clone-sync guards, the Makefile and `scripts/`; no map feature, sheet, glyph, placement rule or research page
  changes.

## Dependencies

Phase 0 (T01-T04) changes nothing for the session. Phase 1 (T05-T10) is the hand-in: T05 first, then T06 and T07 side by side, T08
after both, T09 after T07, T10 after T08. Phase 2 (T11-T23) is the lane: T11, then T12 and T13, T14 after both, then T15-T22 as each
line says, T23 the phase's real batch last. Phase 3 (T24-T26) after T23. Phase 4 (T27-T30) after phase 3 is in use. Phase 5 (T31)
over the first like window after phase 3 is the route.

## Implementation strategy

Land phase by phase: each phase is a working route on its own (constitution XV), so a blocked phase stops none before it. Phase 1
alone already moves the night's refusals before a gate onto the builder with the context; phase 2 takes integration out of the
coordinator (US1, US3); phase 3 the whole red path (US4, US5); phase 4 makes the lane the one route; phase 5 measures it.

## Tasks

### Phase 0 - the record (no engine code; plan, "The phases")

### Phase 1 - the hand-in (US2, FR-002; D3, D4, D14)

### Phase 2 - the lane (US3, FR-003, FR-005; D1, D2, D5, D6 steps 1, 2 and 4, D7, D8, D9, D13, D14)

### Phase 3 - the whole red path (US4, US5, FR-004; D5, D6 steps 3 and 5, D7, D14)

### Phase 4 - the one route (FR-001, FR-008; D10, D11)

### Phase 5 - the after-measurement (FR-006, FR-007, FR-010; D12, D13)

- [ ] T191 gate-write: make targets that write a tracked record outside specs/ or only on a flag still pass into a gated tree - download-add (research/to-download.md), budget-change (dev/work-budget-changes.jsonl), feature-report WRITE=1 (specs/<f>/report.md): each measured seen 2026-11-29 by preflight --tree-check --would-write (exit 1); rust/guard/src/guards/gate_write_hooks.rs MAKE_WRITE holds by target name alone, so feature-report needs its WRITE= read (a plain run is a read) - left by 461 T80
      research: rendering
- [ ] T198 T31's comparison is over a window D12's likeness test calls NOT LIKE: 2026-11-29T08:46Z-16:46Z held 1.51 builder trees (the night 3.19, band 0.5; median load 12.1 against 14.1, inside its band), with 2.03 h of no builder tree at all (12:08Z-14:10Z) and the pool at four places; no 8 h window after the switch passes, so either rerun dev/measurements/2026-11-29/461-t31-after/ (after-figures.py like, after-tokens.py, after-lane.py) over the first LIKE window, or the GM restates the band (trees held within 0.5 of the night's, a GUESS knob) for a pool that now runs two to four builders; observed 2026-11-29, method: output-like.txt and output-pieces.txt there
      research: rendering
- [ ] T201 a departure's refusal names no queue line for a pick that waits: 461 T157 (edits ~/.claude/settings.json, the GM's to approve) stood first 08:59Z-12:05Z on 2026-11-29 and was passed on SCHED_OK 22 times with the same ground, where one make queue-add F=461 T=T157 WAITS=GM line quiets it for every later brief; the refusal (rust/gate/crates/task/src/builder_brief.rs, departure) offers only SCHED_OK - name the WAITS line beside it, or after a pick's second escape on one ground; measured by 461 T83 (dev/measurements/2026-11-29/461-t83-us6/results.md)
      research: rendering
- [ ] T202 T83 part 2 rerun over the first LIKE window: its count (2026-11-29 08:46Z-17:21Z: 42 of 59 free trees given to work ranked below the pick, 41 on SCHED_OK, 1 with none - 464 fix-up r34 at 09:12:37Z, where the live brief found no departure and the replay of today's reader does, the one disagreement of 59) is over a window D12 calls NOT LIKE (1.51 builder trees held against the night's 3.19); rerun replay.py, analyze.py and escapes.py of dev/measurements/2026-11-29/461-t83-us6/ over the first like window (as T198 does for T31), and trace r34's disagreement
      research: rendering
- [ ] T203 coordinator-hooks still does not see git pull, reset, revert, clean, a whole-tree checkout or a patch on stdin in the clone, and reads stash pop|apply as a write of the whole clone (a stash of tasks.md alone is refused): count them in the main session's transcript since T148 landed (dev/measurements/2026-11-29/461-t92-t148/git-writes.py's replay) and build them only if one wrote a held file (rust/guard/shared/src/tree/written.rs, rust/guard/src/guards/coordinator_hooks.rs; found by T148) Also (the round arbiter's ask:lane-24-fixup, 2026-11-29): a same-call `git diff ... > p; git apply p` of a free file is held as a write of the clone (git-writes.tsv 04:44:24Z); escape COORDINATOR_EDIT_OK; make it pass while 17:03:53Z's held-file shape stays refused, both pinned in coordinator_hooks' test.
      research: rendering
- [ ] T236 make task-tag F= T= TAG=blocking|bugfix tags an existing box (461 T224's builder: T229's refusal says to edit the box by hand, and T228's ranking reads the tag)
      research: rendering
- [ ] T241 [bugfix] 461 T229's deferred-defect Stop rule fires on tasks already built and on origin/main awaiting only their tick (2026-11-30 ~09:20Z: the final message named 464 T124/T72/T78 and 461 T237/T92 as owed ticks after repair r70, and each was read as a deferred open defect): a task whose done ref or hand-in commit is on origin/main or staging is not deferred - skip it, as the promise rule skips a task already briefed
      research: rendering
- [ ] T242 D12's likeness test passes no window under the three tiers: the LOAD band, not the trees band, is what fails - every 8 h window from 2026-11-29T08:46Z to 2026-11-30T10:24Z (106, 10-min steps) misses; the 42 inside the trees band (starts 19:26Z-02:16Z, 2.69-3.25 trees) read median load 21.2-26.0 against the band 10.6-17.6, because the correctness tier and the lane's gates run beside the builders uncounted (median load at 3 trees 26.6 against the night's 13.7, at 4 30.6 against 17.1); the GM restates the load band (LIKE_LOAD_BAND 0.75,1.25, a GUESS knob) or D12 reads load per tree held, before T198 and T202 can rerun; dev/measurements/2026-11-30/461-t198-like-scan/results.md, after-figures.py scan
      research: rendering
- [ ] T243 D12's load band cannot be restated into a likeness condition by netting the tiers out: under the three tiers the machine sits at its build-slot ceiling (slot waits 672 min in 14.8 h after the switch against 16.5 min in the night's 10 h), so gate-free load at the night's 3 trees is 28.2 against 10.2 and the net test's passes are pad artifacts (first LIKE start 19:26Z at LIKE_NET_PAD 0, 20:56Z at 120, none at 600); restate D12 as trees band and span only, load reported beside (the first such window 2026-11-29T19:26Z-2026-11-30T03:26Z), or test slot-wait minutes per tree-hour, then rerun T198 and T202; dev/measurements/2026-11-30/461-t242-net-load/results.md, after-figures.py scan --net, nettable
      research: rendering
