# 480-teapot-prices - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-07 -->
### T03 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T03 Approach (checklist part A)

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

<!-- plan-archive: archived 2026-12-14 -->
### T08 (the pages tree's 480 S2/C2 commits refused by make file-staged on md-size)

- **Approach**: the pages tree's five 480 commits (observed 2026-12-13, method: `git log` of the pages tree past its merge base with `staging`; 1ed554a01d, f061fe361e, 4cdd4c4a11, 1658f1512c, d5e60e689a) are applied
  uncommitted onto `staging`'s tip in pool tree b2 (`git cherry-pick -n`) and handed in as this task's one commit, so they reach
  `staging` without the pages tree's own file-staged. Their one conflict: f061fe361e appended download entry 338 (Otsukawa's
  諸品直段書上帳, the Handa city history) to `research/to-download.md`, which `staging` no longer has (477 T202 rolled it into
  `research/to-download/part-NNN.md`). The entry is carried whole to the end of the last part, `part-026.md`, and the old file
  stays deleted. The handoff's line "added to research/to-download.md as 338" names the part instead.
  Red, observed 2026-12-13, method: `git show d5e60e689a:research/to-download.md | wc -c` is 402,335 bytes, past the 20,000-byte
  bar (the task line's figure). Green, observed 2026-12-13, method: `part-026.md` reads 15,928 bytes (14,265 before) and 338 is
  the next number after its 337; `l7r-gate.sh check md-size` names no file of this change; `make record CHECK=1` builds cleanly
  (4,471 pages); `check house-style-delta` passes. No crate changed, so no `make builder-checks`.
  The pages tree itself is not synced here: the brief confines this builder to b2. Its five commits stand on `staging` through
  this hand-in (observed 2026-12-13, method: the same `git log`), so its next sync drops them as already present.

### T08 Approach (checklist part A)

1. **The goal, in the world.** 480's S2/C2 research work (the 0359 page, its notes and originals, the Tokoname museum source,
   the archive copy, the attempts log, the briefs) stands on `staging`, so 480 T02 can run.
2. **The constraints.** The download list's parts each within the 20,000-byte bar (477 T202); an entry's number is the next
   after the list's last (`make download-add`).
3. **Where each comes from.** G: the task line. O: the byte counts above.
4. **Do they describe the world here?** Yes: `part-026.md`'s last entry is 337, measured 2026-12-13 (grep of its `### ` headings).
5. **The order.** Before 480 T02.
6. **The exits.** Green: the hand-in commits on `staging`'s tip. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** md-size names no file of the change; the record builds.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The finding: 480 T02 cannot run while the S2/C2 work is off `staging`.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

