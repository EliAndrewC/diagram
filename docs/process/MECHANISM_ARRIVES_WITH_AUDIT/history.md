## 2026-11-25: a register, and a check that asks for it (451 T259)

- **Weighed**: the GM's request in `specs/451-time-retro-and-efficiency/request.md` ("2026-11-25: the audit register (451 T259)"): each
  optimization's logic, measurement and falsifier written down, with the day it was last audited, and declined options kept in the same
  way. What a check can see without reading prose, and how it avoids firing on correct work.
- **Taken**: five detectors (`guard_module`, `threshold_constant`, `chain_target`, `landing_step`, `agent_file`), `entry_whole`,
  `delta_alone`, `prose_by_hand` and `overdue_listed`, for the reasons in `why.md`. Replayed over 20 landings (2026-11-26): 9
  detections in 6 of them, each a real mechanism. The threshold words keep 136 of the 228 constants then in scope.
- **Rejected**: a check on rule lines in prose, which would fire on correct work. Entries in JSON, which would hold the reasoning as
  escaped strings. Comparing constants file by file, which would fire on every file split. A second list for declined options, since one
  lister and one cadence serve both. The engine's constants, which are drawing rules.
- **Reopens**: over the last 50 landed tasks, more than 1 in 20 is refused falsely, or more than 1 in 5 of the refusals is escaped (both
  a GUESS, after `docs/process/audits/audit-register.md`).
- **Measurements**:
  - `measurements/results/2026-12-24T12-51-28Z/`: 30 escapes in 2,708 firings; of 40 mechanisms then on `develop` and not on main, 6 had no entry.

## 2026-11-26: a script newly called is a landing step (451 T269)

- **Weighed**: `scripts/state-sync.sh` had joined `make land`'s recipe with no entry asked.
- **Taken**: `landing_step` reads the scripts a landing recipe and the push's own scripts name, new judged over all of them together. Over
  40 landings it fired once, on that script.
- **Rejected**: following what a called script calls, held then to bring in scripts that are no landing's step; taken up by 474 T13.
- **Reopens**: a script only mentioned in a message is refused as called.

## 2026-11-26: a refusal before the first pass counts too (451 T292)

- **Weighed**: the refusal of an unfinished carry-over stood in a file of its own, where the count of landing refusals did not look, and
  landed with no entry asked.
- **Taken**: `landing_step` counts the refusals of that file beside the first pass's.
- **Rejected**: leaving the count to the first pass alone: the check stayed green with that refusal's entry deleted.
- **Reopens**: a landing refusal is written in a third file.

## 2026-11-27: the base the hand-in names (461 T37)

- **Weighed**: work handed in beside other staged work was measured from `origin/main`, so it could be refused for another task's entry.
- **Taken**: `delta_alone` reads the base it is given first, and the point of leaving `origin/main` only where none is.
- **Rejected**: keeping the one base for every asker, which refuses a task for what another added.
- **Reopens**: work is refused for a mechanism it did not add.

## 2026-11-29: out of the builder's checks (462 T592)

- **Weighed**: the GM's ruling in `specs/462-efficiency-backlog/request.md` (2026-11-29, the hand-in's checks) on which checks belong to
  the landing and which to a builder.
- **Taken**: `asked_at_landing`: the first tier no longer asks it, but for a knob.
- **Rejected**: asking it in every builder's run, time spent on what the landing asks again.
- **Reopens**: over the last 50 landed tasks, more than 1 in 10 (a GUESS) meets a batch stopped by a missing entry.

## 2026-11-30: a refusal names the file (464 T146)

- **Weighed**: a batch's refusal named a constant and no file, so the lane could place it on no change and stopped.
- **Taken**: `adder_named_last`.
- **Rejected**: the lane matching the name against each change's added lines: naming the path lets it route the refusal as it does any
  other, reading no diff.
- **Reopens**: a refusal of this check stops the lane as naming no change.

## 2026-12-01: scripts named indirectly (474 T13)

- **Weighed**: three forms `landing_step` missed: a gate added to the push's array, a script called by its caller's own directory, and a
  script a called script calls.
- **Taken**: all three are read, callees to any depth.
- **Rejected**: following files other than shell scripts, which made data files read as landing steps. Binding every variable: one no
  plain loop fills is left as a known miss.
- **Reopens**: a script no plain loop names lands with no entry.

## 2026-12-02: asked at the hand-in (474 T40)

- **Weighed**: nine mechanisms had reached `develop` with no entry. A hand-in asked no landing check, and blocking work goes to main by a
  road that asks none.
- **Taken**: the hand-in asks it, judged against the base the work was applied onto. Reversed by 516 T01.
- **Rejected**: asking it in the correctness tier: that tier judges correctness alone, a red there ejects work, and one already on
  `develop` would hold every batch after it.
- **Reopens**: superseded by the entry of 516 T01.

## 2026-12-19: a filing is asked (494 T50)

- **Weighed**: a session's filing had put figures no entry named on `staging`, and they stopped a batch of 11 hand-ins at the landing's
  first pass, 8.6 minutes in.
- **Taken**: `filing_asked`, by the same check, before `staging` moves.
- **Rejected**: asking it of a filing under `specs/` alone, for the reason `why.md` gives.
- **Reopens**: a batch is stopped by what a filing added.

## 2026-12-23: out of the hand-in (516 T01)

- **Weighed**: the GM's question in `specs/516-lane-builder-followups-11/request.md`, why a hand-in tests anything at all, against the
  hand-in's five checks. This one took 1.8 s of its 52.8 s median first pass.
- **Taken**: `asked_at_landing` covers the hand-in again. The builder's checks took on two of the five; this one stays at the landing.
- **Rejected**: moving it into the builder's checks with those two. 489 T37 asks for that and is open.
- **Reopens**: 489 T37 is decided, or the 462 T592 share is passed.

## 2026-12-23: a filing onto `develop` is asked again (501 T32)

- **Weighed**: a session's filing could reach `develop` with what the landing's first pass refuses, and one such had ended a batch of 53
  changes with nothing landed. Every check of that pass a filing can fail was listed.
- **Taken**: `filing_asked` covers a filing's move of `develop` where it touches an entry or a saved measurement.
- **Rejected**: mending only the check that had stopped that batch, since the others can stop one in the same way.
- **Reopens**: a filing puts on `develop` a mechanism no entry there names.

## 2026-12-24: faults found at the conversion (523 T09)

- **Weighed**: the card against the code. The rules stand as decided; where the code does less, the code is at fault.
- **Taken**: `landing_step` keeps every phase and gate, though the code misses some: the gates are 516 T09's to mend. `entry_whole`'s cost
  to work that never touched the bad entry is 519 T18's.
- **Rejected**: narrowing the card to what the code reads, since no ruling changed the rule.
- **Reopens**: a ruling accepts one of the misses. Three faults had no task when this was written, 523 being at its task limit: the phases
  outside the one file read, the direct road to main that `asked_at_landing` misses, and a guard-log line that names nothing refused.
