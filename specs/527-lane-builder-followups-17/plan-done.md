# 527-lane-builder-followups-17 - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-25 -->
### T16 (503 T42 held entries 2.12 and 2.15 because MEASURED_MAX_BUILDERS was not converted; 523 T08 has converted it since)

- **Approach**: entries 2.12 (the host's io is reported, not deciding, 2026-12-05) and 2.15 (the parallel builders the measurements
  support are pre-approved, 2026-11-26) of `docs/gm-rulings/part-2.md` are copied whole into `rulings-2026-12-05/part-2.md` and
  `rulings-2026-11-26/part-2.md` of `specs/503-top-level-tidy/`, and compared by script on 2026-12-24: the same. The card says each:
  `count_recorded`, that a count the measurements support is set unasked; `stepped_by_sampler`, that a reading measured to tell nothing
  of the builders' speed is only reported. `history.md` has an entry for each, naming its dated file.
- **The kill by the memory guard**: `count_recorded`'s words that it sends a count back come out of the card and `why.md`. Cause: 516 T80
  wrote the trial's own bound as part of the GM's ruling. The other places with the same cause, found by `git grep` for the guard over the
  decision's folder: `ident.json`'s trigger and the reading advice in `measurements/CLAUDE.md`, both mended. Left: the dated records of the trial
  (`docs/process/process-decisions/part-8.md`), which say what was decided then. No code reads such a rule: no count is moved by a kill.
- **Pointers**: the documents that sent a reader to `docs/gm-rulings.md` for these entries name the dated files, and their lines in
  `specs/503-top-level-tidy/sorting/rulings-a.md` say they are moved. The source entries stay until 503 T73.

### T16 Approach (checklist part A)

1. **The goal, in the world.** The GM's words on both stand in dated files that outlive `docs/gm-rulings/`, and the decision says his rules
   and none that is not his.
2. **The constraints.** His words copied whole (503 FR-018); no file of the decision quotes him; the source stays until 503 T73.
3. **Where each comes from.** G: his words of 2026-11-26, 2026-12-05 and 2026-12-24 (RN-255); O: the sorting of 503 T26.
4. **Do they describe the world here?** Yes: the knob `host-io-report-only` is on, read by `make tiers` on 2026-12-24.
5. **The order.** After the decision's conversion, before 503 T73.
6. **The exits.** Green: the comparison says the same, the card has the rules and the history names the files. Red: what failed
   recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The comparison's `same`, twice.
10. **Before moving a constant.** n/a: no count, line or setting moves.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Unmended, the card tells a session to lower the count at a kill, which hides the fault that caused it, and 503 T73
    would delete both entries.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T16 Filing checklist (in place of the plan review)

1. **Every figure the line names.** none new: the words of both entries copied and compared the same, measured 2026-12-24 (a script comparing the copies)
2. **The population and the share sampled.** entries 2.12 and 2.15 of docs/gm-rulings/part-2.md, both
3. **What it must run before.** 503 T73, which deletes docs/gm-rulings
4. **What is left and where filed.** Nothing left.

