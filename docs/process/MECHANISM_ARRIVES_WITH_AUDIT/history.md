## 2026-11-25: a register, and a check that asks for it (451 T259)

- **Weighed**: the GM's request in `specs/451-time-retro-and-efficiency/request.md` ("2026-11-25: the audit register (451 T259)"): each
  optimization's logic, measurement and falsifier written down, with the day it was last audited, and declined options kept in the same
  way. What a check can see without reading prose, and how it avoids firing on correct work.
- **Taken**: five detectors (`guard_module`, `threshold_constant`, `chain_target`, `landing_step`, `agent_file`), `entry_whole`,
  `delta_alone`, `prose_by_hand` and `overdue_listed`, for the reasons in `why.md`. Replayed over 20 landings (2026-11-26): 9
  detections in 6 of them, each a real mechanism. The threshold words keep 136 of the 228 constants then in scope.
  Answers RN-085 with `guard_module`.
- **Rejected**: a check on rule lines in prose, which would fire on correct work. Entries in JSON, which would hold the reasoning as
  escaped strings. Comparing constants file by file, which would fire on every file split. A second list for declined options, since one
  lister and one cadence serve both.
- **Reopens**: over the last 50 landed tasks, more than 1 in 20 is refused falsely (a GUESS, after
  `docs/process/audits/audit-register.md`), or the escapes in their span, each taken as a task of its own (a bound from above, since the
  guard log names no task), pass 1 in 20 (a GUESS, set 2026-12-24 by 524 T02 to match the first; that file's own escape threshold is a
  share of refusals).
- **Measurements**:
  - `measurements/results/2026-12-24T12-51-28Z/`: 30 escapes in 2,708 firings; of 40 mechanisms then on `develop` and not on main, 6 had no entry.

## 2026-11-26: a script newly called is a landing step (451 T269)

- **Weighed**: `scripts/state-sync.sh` had joined `make land`'s recipe with no entry asked.
- **Taken**: `landing_step` reads the scripts a landing recipe and the push's own scripts name, new judged over all of them together. Over
  40 landings it fired once, on that script.
- **Rejected**: following what a called script calls: left to a follow-up task, and taken up by 474 T13.
- **Reopens**: a script only mentioned in a message is refused as called.

## 2026-11-26: a refusal before the first pass counts too (451 T292)

- **Weighed**: the refusal of an unfinished carry-over stood in a file of its own, where the count of landing refusals did not look, and
  landed with no entry asked (451 T292's plan section, T292-D8, found by its plan review's second round).
- **Taken**: `landing_step` counts the refusals of that file beside the first pass's.
- **Rejected**: leaving the count to the first pass alone: the check stayed green with that refusal's entry deleted (T292-D8).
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
- **Rejected**: the lane matching the name against each change's added lines. 464 T146's line offers both repairs and gives no reason for
  the choice.
- **Reopens**: a refusal of this check stops the lane as naming no change.

## 2026-12-01: scripts named indirectly (474 T13)

- **Weighed**: three forms `landing_step` missed: a gate added to the push's array, a script called by its caller's own directory, and a
  script a called script calls.
- **Taken**: all three are read, callees to any depth. No ruling widened the rule: the task's line alone asks for the callees.
- **Rejected**: following files other than shell scripts: following `l7r-gate.sh` named two data files, `scripts/container/*.pin`, as
  landing scripts (commit a483eb9248). Binding every variable: one no plain loop fills is left as a known miss (the same commit, which
  gives no reason).
- **Reopens**: a script no plain loop names lands with no entry.

## 2026-12-02: asked at the hand-in (474 T40)

- **Weighed**: nine mechanisms had reached `develop` with no entry. A hand-in asked no landing check, and blocking work goes to main by a
  road that asks none.
- **Taken**: the hand-in asks it, judged against the base the work was applied onto. Reversed by 516 T01.
- **Rejected**: asking it in the correctness tier: that tier judges correctness alone, a red there ejects work, and one already on
  `develop` would hold every batch after it (commit 7041ad65ac; 474 T40's line allows either place).
- **Reopens**: superseded by the entry of 516 T01.

## 2026-12-19: the guards' directories read from one list (494 T40, 494 T41)

- **Weighed**: the guards moved out of the rule's two directories into crates of their own, and four tools each held a copy of the
  directories, this check among them: the copies kept in step, or one list for all.
- **Taken**: one list, `MODULE_DIRS`, which `guard_module` reads (494 T41's plan section). A directory where guards stood before stays on
  it, for commits made before the split.
- **Rejected**: the four copies; the plan section gives no reason. No source weighs the wider reach for this rule by itself.
- **Reopens**: a guard lands in a directory the list does not hold.

## 2026-12-19: a filing is asked (494 T50)

- **Weighed**: a session's filing had put figures no entry named on `staging`, and they stopped a batch of 11 hand-ins at the landing's
  first pass, 8.6 minutes in.
- **Taken**: `filing_asked`, by the same check, before `staging` moves.
- **Rejected**: none recorded: 494 T50's line and plan section name no option turned down.
- **Reopens**: a batch is stopped by what a filing added.

## 2026-12-23: out of the hand-in (516 T01)

- **Weighed**: the GM's question in `specs/516-lane-builder-followups-11/request.md`, why a hand-in tests anything at all, against the
  hand-in's five checks. The five took a median of 52.8 s, this one 1.8 s in a run by hand
  (`docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2026-12-23/516-t01-hand-in-steps/results.md`). The ruling carried out, which the task's line credits to the
  GM (2026-12-23): a hand-in compiles nothing and runs again nothing the builder has run.
- **Taken**: `asked_at_landing` covers the hand-in again. The builder's checks asked three of the five already and took on
  one, md-size. 516 T01's line asks for this one to move there too; it was held back and stays at the landing, as 516 T01's plan
  section records, for the reason under Rejected.
- **Rejected**: moving it into the builder's checks with md-size, as 516 T01's line asks: 516 T01's plan section keeps to the GM's
  ruling of 2026-11-29 (462 T592), which took it out of them. 489 T37 asks for the same move and is open.
- **Reopens**: 489 T37 is decided, or the 462 T592 share is passed.

## 2026-12-23: a filing onto `develop` is asked again (501 T32)

- **Weighed**: a session's filing could reach `develop` with what the landing's first pass refuses, and one such had ended a batch of 53
  changes with nothing landed. Every check of that pass a filing can fail was listed.
- **Taken**: `filing_asked` covers a filing's move of `develop` where it touches an entry or a saved measurement,
  what a filing of documents can bring; the plan section does not weigh a mechanism filed alone.
- **Rejected**: mending only the check that had stopped that batch, since the others can stop one in the same way.
- **Reopens**: a filing puts on `develop` a mechanism no entry there names.

## 2026-12-24: faults found at the conversion (523 T09)

- **Weighed**: the card against the code. The rules stand as decided; where the code does less, the code is at fault.
- **Taken**: `landing_step` keeps every phase and gate, though the code misses some: the gates are 516 T09's to mend, and 524 T62 holds
  the gates and the phases outside the one file read. `entry_whole`'s cost to work that never touched the bad entry is 519 T18's.
- **Rejected**: narrowing the card to what the code reads, since no ruling changed the rule.
- **Reopens**: a ruling accepts one of the misses.

## Where the code and the text disagreed at the close-out (523 T09, drift run 1)

- **Weighed**: `landing_step` covers every `make land` phase and landing gate; the code (`STEPS` in `detect.rs`) reads phases in one file and gates on the first line of their list. Either the code is brought to the text, or the text to the code.
- **Taken**: the text of `landing_step` stands, as decided before the conversion; the code is to follow, 524 T62.
- **Rejected**: the text brought to the code: it would accept what the faults do: a wrong write passes, as a new phase written outside lib.rs, or a new gate named below the first line of GATES, lands with no audit entry asked.
- **Reopens**: a replay over past landings finds that the phases written outside lib.rs and the names below GATES's first line cost a landing nothing, so that asking an entry for them is a false fire (524 T62).

## 2026-12-24: the gates' whole list, and findings at both ends (516 T09)

- **Weighed**: two misreadings found by reading the code. `landing_step` took the landing gates from the first line of `GATES`, which
  holds no name since the list runs over several lines. `adder_named_last` put every finding after the entry to write, so of several the
  landing showed the last alone, and with an unnamed measurement it showed only advice, with no path.
- **Taken**: the list is read to its end. The findings open the refusal and the last of them closes it.
- **Rejected**: every finding first and the advice last: a refusal of one thing would then end in advice, and one place of the four shown
  would be lost. A longer cut in the landing: every other check's refusal would grow with it.
- **Reopens**: a refusal of more than four findings stops the lane, or sends the work back to the wrong change.

## 2026-12-24: the phases of every landing file (524 T62)

- **Weighed**: `landing_step` covers every `make land` phase, and the code read them in `land_run/src/lib.rs` alone: `carry` and `cohort`
  stood in two other files with no entry asked.
- **Taken**: the phases are read from every non-test file of the crates `rust/gate/crates/land*`, and compared with the base over all of
  them together, so one moved between files adds nothing. Both standing phases are covered by the landing phases' entry.
- **Rejected**: naming the two other files beside the first, since the next phase can be written in a fourth.
- **Reopens**: a phase is named through a constant or a variable, which the reader takes no name from.

## 2026-12-25: asked on the direct road to main (524 T66)

- **Weighed**: the fault 523 T09 left with no task: since 516 T01 the hand-in asks nothing, and blocking work is pushed to main with no
  landing. The route was in use, 36 pushes in the lane's log by this date; none was looked at for a missing entry.
- **Taken**: `asked_at_landing` holds on that road too, against main as just fetched, for the reason in `why.md`.
- **Rejected**: asking it in the hand-in again, which 516 T01 took out. Sending the work back at once: the batch does that already, and
  the entry may stand in a change the batch carries beside it.
- **Reopens**: blocking work is held off main by an entry somebody else left malformed.

## 2026-12-25: an older entry's fault is told (standalone S1748)

- **Weighed**: a hand-in put an entry with three fields missing on `staging`, and `entry_whole` then refused 8 filings by others within
  two minutes (`make guard-log GUARD=audit-register`, 2026-12-25), until the coordinating session mended the entry.
- **Taken**: `entry_whole` refuses the work that changes the malformed entry or adds what it covers. Everyone else is told of it.
- **Rejected**: asking the check in the hand-in again, as the task's line proposed. The GM had it taken out of what builders run
  (2026-11-29, `F462/request.md`), and a step so removed returns only on his word (`BUILDER_STEP_WEIGHED`). The landing still refuses
  the entry, since there it is the batch's own.
- **Reopens**: a malformed entry reaches main, or one told of stands unmended for a week (a GUESS).

## 2026-12-28: the mechanisms that no landing had asked about yet (standalone S2255)

- **Weighed**: a further attempt after 474 T04, 474 T40 and 494 T50, not enough because nothing enforced the rule between landings: the first filled
  the register once, the second's question at the hand-in was taken out by 516 T01, and the third asks a filing alone. 46 mechanisms stood with no entry
  (`make audits`), 40 of them new since main's last landing on 2026-12-21, so the next landing would have been refused.
- **Taken**: `threshold_constant`, `agent_file` and `landing_step` served as they stand: a `covers:` line in the entry each belongs to, and five entries
  for families that had none (`pace-look`, `setting-trials`, `gm-questions-said-again`, `failed-test-again`, `suite-reach-floors`). A name that several
  constants share stands in the entry of each. Two older lines named nothing: `KEPT_S, UNHEARD_S`, two names on one line, and `UTC_OFFSET_HOURS`, renamed since.
- **Rejected**: one entry for all 46: nobody could look at it, since what would show one of them wrong says nothing of the next.
- **Rejected**: mending the cause here, that a mechanism is asked for its entry only at a landing: S852, open, holds that question.
- **Reopens**: BACKFILL over 20 again before a landing (a GUESS).
