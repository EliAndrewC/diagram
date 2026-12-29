# The verdict-apply procedure

Load this file when: you are the `verdict-apply` agent (`.claude/agents/verdict-apply.md`), or the saved `close-out` workflow
sending a `process-format` fix round to it, or you change how a format verdict is applied.

Feature 485 T132 (spec US1 scenarios 1, 4 and 5, FR-001, FR-004). A format fix round was a whole builder's task: on five
close-outs each round took 14-59 turns, 0.9-7.2M cache reads and 220k-1,142k weighted tokens (485 T65's round 2: 16 min,
1,142k), 35% of the close-outs' cost, reading the builder rules, writing a plan section, running `make decide`, a plan review
and claims-triage, the builder checks and `make builder-done`, though the verdict already quotes each broken passage and its
rule (485 T132's line; scratchpad `closeout-cost.md`). The GM agreed (`F485/request.md`, "2026-12-16: the format fix round as a task
kind (485 T132)"), so it is a kind of this feature's framework, its procedure this file, as `spec-amend` applies a `spec-fidelity`
verdict. A step of this kind is no task: nothing is filed or briefed, so no `[procedure: verdict-apply]` line exists, and `make
task-add` refuses one (485 T132).

<!-- PROCESS: CLOSE_OUT_RUN_BY_SCRIPT.text_fix_applied -->

## Opening check

<!-- PROCESS: PROCEDURE_BY_TASK_KIND.close_out_replaces_review -->
<!-- PROCESS: PROCEDURE_BY_TASK_KIND.opening_check_first -->
replaces: plan review

The verdict it applies and the ident's files, checked before the first edit by `make procedure-apply IDENT=<IDENT>
VERDICT=<the verdict file>` (`karo-gate plan procedure-apply`, the agent's step 1).

- The verdict is a `process-format` reply on the ident: its count line `process-format: <IDENT> - <n> finding(s)`, and at
  least one rule ruled BROKEN; else refused, naming a fix-round builder or the run again.
  - Pitfall: a round arbiter's ruling or a `process-drift` reply is no format verdict: the first binds as it stands, and of the
    second the close-out files a code fault as a task (490 T80) and writes the claims whose fix is the text as a verdict of
    `process_drift` findings, which this step applies (490 T91).
- `docs/process/<IDENT>/` is in the new layout (`CLAUDE.md` and `why.md`, no `decision.md`): its files, as the command prints
  them, are the step's scope, and beside them one line in the code file a finding's FIX asks a citation in, which the command
  prints with the finding (495 T34): one tracked file the FIX or its `READ:` names by its path, or by a name no other file has (a
  script with no extension by its path alone, 495 T66), with a comment form, and no test, spec or file under `docs/process/`.

## Working checklist

- Edit each finding's quoted passage (`WORDS:` in its `AT:` file) as its `FIX:` says, and nothing beyond the verdict.
  - Pitfall: 485 T24's close-out found 9 of its third run's 13 BROKEN on text its fix rounds wrote (485 T25); a passage the
    verdict does not name is new ground for the next run, so it is left as it stands.
- Add the citation a finding asks for, one `PROCESS: <IDENT>.<rule>` comment line alone, above the code that carries the rule in
  the file the opening check printed (495 T34); the close-out's scope check (`procedure/close/scope.rs`) refuses any line of
  that file that is no comment.
  - Pitfall: trial 6's one missing citation, in `scripts/gates/review-gate.sh`, was set aside and took a builder's round of
    13.64 min and 1,142,036 tokens (495 T28).
- Set aside, never guessed, a finding whose FIX needs any other change outside the directory, a reason neither the verdict nor the
  directory states, or another decision's rule; each goes in the reply for the close-out's fact reading.
  - Pitfall: a reason restated from memory is what the decision quiz caught before 485 T130 dropped it (process-format.md,
    "The capture rules": the pilot's Q9), and a rule written for an owner no ident holds is what 485 T24's third run found five
    times.
  - A card over the size with every named cut made is a size alone and owes no builder (490 T65): the next run reads it as it
    stands. Pitfall: 490 T02's round 2 filed a builder for a card 240 bytes over.
- Run `make process-refs IDENT=<IDENT>`, then `check process-idents --of <IDENT>`, `check house-style-delta` and `check md-size` told the
  base of work not yet checked (`KARO_DELTA_BASE`, HEAD's merge base with `staging`: what stands there was checked at its own
  hand-in, 511 T27), before the hand-in: the checks a conversion trips on, each in seconds.
  <!-- PROCESS: CLOSE_OUT_RUN_BY_SCRIPT.own_reds_stop -->
  - A red is the ident's own (its directory, a citation of it) or in a file changed here; any other is printed as passed over and
    stops nothing (500 T46). The whole tree is judged once, by the same rule (`--of-whole`), at the close-out's filing.
  - Pitfall: quick, run whole, went red on cheap text checks after about 100 s, twice in 483 T33's trial's conversion and once in its
    fix round 1 (477 T409's line).
- Hand in by the docs route: in the coordinator's tree a commit of `docs/process/<IDENT>/`, the cited file and each other ident's `refs.json` that
  `make process-refs` says it wrote too (495 T50) alone, filed
  onto `staging` with every other round's by the close-out's one `make file-staged COMMITTED=1`, at its record step; in a held tree the same paths staged, the task's own hand-in carrying it.

## Close-out

- A set-aside finding's fact is read once, by the `fix-reader` (`.claude/agents/fix-reader.md`, 490 T68): given `TREE=`, `IDENT=`,
  `VERDICT=` and the set-aside findings, it returns them as a verdict, each FIX completed from the code with its path on a
  `READ:` line, and a `LEFT:` line for each it cannot settle or that changes code. The workflow keeps the completed ones as
  `<COMMON>/karo-close-out/<FEATURE>-<TASK>-facts<run>.md` and sends that to `verdict-apply` in the same round; only the `LEFT:`
  lines, and what that second apply sets aside, go to a fix-round builder, who reads the source notes.
  - Pitfall: a whole builder for facts the code states cost 2.2M tokens and 9.7 min (490 T61, conversion trial 2's); trial 3's
    six, read once and applied, took 62 s and about 37k tokens for the apply.
- The next `process-format` run on the ident, under process-format.md's stopping rule (`fix_rounds`, `third_run_classed`), or
  the round arbiter's ruling on its format trigger, judges the edit: the close-out cycle runs the bundle and the dispatch again
  after the step's reply. That run's passing verdict, or the ruling, is the conversion task's `FORMAT=` to
  `make procedure-close`, which records it as the plan review's verdict is - the close-out that replaces the plan review here.
  - The closing run's findings (`closing_run`, 495 T22) are applied by this step once; what it sets aside goes to the round
    arbiter, not to the `fix-reader` or a builder, and no run follows.
  - Pitfall: a set-aside finding, a size alone excepted, is still open: it is completed and applied, or built, before the next run, or
    that run finds it again.
