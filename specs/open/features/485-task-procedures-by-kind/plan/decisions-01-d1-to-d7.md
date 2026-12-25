<!-- Part 1 of specs/485-task-procedures-by-kind/plan.md, its head's oldest decisions, whole and in order (477 T384); plan.md lists every part -->

**D1 - the kind on a task (US1 scenario 3, FR-003; how is the plan's).** The tag is `[procedure: <name>]`, written after a task
line's leading tags beside `[kind: <change kind>/<domain>]`; the word "procedure" keeps it apart from 477 T343's change kind and the
brief's KIND= (this plan's choice). The first name is `process-decision-conversion`. One reader in the shared crate,
`l7r_shared::procedure`, lists the procedures and reads a line's tag; `make task-add PROCEDURE=<name>` writes it. It accepts a
name with a procedure file, or one of US3's list with none yet (`research`, `implementation`, `tooling`, `documentation`), whose
task runs the default (FR-002, Edge Cases); it refuses only a name with neither. `make queue-add` copies the line's tag into the entry as `procedure=<name>`, refusing a `PROCEDURE=` that
differs from the line. A line with no tag runs the default (FR-002).

**D2 - the procedure file (US1 scenario 1, FR-001; where is the plan's).** `docs/process/procedures/<name>.md`, three `## `
headings in order - `Opening check`, `Working checklist`, `Close-out` - and one line under the first naming whether it replaces the
plan review (`replaces: plan review` or `replaces: nothing`). A checklist step is a list line, its pitfall a nested line under it.
The reader refuses a file missing a part or the `replaces:` line, and `make quick` runs it over every procedure file. A
`replaces: plan review` file whose Close-out names no recorder command is refused too (US1 scenario 4: no replacement named, no
skip). `docs/process/procedures/CLAUDE.md` holds US3's list (T05).

**D3 - the brief (US1 scenario 3, SC-003).** `make builder-brief` reads the task's tag. For a procedure replacing the plan review,
its standing block names the procedure file's three parts, their counts and the file, in place of its plan-section, `make decide`
and plan-review lines, and its STOP POINT line reads: hand in; the close-out is the session's. For a `replaces: nothing`
procedure, the block names its three parts beside the plan-section, `make decide` and plan-review lines, with today's STOP POINT. The
brief names the parts and does not print their text, as T03 built it: the file is read whole by the builder, and the block stays
under the size `agent-prefix-hooks` refuses a repeat of (this plan's reading of SC-003's "carries"). A default task's block is held to a test that it still carries
its plan-section, `make decide` and plan-review lines and today's STOP POINT, and none of a procedure's text (FR-002, SC-003). `scripts/container/builder/common.md` gains a paragraph THE PROCEDURE beside THE REVIEW
TIER saying so.

**D4 - the opening check (US2 scenario 1, FR-006).** `make builder-brief` runs the procedure's opening check before it takes the
pool tree, so before any edit; a refusal names the task and the default (re-file without the tag), with no escape (the spec gives
none). For `process-decision-conversion`: the task line names exactly one ident in backticks that is a `docs/process/<IDENT>/`
directory at the tree's base, and each path of the queue entry's `files=` is under that directory, is a file carrying a
`PROCESS: <IDENT>` citation, is a test file (`l7r_gate_core::test_files::of`) of such a citing file the same `files=` declares
(485 T169), or is one of the conversion's own records, the files a make target writes for it:
`specs/<feature>/tasks.md` and the plan stub `make task-add` writes for a filing, and `specs/<feature>/plan-review.json`, whose
row `make procedure-close` writes (D6); with them (485 T15) the rest a filing writes - its roll-over's `plan/` and `tasks/` parts
(477 T328, T330) and its archive step's `plan-done.md`, `tasks-done.md` and `archive/` parts (484 T59), every file under those
directories. The scope bounds the builder's own edits: what `make task-add`, `make procedure-close`
and the other make targets that write records write is the tool's write, not the conversion's edit, and stands outside it; no
other file of `specs/<feature>/` is in it (this plan's choice; its source notes are outside the tree, D9). T03 as built admits any
file under `specs/<feature>/`; T10 narrows its opening check to this scope. T169 widens it by those test files alone: a test
file's comments name the card's rules (`tested_behaviors_stated`, 485 T131), 485 T140 added two such files to its entry by hand
(observed 2026-12-25, method: the message of its commit 6dfa3f1409 names both),
and `make task-add` now lists them; a test of a citing file the entry does not declare, or of a file citing another ident, stays
refused. A diff that grows past that scope later is caught by
the close-out recorder (D6).

**D5 - the gates (US1 scenario 4, FR-004; the hold's place, left to the plan, settled here).** The change is made where the plan
crate judges a review owed, `rust/gate/crates/plan/src/plan/status.rs` (`owed_for`, `owed`, its record `plan-review.json`): for a
task whose procedure replaces the plan review it judges the task's close-out record (D6), never a CLEAR verdict. `l7r-gate plan
decided`, `scripts/gates/plan-gate.sh` (the push's hold, run also among the landing's cheap checks,
`rust/gate/crates/land/src/land/cheap.rs`), the tick's hold, `plan-delta` and the landing's first pass
(`rust/gate/crates/land/src/land/ready.rs`) read it; T04 confirms at its base that each reaches `status.rs`, and changes beside it
any that reads `plan-review.json` itself (this plan read only `status.rs`'s record constant and plan-gate.sh's header, observed
2026-12-12, method: grep). The builder-stop hold returns quiet for such a
task, beside 461 T171's tier return, and the hand-in (`make builder-done`) asks neither: the close-out's process-format runs and
claims triage are dispatches the session makes after the hand-in (483 T33's brief; 483 T36's line, "agent dispatches a builder may not
make"), so a hold at the stop or the hand-in would wait on what cannot run yet. The hold therefore sits at the tick, the push and
the landing's first pass alone. `make decide` for such a task prints that its procedure replaces the plan review, names the
close-out command, writes nothing and exits 0. Past review tier `builder`, the tier's batched review leaves out every task whose
procedure replaces the plan review, recorded or not; the tick, the push and the landing still hold it until its close-out is
recorded. T04 reruns the spec's search (US1 scenario 4) at its base and lists each caller with its handling in its
Done line; one it finds beyond these is handled the same way, through `plan decided`; quiet only where the caller is a hold at the builder's stop or the hand-in. T04's line carries
`` changes `PLAN_REVIEWED_BEFORE_TICK.tick_held` ``, `` changes `PLAN_REVIEWED_BEFORE_TICK.push_held` `` and `` changes
`PLAN_REVIEWED_BEFORE_TICK.reviewer_records` ``, and that ident's `history.md` gains the entry `check process-idents` asks.

**D6 - the close-out record (US1 scenario 4: "recorded as the plan review's verdict is").** `make procedure-close F=<feature>
T=<task> FORMAT=<verdict file> TRIAGE=<claims-triaged reply>` writes the task's row into its
`plan-review.json` in the verdict's form, `as: procedure` and its evidence paths, after checking each: FORMAT's verdict is the
last of the stopping rule's runs and passes, or it is the round arbiter's reply recorded on the ident's format trigger, whichever of
its three rulings it gives - `continue`, `accept` or `process-fault` - since the stopping rule makes each bind (`old_text_to_arbiter`,
`docs/process/process-format.md`; 485 T29, amended by 490 T30). A ruling that orders a fourth run passes only with that run's
verdict beside it, refused where the run is missing (527 T67 builds the refusal); the fixes a ruling orders are made first, a
judgment the command cannot check. TRIAGE names the ident's process claims; and the task's diff holds to D4's scope: each touched file
outside the ident's directory is in the queue entry's declared `files=` or carries the ident's `PROCESS: <IDENT>` citation, and
changes comment lines alone (`//` in a `.rs` file, `#` in a shell, Makefile or Python file, `<!--` in a `.md` file, a GUESS of
what a citing comment is), past the records D4 leaves to the make targets that write them (`make task-add`'s `tasks.md` line and plan stub, and
with them, 485 T15, its roll-over's and archive step's parts and tails, `make procedure-close`'s `plan-review.json` row), which stand outside the builder's own edits, and `docs/process/claims-index.json`,
which the triage's record writes. A refusal names the
evidence missing; there is no escape, as `reviewer_records` has none. The check tells a make target's write from a builder's
hand edit by path alone, and for the first cut that is enough (this plan's choice). What already stands behind it: a hand edit of
`plan.md` meets the plan-text edit hold (`rust/guard/shared/src/checks/planhold.rs`), which refuses a write to plan text whose
review is running; a task line edited by hand meets the tick's line checks. Any other hand edit of `tasks.md` or `plan.md`
inside a conversion is an accepted limit of this cut (a GUESS, revisited if a trial shows one).

**D7 - the quiz sample: withdrawn (spec FR-005 as amended 2026-12-16; 485 T130).** The close-out asks no decision quiz, so
there is no sample: `make procedure-close` takes no `QUIZ=` and checks no quiz summary (D6), and no conversion run under the kind
is quizzed at its close-out. The knob `conversion-quiz-every` this decision named was never built (no hit for it under `rust/`,
`scripts/` or the `Makefile`, observed 2026-12-16, method: grep) and is not built now; the question whether a passed 483 FR-035
trial should set it to 0, once to be put with T05's, is not asked. Whether 483's own roll-out sample (483 FR-028, FR-035) is
amended to match is 483's (this plan's reading). `make decision-quiz` stays for a hand run outside the close-out (T130's choice).
