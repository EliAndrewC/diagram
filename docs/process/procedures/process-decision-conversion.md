# The process-decision conversion procedure

Load this file when: your task line carries `[procedure: process-decision-conversion]` (you convert, rewrite or change one
process decision's directory, `docs/process/<IDENT>/`, into the format `docs/process/process-format.md` sets), or you are the
session closing such a task.

Feature 485 T01 (spec US2 scenarios 1-3, FR-005, FR-006; plan D2, D4, D6, D7, D9). The three parts below are read by
`l7r_shared::procedure` (485 T02): the `## ` headings in this order, the `replaces:` line under the first, a checklist step a
list line and its pitfall a nested line under it. A task of this kind skips the plan section, its Approach block, `make decide`
and the plan review; the close-out below is what replaces the plan review's judgment and the default's close (spec US1
scenarios 4 and 5). The lane's mechanical checks (`make quick`, the batch gate) stand as for every task. The figures are 483
T33's trial (`NO_POLLING`, 2026-12-12, 50.5 min of wall clock; `specs/485-task-procedures-by-kind/request.md`, the measurement).

<!-- PROCESS: GUESS -->

## Opening check

replaces: plan review

Run by `make builder-brief` before it takes the pool tree, so before any edit (plan D4, 485 T03); a refusal names the task and
the default, re-filing it without the tag, with no escape.

- The task line names exactly one ident in backticks, and `docs/process/<IDENT>/` is a directory at the tree's base.
- Each path of the queue entry's `files=` is under that directory, or is a file carrying a `PROCESS: <IDENT>` citation (its
  comment lines alone change), or is the feature's own `specs/<feature>/` files, which the conversion's records write.
  - A change reaching past the directory and the comment lines citing it (a guard's behavior, a check's code) is not of this
    kind: it runs the default, or is split into a conversion task and a default task (spec US2 scenario 5). A diff that grows
    past the declared scope later is refused at the close-out's record (`make procedure-close`, plan D6).
  - `make task-add PROCEDURE=process-decision-conversion` writes that queue entry when it files the task (485 T18): `files=`
    the ident's directory and each tracked file a `git grep` finds citing it; filed outside the coordinator's tree, it prints
    the `make queue-add` to run there. A scope wider than that is mended on the entry's line before the first brief.
- Before the first edit the builder reads `docs/process/process-format.md` whole: its checked rules, judged rules, stopping
  rule, source notes and capture rules.

## Working checklist

- Read each source once, and write the source notes as you go: `<git common dir>/l7r-handoffs/<feature>-<task>-sources.md`
  (process-format.md's `source_notes`; 477 T410), a bullet a source - the commit, the feature and task with its spec, plan or
  research item, the ruling, the file - with its path and line, and the reasons and figures taken from it into which file of the
  directory. It is outside the tree and in no diff; `make builder-brief` names it in the task's later briefs, and a fix round
  reads it first, rereading a source only for what it lacks and adding what it read.
  - Pitfall: reading sources took 15.0 of the trial's 50.5 min (30%), and its fix round 1 reread every source the conversion
    had read, 6 of its 14.7 min (477 T410's line).
- Run the cheap checks first: `make process-refs IDENT=<IDENT>` after each edit to the directory (`refs_generated` is checked),
  then `make quick`, which runs its text, size and ident checks first (`check house-style-delta`, `check md-size`, `check
  process-idents`) and the engine build last, so a red on them comes back in seconds (477 T409). Where a citing comment in a
  crate changed, `make builder-checks CRATE="<that crate>"` after.
  - Pitfall: `make quick` went red on cheap text checks (`escapes_backticked`, md-size) after about 100 s, twice in the
    trial's conversion and once in its fix round 1 (477 T409's line); make quick, process-refs and builder-checks took 8.6
    of its minutes (17%).
- Take every reason from the source it names - the feature and task's line, the ruling, the GM's words by feature and task -
  and write it from that text open beside you, never restated from memory (process-format.md's `reasons_sourced`); where no
  source gives a boundary's reason, `why.md` says it is unexplained (`scope_and_reason`).
  - Pitfall: the pilot's quiz answered its Q9 confidently wrong from a reason restated from memory (process-format.md, "The
    capture rules").

The builder hands in with `make builder-done` once its source notes are written; the close-out is the session's, its
dispatches being ones a builder may not make (483 T36's line).

## Close-out

Run by the session after the hand-in, in this order; the task is ticked, pushed and passed by the landing's first pass only
once its record below is written (plan D5, D6; 485 T04).

<!-- PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE -->

- process-format under its stopping rule: `make process-format-bundle IDENTS=<IDENT>`, one `process-format` dispatch on it,
  each BROKEN finding fixed by a fix-round builder briefed from the verdict (it reads the source notes first). At most two fix
  rounds (`fix_rounds`); the third run's findings are classed (`third_run_classed`), those on text a fix wrote or on a file new
  to the bundle fixed with no further run (`new_ground_fixed`), and those on text an earlier run saw put to the round arbiter
  in one `make arbiter-ask` (`old_text_to_arbiter`), whose ruling binds. Closes on the last run's verdict passing, or an
  arbiter ruling of accept.
  - Pitfall: in the pilot's runs after the first, 27 of 31 findings fell on text an earlier run had read whole (483 T31), so a
    run past the rule's last finds little new ground; process-format took 2.6 of the trial's minutes (5%).
- The decision quiz on the sample (plan D7): the knob `conversion-quiz-every` (`make tiers`) quizzes every conversion while
  it is 1, as it is while this kind is on trial (483's next single-decision trial among them), and one of each batch of its
  value once the GM moves to batches of five (5, a GUESS). Sampled: `make decision-quiz IDENT=<IDENT>` and its dispatches;
  its bar, no answer confidently wrong, is met, or the directory is fixed from the key's named source, `make process-refs`
  run and the quiz rerun (reader alone) until `summary.md` reads PASS. Unsampled: `QUIZ=unsampled` below.
  - Pitfall: the quiz took 6.0 of the trial's minutes (12%), so it runs on the sample alone once the trial passes; a reason
    restated from memory is what it catches (the pilot's Q9).
- The process claims triage: `make claims-triage KIND=process`, its reply recorded by `make claims-triaged KIND=process
  BUNDLE=<dir> REPLY=<file>`, each claim it names TOUCHES going on to `process-drift`. Kept beside process-format and the
  quiz because both judge the directory against its sources, never whether each `PROCESS:` citation in the code still matches
  the rewritten text (spec US2 scenario 3).
  - Pitfall: a citation whose ident's rule was rewritten stays unjudged where only the directory is reviewed.
  - Where no claim is owed a triage, `make claims-triage KIND=process` writes its own `NONE` reply and prints its path as
    `TRIAGE=` (485 T20); a triage's `triage.json` names the claims owed nothing `checked`, which `make procedure-close` takes.
- The record: `make procedure-close F=<feature> T=<task> FORMAT=<the last verdict file> QUIZ=<summary.md>|unsampled
  TRIAGE=<the claims-triaged reply>` (485 T04) checks each, and the task's diff against the opening check's scope, and
  writes the task's row into `plan-review.json` as the plan review's verdict is written, `as: procedure`; a refusal names the
  evidence missing, with no escape.
