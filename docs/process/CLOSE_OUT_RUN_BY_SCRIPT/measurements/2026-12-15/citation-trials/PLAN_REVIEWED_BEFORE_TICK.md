# Citation trial 5 of 5: PLAN_REVIEWED_BEFORE_TICK (485 T57, 2026-12-15)

<!-- PROCESS: NONE -->

The fifth citation trial, and the first whose close-out ran as ONE `close-out-cycle` dispatch (485 T56). The decision passed
a pre-citation format pass first (485 T55, T60, the ruled edit T62 under ask:prbt-format-run3). Read from the builder's
report (`.git/l7r-reports/485-T57.md`), its source notes (`.git/l7r-handoffs/485-T57-sources.md`), the close-out's agent
replies (`.git/l7r-close-out/485-T57-*.md`) and `make task-time F=485`.

## Minutes

| part | wall clock | how measured |
|---|---|---|
| the run, first brief to the close-out's record | about 53 min (17:19Z to 18:12Z) | BRIEF_AT and the close-out's clock |
| the builder: sites listed, cited, refs regenerated, checks | about 35 min | its report |
| the close-out's checks: process-format x1, two arbiter asks, the quiz (reader, grader), process-drift x2 | about 40 min, interleaved with the run above and two stops | the close-out-cycle's dispatch and reply times |

The close-out stopped twice: at the citations' bundle (the coordinator's tree did not hold T57's commit, so 9 of 54 claims
were bundled; the session merged staging in), and at `make procedure-close`'s scope check. In between, the tier ejected T57
(check-2776, a real red: its citations broke `tests/hooks/cited-idents.sh`) and repair r545 re-applied it with that test
fixed (300605de84), so process-drift ran twice.

## Tokens

| dispatch | tokens |
|---|---|
| the builder (`make task-time F=485`, T57's line) | 1,301.9k (1,289.0k of it cache reads; 12.6 min of its timed work) |
| process-format run 1 (the ident's 4th run) | 111.8k |
| round arbiter, ask:PLAN_REVIEWED_BEFORE_TICK-format | 31.2k |
| quiz: reader, grader | 35.3k, 19.0k |
| process-drift: before the eject, after the re-apply | 167.9k, 148.3k |
| round arbiter, ask:t57-procedure-close | 24.4k |
| the close-out's dispatches, total | about 538k |

## Sites

- Found: 31 (28 code, Makefile or script sites and 3 docs), plus 3 pointer sites for `other_holds`; citation lines 9 -> 54,
  every one of the card's 10 rules cited; 3 bare citations turned into rule citations.
- Left uncited: `spec-fidelity.md` MODE 4 (its two citation lines took it past its md-size baseline, 24,094 -> 24,214 bytes;
  filed 485 T73); `review_again.rs`'s repair-owes-review-again behavior (no card rule names it; filed 485 T74); `planhold.rs`
  (its own guard) and `escape.rs` (the reason floor is GUARD_ESCAPE_STATES_REASON's), listed in the notes.
- Missed: none found by a check. process-drift's second run ruled 1 citation MISLABELED (`guard/shared` `procedure.rs::LISTED`,
  spec US3's kind list, not this decision's; filed 485 T83) and 3 CANNOT-TELL for want of text in its bundle (485 T83).
- Duplicates: 0; the pointer rule `other_holds` cited at 3 sites, after each neighbor's own citation.

## The checks

- process-format: 11 BROKEN on text runs 1-3 saw or T62's ruled edit wrote, none on the citations; the arbiter accepted
  (ask:PLAN_REVIEWED_BEFORE_TICK-format) under ask:prbt-format-run3's "no fourth run". The four runs found 8, 14, 17, 11.
- Quiz: PASS, 10 right, 1 cannot tell, 0 confidently wrong (`measurements/quiz/2026-12-15T17-40-10Z`).
- Process claims triage: NONE, both runs.
- process-drift on the 54 citations: run 1, 50 IN-STEP and 4 DRIFTED; run 2 (after the re-apply), 45 IN-STEP, 5 DRIFTED,
  1 MISLABELED, 3 CANNOT-TELL. The two runs agree on two code drifts (close.rs's format ruling read without its trigger;
  refusal.rs ignoring PLAN_REVIEW_OK on a procedure task) and differ on the rest. Code drifts filed 485 T77-T80 and T82; the
  decision's claim drifts (`build_half_later` should name the feature-close deferral) and the mislabel, 485 T83.
- `make procedure-close`: refused 3 paths outside the comment-lines scope (`tests/hooks/cited-idents.sh`, r545's fix, and two
  review-ledger files of other tasks read from the merged diff); the arbiter accepted (ask:t57-procedure-close), recorded.

## Changes the run shows the procedure needs

- The close-out must run in a tree holding the task's commit: the coordinator's tree does not take staging in by itself
  (485 T76).
- A procedure task cannot tick at its hand-in, so it is handed in with its box open (485 T75).
- `make procedure-close`'s scope check reads other tasks' changes, and a repair's fix riding with the task, from the merged
  diff: an arbiter ask on every close-out that crosses a merge.
- process-drift's verdicts on the same 54 claims moved between two runs (4 DRIFTED, then 5 DRIFTED, 1 MISLABELED, 3
  CANNOT-TELL), as format's counts do: one run's DRIFTED set is not settled.
- Filed, not written: T75, T76 (by the session), T77-T80, T82, T83 (by this close-out).

## Main-session turns

The close-out cost 3 main-session turns: the dispatch and two resumes after the stops above (expected: 1).
