# Tasks - feature 524, 523's successor at its task cap (489 D3)

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

## Tasks
- [ ] T02 [kind: docs/tooling] [procedure: close-out] the close-out of 523 T09, the conversion of `MECHANISM_ARRIVES_WITH_AUDIT`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
- [ ] T03 [kind: docs/tooling] [procedure: close-out] the close-out of 523 T10, the conversion of `MODAL_ENTRY_DRIFT_CHECKED`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
- [ ] T04 [kind: docs/tooling] [procedure: close-out] the close-out of 523 T11, the conversion of `NO_LOCAL_BRANCHES`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
- [ ] T05 [kind: docs/tooling] the pages that still teach the deleted CodeBuild path as the gated route's: docs/process/worktrees/part-2.md (the GATED bullet), part-3.md (TWO ROUTES TO MAIN) and docs/process/efficiency-tooling/part-2.md (the CodeBuild dispatcher's row), rewritten to PAID_CI_RUN_CONDITIONS's rules; 449 T73 deleted that path (found by 523 T14)
      research: rendering
- [ ] T06 [kind: mechanism/tooling] the landing cohort gate has no process decision: scripts/gates/cohort-gate.sh (feature 386: engine work lands only with a 48-seed cohort rolled on it, no seed newly failing against main; its escape COHORT_OK; off at the port switch's rust-only, 444 FR-023, 449 T223) cites no ident, and its old guard-table row stood only in PAID_CI_RUN_CONDITIONS's history.md (git show 18170b2790:docs/process/PAID_CI_RUN_CONDITIONS/history.md), taken out by 523 T14's conversion: name its owner or give it an ident
      research: rendering
- [ ] T07 [kind: docs/tooling] [procedure: close-out] the close-out of 523 T14, the conversion of `PAID_CI_RUN_CONDITIONS`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
- [ ] T01 [kind: local/tooling] IDLE_SESSION_RUNS_TESTS: the code disagrees with the decision's text, which stands (process-drift in 522 T71's close-out): rust/guard/upkeep/src/guards/idle_tests_hooks.rs::Timer.wait_ms#IDLE_SESSION_RUNS_TESTS - decided: restarted in full when the laptop resumes; if !self.alive() is asked before the drift test, and alive ends the arming once the wall clock is give_up_s (6 h) past armed_at, suspended time included, so a suspend that carries it past 6 hours ends the timer and never restarts the wait; fix: code; effect: a laptop closed overnight gets no idle run and no record after it wakes, until another Stop arms
      research: rendering
- [ ] T08 [kind: mechanism/tooling] a conversion's drift bundle (make claims-bundle KIND=process IDENT= OLD=) holds the old decision and not the spec rulings its history.md cites, so process-drift and the round arbiter rule against a GM-accepted decision they never saw: in 522 T71's close-out (2026-12-24) IDLE_SESSION_RUNS_TESTS.unchanged_skipped was judged fix: claim in 4 drift runs and the arbiter ruled the text brought to the code, both without 136 D10 (specs/136-idle-background-tests/spec.md:179), which history.md cites; a second ruling with it reversed the first. The close-out's filed argument settles only claims judged fix: code, so naming 523 T68 did not help
      research: rendering
- [ ] T13 [kind: mechanism/tooling] the coordinating session's turns are counted by day and cause (the GM, or a background command, an agent, a hook, the watchdog, another session), with tokens read, and the status line or the hourly step-back says a day past its bar, the bar set from 182 to 292 turns a day of 2026-12-18 to 12-22 against 460 on 12-23, 13 percent of them the GM's; the Stop hook asks for an OWED_OK or UNFILED_OK reason under 100 characters, since those lines were half of all the session wrote on 12-24 (the GM, 2026-12-24: 'this orchestrator session has gotten really chatty')
      research: rendering
