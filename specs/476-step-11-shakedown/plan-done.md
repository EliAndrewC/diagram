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


