# From-scratch conversion 2 of 5: WAIT_BOUNDED_BY_PRODUCER (485 T64, with T35 absorbed, 2026-12-15)

<!-- PROCESS: NONE -->

This was a FROM-SCRATCH conversion, the second of the GM's five (485 T64-T68). The builder converted the decision from its
old layout (decision.md) and cited its sites in one brief. It also absorbed 485 T35, which deduplicated the rules this decision
shared with NO_POLLING. The figures come from the builder's report (`.git/l7r-reports/485-T64.md`), its source notes
(`.git/l7r-handoffs/485-T64-sources.md`), its transcript's tool timeline and usage, and the close-out's agent replies
(`.git/l7r-close-out/485-T64-*.md`). The close-out ran in the held builder tree `/diagram/.worktrees/b1`, not in the
coordinator's tree, because the tick needed the close-out's row before T64 could hand in (485 T75, T27).

## Minutes

| part | wall clock | how measured |
|---|---|---|
| the run, first brief to the close-out's record | about 89 min (18:33Z to procedure-close at 20:02Z); about 105 min to these figures | BRIEF_AT and the close-out's clock |
| the builder, whole | 28.4 min (18:33:52Z to 19:02:17Z) | its transcript's first and last timestamps |
| the conversion: sources read and sites listed (18:34-18:40), the directory written (18:40-18:43) | about 9 min | its transcript's tool timeline; the source notes were written at 18:39:44Z |
| the citing: perl edits of 9 files, process-refs (18:43-18:47) | about 4 min | the same timeline (the site list was drawn up while reading, inside the conversion's 9 min) |
| the builder's checks and hand-in attempt (18:47-19:02) | about 15 min, mostly builder-checks over 3 crates | the same timeline |
| the close-out, process-format bundle 1 to the record | about 59 min (19:03Z to 20:02Z), then about 16 min of hand-in attempts and a second drift pass | the dispatch and reply times |

## Tokens

The builder's figure comes from its transcript's `usage`, summed. `make task-time F=485 SINCE=2026-12-15T18:33Z` shows no T64
line, because the builder ran headless. Each close-out dispatch's figure is the `subagent_tokens` of its completion notice,
which counts no cache reads. The quiz's own `tokens.tsv` counts cache reads, so its figures are larger.

| dispatch | tokens |
|---|---|
| the builder | 19,399k in all: 18,890k cache reads, 390k cache writes, 119k output |
| process-format runs 1, 2, 3 | 78.0k, 77.0k, 77.2k |
| round arbiter: ask:WAIT_BOUNDED_BY_PRODUCER-format (continue), ask:t64-procedure-close (accept) | 38.4k, 52.8k |
| quiz: writer, reader, no-history, grader; then the reader and grader rerun | 94.5k, 30.6k, 23.3k, 21.9k; 30.7k, 18.6k |
| process-drift: 21 claims, then 3 re-triaged | 57.2k, 18.3k |
| claims-triage (the second run; the first wrote its own NONE) | 14.7k |
| fix-round builders: format 1, 2, new-ground; quiz; questions.md form; drift 1; T35 host x2; drift 2 | 130.9k, 134.8k, 85.5k; 85.5k; 39.8k; 70.1k; 62.3k, 48.9k; 75.6k |
| the close-out's dispatches, total | about 1,367k: about 633k checks and about 733k fix rounds |

## Sites

- Found: 17 sites in 9 files, cited with 24 citation lines, 9 of which replace a bare ident. refs.json went from 15 citations
  to 22, and to 21 after fix round 1 recited `wait_for.rs`'s CEILING_S as `PROCESS: GUESS` pointing to 485 T88.
- Left uncited, each listed in the source notes:
  - `make wait-for`'s CEILING_S (`wait_for.rs:46`), `owed.rs:321` and `pass.rs:351`: no rule owns a tooling waiter's ceiling (485 T88).
  - `make verify-wait`'s 5400 s ceiling and writer-gone exit 5 (`verify_wait.sh:26-33`), for the same reason (485 T88).
  - Three descriptive docs (iteration-loop part-2, efficiency-tooling part-2, `loop.md`), which narrate the rule and do not instruct.
  - The guide's `03-guards.md` rows, kept for the guide's retirement.
- Missed, each found after the builder:
  - `SCRIPT_BYTES` (`runs.rs:65`), the cap on `writer_alive`'s script read. process-format runs 1 and 2 found it; fix round 2
    added an ident.json value and measurements.jsonl for it. The constant still carries no `PROCESS:` citation.
  - The stale-waiter census asks every existing path, not the watched file alone (`Procs.stale_waiters`). process-drift ruled it
    DRIFTED and a fix round restated it; the behavior was filed as 485 T100.
  - The idle check's census covers every tree (`Ctx.stale`, read at `idle.rs:338`), against the card's "each loop run in that
    tree". The second process-drift pass ruled it DRIFTED; a fix round found that the Stop does filter by tree (`finished_run_hooks.rs:351`)
    and restated the idle check's scope.
  - The idle check's `dead_waiter_reported` scope. process-format runs 1 and 3 found it (the card's scope and which shells it reads).
- CANNOT-TELL: `no_poll_hooks.rs::judge` (process-drift run 1), where `waiter::backgrounded` can return before a ceiling is
  added. `waiter.rs` was not in the bundle.

## Duplicates and the dedupe with NO_POLLING

- One set: the 5 rules 485 T35 named (`busy_waits`, `patterns_bracketed`, `make_waits_scoped`, `escape_still_corrects`,
  `file_waits`), which NO_POLLING has owned since 483 T33. They were removed from this decision's text, which now points to
  `docs/process/NO_POLLING/`, and 6 duplicate WAIT_BOUNDED_BY_PRODUCER citations were dropped from NO_POLLING-only code
  (`wait.rs` x4, the tree crate's `lock.rs` `own_make`).
- The pointer rule `NO_POLLING.producer_elsewhere` was cited after the owner at 2 more sites (`judge`, `bracket_self_match`).
- `finished-run-hooks.sh`'s three-ident line was split.
- Consequences: NO_POLLING's refs.json was regenerated (+24 lines) and the WAIT_CEILING_S baseline line was pruned. Both
  files are outside the opening check's scope; ask:t64-procedure-close waived them (485 T89, T51).

## The checks

- process-format: runs of 21, 9 and 6 BROKEN.
  - Run 3 was classed: 2 findings on text fix round 2 wrote, 4 on text earlier runs saw.
  - The arbiter ruled `continue` on the 4 (ask:WAIT_BOUNDED_BY_PRODUCER-format): one new-ground fix round for all 6, with no
    fourth run.
  - Two of the 4 were reasons resting on task lines that do not hold them: 451 T16's pace check, and 451 T193, whose wake
    command the entry had read as a stop command.
- Quiz: run 1 FAILed. The reader and the no-history control were both confidently wrong on Q8 (writes made without shell
  redirection read as gone) and Q11 (485 T88's open owner). The rerun after the fix PASSed: 10 right, 1 cannot tell, 0
  confidently wrong (`measurements/quiz/2026-12-15T19-53-10Z`).
- Process claims triage: the first run wrote its own NONE (503 claims read, 53 owed nothing). After the drift fix changed the
  decision's blocks, a second run named 3 TOUCHES and cleared 18.
- process-drift: 21 claims gave 19 IN-STEP, 1 DRIFTED (`stale_waiters`) and 1 CANNOT-TELL (`judge`). The 3 re-triaged claims
  gave 2 IN-STEP and 1 DRIFTED (`Ctx.stale`). Both DRIFTED claims were fixed in the text. The second fix changed the card's
  `dead_waiter_reported` again after the last triage, so its 3 claims may owe a triage once more.
- `make procedure-close`: the first try refused FORMAT= (no passing verdict), the TRIAGE= path (a copy away from its
  triage.json) and the two scope paths. ask:t64-procedure-close accepted, and the row was recorded at 20:02Z in b1's
  `plan-review.json`.

## The hand-in

The hand-in was not made. `make builder-done T=T64 F=485 ALSO=T35` ran three times:

1. The base had moved (b0731582a7 to 8bf5228e1a), which left a conflict in `docs/process/claims-blocks.json` that the carry
   has no rule for. It was resolved as the union of both sides' keys.
2. The message lacked a `Completes:` line, because it names 485 T100.
3. T35's tick was refused, and refused again after a `Built here: T35 - ...` line was written in T64's section. Under
   `tick/refusal.rs::inside_refusal`, a host needs a current CLEAR section verdict, and a procedure task's row has none.

The work stands staged in b1, the close-out's records and the `Built here:` line with it.

## Changes the run shows the procedure needs

- A fix round in a held tree is a resume of the task, not a `make task-add` task. A new task's tree cannot see the uncommitted
  work, and `make builder-brief` reads tasks.md from `staging`. The coordinator's route note said so; the close-out-cycle's
  step 1 says to file one.
- `ALSO=` under a procedure host is refused by the absorbed task's tick, because the host has no section verdict. A
  procedure task cannot absorb another task as things stand.
- `FORMAT=` takes the ruling's JSON row alone. A wrapped reply, or a `continue` ruling after a new-ground round, has to be
  written out from arbiter.jsonl.
- The triage reply must stay beside its `triage.json`. The guard refuses a copy beside the format bundle, or into
  `.git/l7r-close-out/`.
- The arbiter records its ruling in the coordinator's tree even when it is asked from a held tree. procedure-close reads both.
- The quiz writer's `questions.md` named rules in full form inside the ident's own directory, which turned `make quick` red.
- `conversion-quiz-every` does not show in `make tiers`.
- The ledger rows of a close-out run in a held tree belong to that tree's hand-in. `make ledger-owed` in the coordinator's tree
  writes none of them.
- A file-and-line citation of an open task's line goes stale once that task ticks and its line is archived (485 T35's citation
  in history.md).
- None of these was written or filed here; each is for the session to file.

## Main-session turns

The close-out cost 2 main-session turns: this dispatch and the coordinator's route note on fix rounds. It is not yet finished,
because the hand-in stopped on T35's tick.
