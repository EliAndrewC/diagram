# 476-step-11-shakedown - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-06 -->
### T01 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T01 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>


<!-- plan-archive: archived 2026-12-06 -->
## The units T01 writes

One task a unit, numbered by `make task-add`; the families and their counts are 463's Step 11's. Each is filed with `make task-add F=476 TITLE="..." SECTION=<file>`, the file this short section (`{T}` the id), not the default stub of about 2.4K; about 68 units then add about 20K to this plan, not about 165K (the session's ruling and estimate, 2026-12-06):

```md
### {T} (step 11's unit R-<id>, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=<n>`).
```

- **R-G1 to R-G8, R-H1 to R-H15** (twins of 463's step 2 units G and H), **R-T1 to R-T28** (step 3's T), **R-S1 to R-S6** (step 4's S): each its twin's files, their old-shape test cases removed and their test worlds built in the new shape. The files: `make plan-section F=463 STEP=2` (and 3, 4).
- **R-X1 to R-X10**: the tests no unit owns - `tests/hooks/` (27 suites that build an old-shaped world, three to a unit) and `tests/tooling/` (3); measured 2026-12-01 by 463, recounted by T01. The four `tests/hooks/fixtures/` files are dated records, kept.
- **The `/diagram/.clones/` entries with a live reader**: `.tools/`, `.session-clones/`, `.render-sync.log`, `.render-sync.running`, `.render-sync.status` (read by `scripts/sync-with-main.sh`), `.sync.lock` (that script's lock), and `RESEARCH-CLAIMS.md` with its lock (`layout.rs`'s `claims_sheet` fallback). Each moves in the unit that moves its last reader; which unit is T01's choice (463's Step 12, "Except, until step 11").
- **T01's carried notes**: its line lists them (463 T164's, T171's, T174's and T185's reports); each goes into the unit that touches its file.
- **R0, LAST**: `layout.rs`'s old-shape answers and the claim map's routing deleted, an old-shape path then refused naming the migration, with their old-shape cases. It lands after every other unit, since until then the old-shape worlds those units move still need the old arm; each unit before it lands green because the resolver still answers both shapes.
- **Order**: R0 last; any other order among the units is T01's to write in their `(waits: ...)` clauses, as 463's step 3 did.

<!-- plan-archive: archived 2026-12-06 -->
### T27 (step 11's unit R-T2, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=3`, unit T2).


<!-- plan-archive: archived 2026-12-06 -->
### T31 (step 11's unit R-T6, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=3`, unit T6).


<!-- plan-archive: archived 2026-12-06 -->
### T30 (step 11's unit R-T5, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=3`, unit T5).


<!-- plan-archive: T31 to T31 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-06 -->
### T28 (step 11's unit R-T3, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=3`, unit T3).


<!-- plan-archive: archived 2026-12-06 -->
### T03 (step 11's unit R-G1, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=2`, unit G1).

Notes (T01): `session.rs` reads the claim map `/diagram/.clones/.session-clones/`; that read stays until R0 deletes the claim map's routing.


<!-- plan-archive: archived 2026-12-06 -->
### T26 (step 11's unit R-T1, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=3`, unit T1).


<!-- plan-archive: T27 to T27 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T28 to T28 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-06 -->
### T29 (step 11's unit R-T4, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=3`, unit T4).


<!-- plan-archive: T30 to T30 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-06 -->
### T04 (step 11's unit R-G2, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=2`, unit G2).


<!-- plan-archive: archived 2026-12-06 -->
### T39 (step 11's unit R-T14, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=3`, unit T14).


<!-- plan-archive: archived 2026-12-06 -->
### T34 (step 11's unit R-T9, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=3`, unit T9).


<!-- plan-archive: archived 2026-12-06 -->
### T42 (step 11's unit R-T17, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=3`, unit T17).


<!-- plan-archive: archived 2026-12-06 -->
### T05 (step 11's unit R-G3, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=2`, unit G3).

Notes (T01): `tree/verdict.rs`'s message at its line 175 sends a reader to CLAUDE.md 'Session clones': reword it to CLAUDE.md's "Worktrees" (463 T164's report; R0 drops CLAUDE.md's sentence about that name once no message says it). Its read of the claim map `/diagram/.clones/.session-clones/` stays until R0.


<!-- plan-archive: archived 2026-12-06 -->
### T43 (step 11's unit R-T18, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=3`, unit T18).

Notes (T01): `pages/src/runner.rs`'s page-session prompt still says clone: reword it to tree, as `page-session-rules.md` does (463 T174's report). `runner/work.rs`'s read of the claim map and `research_claims.rs`'s `SHEET` (`/diagram/.clones/RESEARCH-CLAIMS.md`, the sealed old sheet a cwd in no repository reads) stay until R0.


<!-- plan-archive: archived 2026-12-06 -->
### T32 (step 11's unit R-T7, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=3`, unit T7).


<!-- plan-archive: archived 2026-12-06 -->
### T40 (step 11's unit R-T15, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=3`, unit T15).

Notes (T01): `maps_moved.rs`'s two messages naming `.clones/.render-sync.log` (its lines 218, 223) are R-S3's, which moves that file and waits on this unit.


<!-- plan-archive: archived 2026-12-06 -->
### T35 (step 11's unit R-T10, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=3`, unit T10).

Notes (T01): Before R-T11 and R-T12: one test module, the chain 463's step 3 kept.


<!-- plan-archive: archived 2026-12-06 -->
### T44 (step 11's unit R-T19, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=3`, unit T19).


<!-- plan-archive: archived 2026-12-06 -->
### T33 (step 11's unit R-T8, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=3`, unit T8).


<!-- plan-archive: T34 to T34 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T35 to T35 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-06 -->
### T06 (step 11's unit R-G4, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=2`, unit G4).


<!-- plan-archive: archived 2026-12-06 -->
### T41 (step 11's unit R-T16, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=3`, unit T16).


<!-- plan-archive: T42 to T42 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T43 to T43 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T44 to T44 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-06 -->
### T46 (step 11's unit R-T21, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=3`, unit T21).


<!-- plan-archive: archived 2026-12-06 -->
### T45 (step 11's unit R-T20, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=3`, unit T20).

Notes (T01): `record/sources.rs`'s `PER_URL` (its line 32) is the last live reader of `/diagram/.clones/.tools/` (15 MB of 2026-09 session scripts, briefs and logs, a record, kept): this unit moves it to `/diagram/.worktrees/.tools/` and the constant with it; the directory's move is a host change, made by the session as the unit lands (463 Step 12's "Except, until step 11").


<!-- plan-archive: T46 to T46 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-06 -->
### T51 (step 11's unit R-T26, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=3`, unit T26).


<!-- plan-archive: archived 2026-12-06 -->
### T48 (step 11's unit R-T23, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=3`, unit T23).


<!-- plan-archive: archived 2026-12-06 -->
### T52 (step 11's unit R-T27, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=3`, unit T27).


<!-- plan-archive: archived 2026-12-06 -->
### T47 (step 11's unit R-T22, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=3`, unit T22).


<!-- plan-archive: T48 to T48 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-06 -->
### T08 (step 11's unit R-G6, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=2`, unit G6).


<!-- plan-archive: archived 2026-12-06 -->
### T38 (step 11's unit R-T13, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=3`, unit T13).


<!-- plan-archive: T39 to T39 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T40 to T40 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T41 to T41 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T45 to T45 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T47 to T47 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-06 -->
### T49 (step 11's unit R-T24, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=3`, unit T24).


<!-- plan-archive: archived 2026-12-06 -->
### T09 (step 11's unit R-G7, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=2`, unit G7).


<!-- plan-archive: archived 2026-12-06 -->
### T55 (step 11's unit R-S2, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=4`, unit S2).

Notes (T01): `failed-open-log.sh`'s read of the claim map `$main/.clones/.session-clones/` (its lines 63, 64) stays until R0.


<!-- plan-archive: archived 2026-12-06 -->
### T53 (step 11's unit R-T28, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=3`, unit T28).


<!-- plan-archive: archived 2026-12-06 -->
### T50 (step 11's unit R-T25, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=3`, unit T25).

Notes (T01): The comment at `task_add/tests.rs`'s line 826 ("two worktrees of one clone") still says clone: reword it to tree (463 T174's report).


<!-- plan-archive: T51 to T51 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T52 to T52 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T53 to T53 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-06 -->
### T57 (step 11's unit R-S4, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=4`, unit S4).


<!-- plan-archive: archived 2026-12-06 -->
### T59 (step 11's unit R-S6, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=4`, unit S6).

Notes (T01): It owns its own suite, `tests/hooks/test-queue-and-wait-layout.sh` (both layouts, 463 T074).


<!-- plan-archive: archived 2026-12-06 -->
### T58 (step 11's unit R-S5, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=4`, unit S5).

Notes (T01): `page-session.sh`'s header still says clone: reword it to tree, as `page-session-rules.md` does (463 T174's report).


<!-- plan-archive: T59 to T59 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-06 -->
### T10 (step 11's unit R-G8, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=2`, unit G8).


<!-- plan-archive: archived 2026-12-06 -->
### T63 (step 11's unit R-X4, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes" (R-X, the tests no unit owns). Its files: tests/hooks/test-no-branch-hooks.sh, tests/hooks/test-claims-file-hooks.sh, tests/hooks/test-make-only-hooks.sh.

The count: T01's recount, 2026-12-06 (the narrow census's test pattern, 463 plan "FR-004's list", as `git grep -l` over `tests/hooks/*.sh` and `tests/tooling`): 34 suites and 3 `tests/tooling` files, against 463's 27 and 3; `test-sync-with-main.sh` went to R-S3 and `test-queue-and-wait-layout.sh` to R-S6, their twins, and the other 35 files to R-X1 to R-X12, the largest alone. The four `tests/hooks/fixtures/` files are dated records, kept.


<!-- plan-archive: archived 2026-12-06 -->
### T61 (step 11's unit R-X2, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes" (R-X, the tests no unit owns). Its files: tests/hooks/test-readme-hooks.sh, tests/hooks/test-state-sync.sh.

The count: T01's recount, 2026-12-06 (the narrow census's test pattern, 463 plan "FR-004's list", as `git grep -l` over `tests/hooks/*.sh` and `tests/tooling`): 34 suites and 3 `tests/tooling` files, against 463's 27 and 3; `test-sync-with-main.sh` went to R-S3 and `test-queue-and-wait-layout.sh` to R-S6, their twins, and the other 35 files to R-X1 to R-X12, the largest alone. The four `tests/hooks/fixtures/` files are dated records, kept.


<!-- plan-archive: archived 2026-12-06 -->
### T64 (step 11's unit R-X5, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes" (R-X, the tests no unit owns). Its files: tests/hooks/test-blocked-fetch-hooks.sh, tests/hooks/test-context-cap-hooks.sh, tests/hooks/test-gm-tree-hooks.sh.

The count: T01's recount, 2026-12-06 (the narrow census's test pattern, 463 plan "FR-004's list", as `git grep -l` over `tests/hooks/*.sh` and `tests/tooling`): 34 suites and 3 `tests/tooling` files, against 463's 27 and 3; `test-sync-with-main.sh` went to R-S3 and `test-queue-and-wait-layout.sh` to R-S6, their twins, and the other 35 files to R-X1 to R-X12, the largest alone. The four `tests/hooks/fixtures/` files are dated records, kept.


<!-- plan-archive: archived 2026-12-06 -->
### T54 (step 11's unit R-S1, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=4`, unit S1).

Notes (T01): The Makefile's echo at its line 1496 sends a reader to CLAUDE.md 'Session clones': reword it to CLAUDE.md's "Worktrees" (463 T164's report).


<!-- plan-archive: T55 to T55 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-06 -->
### T62 (step 11's unit R-X3, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes" (R-X, the tests no unit owns). Its files: tests/hooks/test-land-tooling.sh, tests/hooks/test-l7r-guard.sh, tests/hooks/test-main-tree-hooks.sh.

The count: T01's recount, 2026-12-06 (the narrow census's test pattern, 463 plan "FR-004's list", as `git grep -l` over `tests/hooks/*.sh` and `tests/tooling`): 34 suites and 3 `tests/tooling` files, against 463's 27 and 3; `test-sync-with-main.sh` went to R-S3 and `test-queue-and-wait-layout.sh` to R-S6, their twins, and the other 35 files to R-X1 to R-X12, the largest alone. The four `tests/hooks/fixtures/` files are dated records, kept.


<!-- plan-archive: T63 to T63 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T64 to T64 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-06 -->
### T65 (step 11's unit R-X6, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes" (R-X, the tests no unit owns). Its files: tests/hooks/test-idle-tests-hooks.sh, tests/hooks/test-pair-hooks.sh, tests/hooks/test-escalation-hooks.sh.

The count: T01's recount, 2026-12-06 (the narrow census's test pattern, 463 plan "FR-004's list", as `git grep -l` over `tests/hooks/*.sh` and `tests/tooling`): 34 suites and 3 `tests/tooling` files, against 463's 27 and 3; `test-sync-with-main.sh` went to R-S3 and `test-queue-and-wait-layout.sh` to R-S6, their twins, and the other 35 files to R-X1 to R-X12, the largest alone. The four `tests/hooks/fixtures/` files are dated records, kept.


<!-- plan-archive: archived 2026-12-06 -->
### T71 (step 11's unit R-X12, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes" (R-X, the tests no unit owns). Its files: tests/hooks/test-layout-world.sh, tests/hooks/test-static-run.sh, tests/tooling/fixtures/brief_load/g1-check-a.md, tests/tooling/fixtures/brief_load/owed-buildings-1.md, tests/tooling/fixtures/brief_load/s-write.md.

The count: T01's recount, 2026-12-06 (the narrow census's test pattern, 463 plan "FR-004's list", as `git grep -l` over `tests/hooks/*.sh` and `tests/tooling`): 34 suites and 3 `tests/tooling` files, against 463's 27 and 3; `test-sync-with-main.sh` went to R-S3 and `test-queue-and-wait-layout.sh` to R-S6, their twins, and the other 35 files to R-X1 to R-X12, the largest alone. The four `tests/hooks/fixtures/` files are dated records, kept.

Notes (T01): `test-layout-world.sh` and `test-static-run.sh` match in comments only; the three `tests/tooling` fixtures are recorded briefs, one line each.


<!-- plan-archive: archived 2026-12-06 -->
### T69 (step 11's unit R-X10, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes" (R-X, the tests no unit owns). Its files: tests/hooks/test-gate-hooks.sh, tests/hooks/test-l7r-gate.4.sh, tests/hooks/test-l7r-gate.6.sh.

The count: T01's recount, 2026-12-06 (the narrow census's test pattern, 463 plan "FR-004's list", as `git grep -l` over `tests/hooks/*.sh` and `tests/tooling`): 34 suites and 3 `tests/tooling` files, against 463's 27 and 3; `test-sync-with-main.sh` went to R-S3 and `test-queue-and-wait-layout.sh` to R-S6, their twins, and the other 35 files to R-X1 to R-X12, the largest alone. The four `tests/hooks/fixtures/` files are dated records, kept.


<!-- plan-archive: archived 2026-12-06 -->
### T68 (step 11's unit R-X9, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes" (R-X, the tests no unit owns). Its files: tests/hooks/test-builder-brief-hooks.sh, tests/hooks/test-builder-pool-hooks.sh, tests/hooks/test-check-bundle-hooks.sh.

The count: T01's recount, 2026-12-06 (the narrow census's test pattern, 463 plan "FR-004's list", as `git grep -l` over `tests/hooks/*.sh` and `tests/tooling`): 34 suites and 3 `tests/tooling` files, against 463's 27 and 3; `test-sync-with-main.sh` went to R-S3 and `test-queue-and-wait-layout.sh` to R-S6, their twins, and the other 35 files to R-X1 to R-X12, the largest alone. The four `tests/hooks/fixtures/` files are dated records, kept.


<!-- plan-archive: T69 to T69 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-06 -->
### T92 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T92 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: archived 2026-12-06 -->
### T02 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T02 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>


<!-- plan-archive: T03 to T03 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T04 to T04 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T05 to T05 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T06 to T06 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-06 -->
### T70 (step 11's unit R-X11, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes" (R-X, the tests no unit owns). Its files: tests/hooks/test-review-gate.sh, tests/hooks/test-engine-freeze-hooks.sh, tests/hooks/test-parts.3.sh.

The count: T01's recount, 2026-12-06 (the narrow census's test pattern, 463 plan "FR-004's list", as `git grep -l` over `tests/hooks/*.sh` and `tests/tooling`): 34 suites and 3 `tests/tooling` files, against 463's 27 and 3; `test-sync-with-main.sh` went to R-S3 and `test-queue-and-wait-layout.sh` to R-S6, their twins, and the other 35 files to R-X1 to R-X12, the largest alone. The four `tests/hooks/fixtures/` files are dated records, kept.

Notes (T01): `test-engine-freeze-hooks.sh` and `test-parts.3.sh` match in comments only: reworded or kept as history.


<!-- plan-archive: T71 to T71 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-06 -->
### T73 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T73 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: archived 2026-12-06 -->
### T81 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T81 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: archived 2026-12-06 -->
### T75 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T75 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: archived 2026-12-06 -->
### T87 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T87 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: archived 2026-12-06 -->
### T79 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T79 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: T81 to T81 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-06 -->
### T36 (step 11's unit R-T11, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=3`, unit T11).

Notes (T01): After R-T10, before R-T12 (463's chain).


<!-- plan-archive: archived 2026-12-06 -->
### T66 (step 11's unit R-X7, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes" (R-X, the tests no unit owns). Its files: tests/hooks/test-finished-run-hooks.sh, tests/hooks/test-pool-idle-hooks.sh, tests/hooks/test-review-tree.sh.

The count: T01's recount, 2026-12-06 (the narrow census's test pattern, 463 plan "FR-004's list", as `git grep -l` over `tests/hooks/*.sh` and `tests/tooling`): 34 suites and 3 `tests/tooling` files, against 463's 27 and 3; `test-sync-with-main.sh` went to R-S3 and `test-queue-and-wait-layout.sh` to R-S6, their twins, and the other 35 files to R-X1 to R-X12, the largest alone. The four `tests/hooks/fixtures/` files are dated records, kept.


<!-- plan-archive: archived 2026-12-06 -->
### T67 (step 11's unit R-X8, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes" (R-X, the tests no unit owns). Its files: tests/hooks/test-workflow-hooks.sh, tests/hooks/test-new-file-hooks.sh, tests/hooks/test-l7r-gate.3.sh.

The count: T01's recount, 2026-12-06 (the narrow census's test pattern, 463 plan "FR-004's list", as `git grep -l` over `tests/hooks/*.sh` and `tests/tooling`): 34 suites and 3 `tests/tooling` files, against 463's 27 and 3; `test-sync-with-main.sh` went to R-S3 and `test-queue-and-wait-layout.sh` to R-S6, their twins, and the other 35 files to R-X1 to R-X12, the largest alone. The four `tests/hooks/fixtures/` files are dated records, kept.


<!-- plan-archive: T68 to T68 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T70 to T70 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-06 -->
### T11 (step 11's unit R-H1, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=2`, unit H1).


<!-- plan-archive: archived 2026-12-06 -->
### T88 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T88 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: archived 2026-12-06 -->
### T82 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T82 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: archived 2026-12-06 -->
### T90 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T90 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: archived 2026-12-06 -->
### T91 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T91 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>


<!-- plan-archive: T92 to T92 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-06 -->
### T86 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T86 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: T87 to T87 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T88 to T88 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-06 -->
### T07 (step 11's unit R-G5, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=2`, unit G5).

Notes (T01): `event_log_hooks.rs`'s read of the claim map `/diagram/.clones/.session-clones/` stays until R0.


<!-- plan-archive: T08 to T08 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T09 to T09 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T10 to T10 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T11 to T11 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-06 -->
### T89 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T89 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: T90 to T90 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T91 to T91 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-06 -->
### T37 (step 11's unit R-T12, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=3`, unit T12).

Notes (T01): After R-T11 (463's chain).


<!-- plan-archive: T38 to T38 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T49 to T49 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T50 to T50 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T54 to T54 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-06 -->
### T96 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T96 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>


<!-- plan-archive: archived 2026-12-06 -->
### T85 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T85 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: T86 to T86 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T89 to T89 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-06 -->
### T77 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T77 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: archived 2026-12-06 -->
### T98 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T98 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>


<!-- plan-archive: archived 2026-12-06 -->
### T13 (step 11's unit R-H3, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=2`, unit H3).


<!-- plan-archive: archived 2026-12-06 -->
### T12 (step 11's unit R-H2, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=2`, unit H2).

Notes (T01): `clone_sync_hooks.rs`'s messages that name CLAUDE.md 'Session clones' (its lines 468, 480, 491, 526) and `docs/session-clones.md` (576, 703): reword them to CLAUDE.md's "Worktrees" and `docs/worktrees.md` (463 T164's report). Its read of the claim map `/diagram/.clones/.session-clones/` stays until R0. R-X1 (its suite, `tests/hooks/test-clone-sync-hooks.sh`) waits on this unit.


<!-- plan-archive: T13 to T13 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-06 -->
### T99 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T99 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>


<!-- plan-archive: archived 2026-12-06 -->
### T56 (step 11's unit R-S3, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=4`, unit S3).

Notes (T01): This unit moves `/diagram/.clones/`'s `.sync.lock`, `.render-sync.log`, `.render-sync.running` and `.render-sync.status` to `/diagram/.worktrees/` (`sync-with-main.sh` their last reader), and with them: `maps_moved.rs`'s two messages naming `.render-sync.log` (lines 218, 223; after R-T15, which owns the file), `land/backup.rs`'s doc comment at its line 10 naming `.clones/.sync.lock`, and `docs/worktrees.md` "The layout"'s host-state bullet, which says they stay until step 11 (463 T164's report). It owns its suite `tests/hooks/test-sync-with-main.sh` (126 old-shape lines), which the move turns red. `sync-with-main.sh`'s (line 216) and `tool-source.sh`'s (line 10) `docs/session-clones.md` pointers: reworded to `docs/worktrees.md` (463 T164). The files' move is a host change, made by the session as the unit lands, while no render-sync runs.


<!-- plan-archive: T57 to T57 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T58 to T58 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-07 -->
### T14 (step 11's unit R-H4, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=2`, unit H4).


<!-- plan-archive: archived 2026-12-07 -->
### T15 (step 11's unit R-H5, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=2`, unit H5).

Notes (T01): A fourth file added by T01: `repo_safety_hooks.rs`, its message at line 161 naming CLAUDE.md "Session clones" - reword it to CLAUDE.md's "Worktrees" (463 T164's report), the wording only.


<!-- plan-archive: archived 2026-12-07 -->
### T16 (step 11's unit R-H6, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=2`, unit H6).

Notes (T01): If this unit renames the `CLONE=` key `coordinator_hooks.rs` writes (its line 433), `.claude/agents/spec-cycle.md` changes to match (463 T171's report).


