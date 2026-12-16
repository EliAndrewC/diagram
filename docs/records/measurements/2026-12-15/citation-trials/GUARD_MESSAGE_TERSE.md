# From-scratch conversion 5 of 5: GUARD_MESSAGE_TERSE (485 T68, 2026-12-15)

<!-- PROCESS: NONE -->

This was a FROM-SCRATCH conversion, the last of the GM's five (485 T64-T68). Its builder converted the old-layout
`decision.md` into the new layout and cited the rule sites in one task, then handed in before the close-out (31e1344dc9,
`Leaves open: T68`). The close-out ran in the coordinator's tree as one `close-out-cycle` dispatch, resumed four times.
Each fix round was its own task with its own builder, filed onto `staging`: 485 T117, T122 and T124. The three
review-case findings of run 1 went to 485 T113, which named the review rule (`review_owed`). The figures come from these
sources:
- the source notes (`.git/l7r-handoffs/485-T68-sources.md`);
- the close-out's agent replies (`.git/l7r-close-out/485-T68-*.md`);
- the quiz run's `tokens.tsv`;
- `make task-time F=485 SINCE=2026-12-15T21:03Z`;
- the commits' times.

## Minutes

| part | wall clock | how measured |
|---|---|---|
| the run, from the first brief to the tick | about 207 min (21:03Z to 00:30Z) | BRIEF_AT, and the tick commit d808a1d403 |
| the builder: conversion and citing together | about 32 min (21:03Z to 21:35Z) | BRIEF_AT and the hand-in commit's time |
| the conversion alone, apart from the citing | not measured | - |
| the close-out, from the first bundle to the tick | about 169 min (21:41Z to 00:30Z) | the bundle's UTC name and the tick commit. Most of it was spent waiting for the fix-round tasks to be briefed, built and filed |
| process-format runs 1, 2 and 3 | 2.5, 2.1 and 2.4 min | each agent's duration_ms |
| fix-round tasks T117, T113 (with T122 and T75), T124 | hand-ins at 22:32Z, 23:07Z, 23:27Z, 23:57Z | `make task-time`'s landing starts |
| round arbiter: ask:GUARD_MESSAGE_TERSE-format, ask:485-T68-scope, ask:485-T68-scope-paths | 41, 76 and 37 s | each agent's duration_ms |
| the quiz: writer, reader, no-history, grader | 181, 28, 26 and 24 s | each agent's duration_ms |
| process-drift on the 31 citations | 73 s | its duration_ms |

## Tokens

Each check's figure is the dispatch's transcript usage (`subagent_tokens`) as reported when it finished. Each builder's
figure is from `make task-time`: output, fresh input, cache read and cache write, summed.

| dispatch | tokens |
|---|---|
| the builder (T68) | about 349k (344.5k of it cache reads), as `make task-time` gives its T68 line |
| fix-round builder 1 (T117) | about 1,580k (1,538.6k cache reads) |
| fix-round builder 2 (T122) and T113 | not apart: `make task-time` bundles T113, T122 and 485 T75 and gives the bundle's whole, about 2,679k |
| fix-round builder 3 (T124) | about 1,198k (1,193.9k cache reads) |
| process-format runs 1, 2 and 3 | 94.4k, 95.8k, 102.2k |
| round arbiter: ask:GUARD_MESSAGE_TERSE-format, ask:485-T68-scope, ask:485-T68-scope-paths | 30.3k, 24.8k, 24.1k |
| quiz: writer, reader, no-history, grader | 68.4k, 31.6k, 25.3k, 19.7k |
| process-drift on the 31 citations | 79.8k |
| the process claims triage | 0: the tool wrote its own `NONE` |
| the close-out's checks, total | about 596k |

## Sites

- Found at the hand-in: 28 citations in 25 files (2 cited before, rewritten to the bare rule form), against the card's three
  rules `budget_by_kind`, `list_capped` and `worst_case_held`, plus `messages.rs` `owes` cited bare for the review behavior
  no rule named (filed T113). After T113 named `review_owed` and cited it, refs.json holds 31 citations.
- Left uncited, each with the source notes' reason:
  - `scripts/container/builder/common.md`'s first-tier message check: the unnamed review's (cited by T113 once it was named);
  - `rust/guard/shared/src/once.rs` and `clone_sync_hooks.rs`, the said-once repeat: outside the decision's code, filed T114;
  - `docs/process/audits/guard-reading-bounds.md`, `docs/process/reviews/part-1.md` line 17: descriptive;
  - `docs/records/guard-messages.tsv`, `tests/hooks/hookrun.sh`, `rust/guard/src/lib.rs` line 181: no rule decided there.
- Missed: no site. No check or review found a rule site the citation step left out. process-drift judged 2 of the 31 cited
  sites DRIFTED and 1 CANNOT-TELL, in their code rather than in their citations, all filed as T125:
  - `rust/guard/guide/04-writing-a-guard.md`'s list line ("its count, its first row and the command"), against
    `list_capped`'s two items. The source notes had seen it and left it (comment lines alone may change in a conversion).
  - `blocked_fetch_hooks.rs` `judge`: a hand-rolled several-URL cap with no whole-where-no-shorter check.
  - `ledger_passes.rs` `run`: `o.shown`'s value under `--brief` and by hand is not in the bundle (CANNOT-TELL).
- Duplicates: none. No other ident names a guard message's length or a list's cap; `GUARD_FIRINGS_LOGGED` counts a guard's
  cost, a different rule.

## The checks

- process-format found 23, 9 and 7 findings, all on the directory: the card, why.md and history.md.
  - Fix round 1 (T117) answered 20 of run 1's 23. The three on the review tests went to T113, which named `review_owed`.
  - Fix round 2 (T122) answered run 2's 9. Three of them were the same review cases, which T113 answered.
  - Run 3's 7 were classed by whether their quoted words stood in run 1's bundle (the hand-in):
    - 6 fell on text a fix wrote (new ground): the card grown from 1,282 to 2,138 bytes, T117's one-item notices, its
      `list_capped` scope and its 470 T09 entry, and T113's `review_owed` masking;
    - 1 (`behavior_named`) quoted why.md text runs 1 and 2 saw. It went to the round arbiter, which ruled `continue`
      (ask:GUARD_MESSAGE_TERSE-format): fold it into the same fix round, with no fourth run and no new rule name.
  - Fix round 3 (T124) made those fixes and cut the card to 1,640 bytes.
- Quiz: PASS (`measurements/quiz/2026-12-16T00-22-37Z`), 12 questions, 7 scenario and 5 history.
  - The reader scored 11 right, 1 cannot tell, 0 confidently wrong.
  - The no-history control scored 7 right, 5 cannot tell, 0 confidently wrong.
- Process claims triage: NONE (603 claims read, 95 owed nothing).
- process-drift on the 31 citations: 28 IN-STEP, 2 DRIFTED, 1 CANNOT-TELL, all code-side and filed as T125. As in trials 4
  and 5, they were filed work, not a close-out fix round.
- `make procedure-close`:
  - Its first run was refused on scope: `Makefile` (the hand-in's two citation comments and one space of padding removed
    beside `hooks-test:`) and `specs/485-task-procedures-by-kind/arbiter.jsonl` (the round arbiter's own rows).
  - The arbiter's accept (ask:485-T68-scope) named both paths with the `/diagram/.worktrees/coordinator/` prefix.
    `Waiver::names` matches the tree-relative path as a whole word, so it waived nothing.
  - The arbiter restated it with the tree-relative paths (ask:485-T68-scope-paths), and the row was recorded with it.
- `make tick F=485 T=T68` ticked with a NOTE= and filed onto `staging` (3c5f3583a8).

## Changes the run shows the procedure needs

- A scope waiver's ruling must name each path tree-relative, or `Waiver::names` must strip the tree root. Filed as 485 T126.
- These were seen again and are already filed as 485 T121:
  - close-out-cycle.md's `KIND=local/docs` is refused by `make task-add`.
  - Each fix round cost a main-session resume, since the cycle cannot brief a fix round's builder.
  - `make decision-quiz AGENTS=` before the grades are in is refused.
  - A `continue` ruling serves as FORMAT=, but procedure-close's RULED= waiver takes only an accept that names the task.
- `make ledger-owed AGENT=` wrote 3 rows for 11 check dispatches.
- The mirror guard refuses a `mkdir` of `.git/l7r-close-out/`. `make wait-reply` writes there itself, so the replies stayed
  there, and the triage reply under `/tmp/l7r-check/`.

## Main-session turns

The close-out cost 5 main-session turns: the dispatch, then four resumes (after T117, after T122 and T113, after T124, and
the session's "close it now" on T125). The session's own turns briefing the four fix-round builders are not seen from here
and are not counted.
