# From-scratch conversion 1 of 5: COMPILER_RUNS_SUPERVISED (485 T67, 2026-12-15)

<!-- PROCESS: NONE -->

This was a FROM-SCRATCH conversion, the first of the GM's five (485 T64-T68), run for comparison with the five citation
trials. Its builder converted the old-layout `decision.md` into the new layout and cited the rule sites in one task. It ran
the close-out as one `close-out-cycle` dispatch in the builder's held tree b2. The task was not handed in first: the tick
refuses a procedure task until its close-out row is written (485 T75). The figures come from these sources:
- the builder's report (`.git/l7r-reports/485-T67.md`);
- its source notes (`.git/l7r-handoffs/485-T67-sources.md`, with fix rounds 1-3 appended);
- the close-out's agent replies (`.git/l7r-close-out/485-T67-*.md`);
- the quiz run's `tokens.tsv`;
- `make task-time F=485`.

## Minutes

| part | wall clock | how measured |
|---|---|---|
| the run, from the first brief to the hand-in | about 66 min (18:33Z to 19:39Z) | BRIEF_AT and the close-out's clock |
| the builder: conversion and citing together | at most 23 min (18:33Z to 18:56Z) | BRIEF_AT, and the close-out's first bundle at 18:56:50Z. The report says "about 50 min (18:33Z to 19:2xZ)", which the close-out's start contradicts |
| the conversion alone, apart from the citing | not measured | neither the report nor the source notes split the two, and no clock line separates them |
| the close-out: 3 process-format runs, 3 fix rounds, 2 arbiter asks, the quiz (writer, 2 readers, grader), process-drift, procedure-close, the hand-in | about 42 min (18:56Z to 19:38Z) | the close-out-cycle's command times |
| fix rounds 1, 2 and 3 | 6.9, 2.3 and 1.8 min | each builder's duration_ms |
| process-format runs 1, 2 and 3 | 7.5, 2.6 and 2.9 min | each agent's duration_ms |
| the quiz: writer, reader, no-history, grader | 189, 44, 42 and 42 s | the quiz run's `tokens.tsv` (wall_s) |

## Tokens

Each figure is the dispatch's transcript usage (`subagent_tokens`) as reported when it finished.

| dispatch | tokens |
|---|---|
| the builder | not measured: `make task-time F=485 SINCE=2026-12-15T18:33Z` prints no line for T67, which had not landed |
| process-format runs 1, 2 and 3 | 111.3k, 109.4k, 112.0k |
| fix-round builders 1, 2 and 3 (resumes of T67 in b2) | 143.0k, 90.5k, 79.7k |
| round arbiter, ask:COMPILER_RUNS_SUPERVISED-format | 40.3k |
| quiz: writer, reader, no-history, grader | 72.9k, 36.1k, 30.3k, 23.5k (`tokens.tsv` counts input with cache reads: 862.0k, 111.4k, 114.8k, 59.4k) |
| process-drift on the 17 citations | 30.2k |
| round arbiter, ask:t67-procedure-close | 22.8k |
| the close-out's checks, total | about 589k |
| the close-out's fix rounds, total | about 313k |

## Sites

- Found: 16 rule-citation lines across 9 sites:
  - drain.rs, left.rs, run.rs, alive.rs, stale.rs, cover.rs, under_load.rs and under_load/warden.rs;
  - the Makefile's `under-load` target.

  Six of them were bare knob citations before and now use the rule form; 10 are new. One more site, alive.rs `CEILING`
  (461 T107), is cited bare to the ident because no rule names it (filed 485 T84). refs.json has 17 citations.
- Left uncited: none for want of a comment form. Six places were listed in the notes as not sites:
  - rustc/CLAUDE.md line 37, kept for the guide rows' retirement;
  - rustc.rs line 717;
  - the audit register's 3 files;
  - process-decisions/part-7.md line 46;
  - make-targets.html, which is generated;
  - the tests.
- Missed: no check found a site the builder missed. process-drift ruled 16 citations IN-STEP and 1 MISLABELED: alive.rs
  `CEILING`'s bare citation, which the builder had already filed (485 T84).
- Duplicates: 0. The builder searched every other ident's decision and card for TMPDIR, leak, /tmp, ceiling and pre-warm.

## The checks

- process-format found 15, 7 and 9 BROKEN, every finding on the directory and none on the citations.
  - Run 3's findings were classed by whether an earlier run had seen their text:
    - 5 fell on text the fix rounds wrote (new ground);
    - 4 fell on text run 1 had seen. These went to the round arbiter, which ruled `continue` (ask:COMPILER_RUNS_SUPERVISED-format): one fix-round builder for all 9, with no fourth run.
  - The arbiter noted that 3 of run 3's findings reversed wording dictated by the FIX of runs 1 and 2.
- Quiz: PASS (`measurements/quiz/2026-12-15T19-30-22Z`), 11 questions, 5 scenario and 6 history.
  - The reader scored 9 right, 2 cannot tell, 0 confidently wrong.
  - The no-history control scored 5 right, 5 cannot tell, 1 confidently wrong.
- Process claims triage: NONE (504 claims read, 53 owed nothing).
- process-drift on the 17 citations: 16 IN-STEP, 1 MISLABELED (see Missed above).
- `make procedure-close` was refused once on scope: 5 rows of `docs/settings/process-citation-baseline.jsonl` that
  `check process-idents --prune` removed (485 T87).
  - The arbiter accepted the change (ask:t67-procedure-close).
  - This is the second such waiver, after 485 T47.
  - Recorded with `RULED=ask:t67-procedure-close`.

## Changes the run shows the procedure needs

- A close-out fix round on a held tree cannot use the route `close-out-cycle.md` gives:
  - `make task-add` plus `make builder-brief KIND=fix` was refused ("tasks.md has no task T90"), because the brief reads
    a line that only staging holds.
  - The brief's pool tree would also lack the uncommitted work.
  - The route that worked was the trials' route: a `builder` dispatched as a resume of T67 into b2, which stages its edits
    and does not commit.
  - The filed T90's lines were taken back out of b2.
- `close-out-cycle.md` step 1 gives `KIND=local/docs`, which `make task-add` now refuses (it takes `<kind>/<domain>`).
- The mirror guard refuses saving the verdict beside the bundle under `.git/l7r-process-format/`. The verdicts stayed under
  `.git/l7r-close-out/`.
- process-format reversed its own earlier FIX wording on 3 findings (run 3 against runs 1 and 2). The stopping rule held the
  run count, but each reversal cost fix-round work.
- `make procedure-close`'s scope refuses the baseline rows that a conversion's own citations force out. That has now
  happened twice (T47, T67), and the arbiter called 485 T87 due before the next conversion closes.
- The held tree is reset as soon as `make builder-done` hands in, so the ledger rows and these figures were written in the
  coordinator's tree.
  - The two arbiter rulings sit in that tree's `specs/485-task-procedures-by-kind/arbiter.jsonl`, uncommitted, beside
    another task's (T64's) row.
  - `make ledger-owed AGENT=` wrote 0 rows: it left 3 passes to the landing.
- Fix round 3's builder wrote the source notes with `MAIN_TREE_OK`, because the notes sit under the main checkout's path.
- Filed, not written: the procedure gaps above, by this close-out (its own task line).

## Main-session turns

The close-out cost 2 main-session turns: the dispatch, and one resume after it stopped at the first fix round's
`builder-brief` refusal. The expected count was 1.
