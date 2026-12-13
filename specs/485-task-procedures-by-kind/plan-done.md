# 485-task-procedures-by-kind - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-12 -->
### T01 (spec US2 scenarios 1-3, FR-005: the conversion kind's procedure file, which T02's reader parses and 483's next trial runs)

- **Approach**: one new docs file, `docs/process/procedures/process-decision-conversion.md`, in D2's shape - three `## ` headings
  in order (Opening check, Working checklist, Close-out), `replaces: plan review` the first line under Opening check, each step a
  top-level list line with its pitfall a nested `  - Pitfall:` line, the Close-out naming its recorder `make procedure-close` (D6)
  - and one index line for `procedures/` in `docs/process/CLAUDE.md`. Its figures are 483 T33's trial, 50.5 min of wall clock,
  measured 2026-12-12 (the trial's phase breakdown in this feature's `request.md`), each restated with its share as the spec gives it.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: docs only, no code step | - | - | - | - |

### T01 Approach (checklist part A)

1. **The goal, in the world.** A converting builder and the session closing its task read one file that says what to check
   before the first edit, the three working steps with the trial's pitfall for each, and the close-out in order.
2. **The constraints.** FR-005, FR-006; spec US2 scenarios 1-3 (and 5 for the scope line); plan D2 (shape), D4 (the opening check
   is `make builder-brief`'s), D6 (`make procedure-close`), D7 (`conversion-quiz-every`: 1 on trial, 5 a GUESS after), D9 (the
   step names a landed tool in place of the hand step).
3. **Where each comes from.** G: the GM's request (`request.md`); R: `docs/process/process-format.md` (`source_notes`,
   `reasons_sourced`, `scope_and_reason`, `refs_generated`, the stopping rule's `fix_rounds`, `third_run_classed`,
   `new_ground_fixed`, `old_text_to_arbiter`, the capture rules' Q9); O: 483 T33's trial figures, 483 T31's 27 of 31 findings, observed 2026-12-12, method: the spec's US2
   lines and process-format.md's stopping rule, read whole.
4. **Do they describe the world here?** Yes, measured 2026-12-12 (`git log` of each commit, a grep of process-format.md for each
   rule name, `make help` for each command): 477 T409 landed as dffda5ccbe (`make quick` runs its text, size and ident checks
   first) and 477 T410 as 7b8509d928 (the source-notes path), so per D9 the cheap-checks step names T409's reorder plus `make
   process-refs` rather than running `check process-idents` and `md-size` by hand, every rule name above stands in
   process-format.md, and `make process-refs`, `decision-quiz`, `process-format-bundle IDENTS=` and `arbiter-ask` exist. `make
   procedure-close` and the knob are T03/T04's, named as theirs.
5. **The order.** With T02 (its reader parses this file); before T03, T04 and T05 (its `procedures/CLAUDE.md` list).
6. **The exits.** Green: `make quick` clean over the procedure file and the index line; T02's reader then accepts the file. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `make quick` green (house-style-delta, md-size, process-idents, spec-lint, make-docs) on the build half's
   tree; `make builder-checks` has no crate to run (no code changed).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** nothing: not a defect - a new procedure file a converting builder reads in place of the plan review.

Decisions the plan did not dictate, with why:
- Citations `<!-- PROCESS: GUESS -->` for the procedure as a whole (no ident for task procedures stands) and `<!-- PROCESS:
  ROUND_ARBITER_RULES_AT_TRIPWIRE -->` above the Close-out list, as process-format.md's stopping rule cites it; both on their own
  lines outside the lists, so T02's list parse is not broken.
- The Close-out's steps carry pitfalls too (D2 asks them of checklist steps alone): the trial's minutes for each are what justify
  the quiz's sample; T02's reader is to accept them, not refuse them.
- The working checklist ends with a line saying the builder hands in once its source notes are written and the close-out is the
  session's, since its dispatches are ones a builder may not make (483 T36's line).

**Found and left?** none.

**Performance work?** no.

**Decided by a measurement?** no.

<!-- plan-archive: archived 2026-12-12 -->
### T03 (spec US1 scenario 3, US2 scenarios 1 and 5, FR-003, FR-006, SC-001, SC-003: the brief carries the procedure, after its opening check)

- **Approach**: `make builder-brief` (`rust/gate/crates/task/src/builder_brief.rs`) reads each briefed task line's `[procedure:
  <name>]` and, before the tree is taken, `docs/process/procedures/<name>.md` at the tree's base (`staging`'s at `staged`, as the
  task lines are read) through a new module `builder_brief/procedure.rs`: the three `## ` parts in order with their top-level
  items counted, and `replaces: plan review` under the first. For `process-decision-conversion` it runs D4's opening check per
  task - exactly one ident in backticks, `docs/process/<IDENT>/` a directory at the base, each `files=` path of the task's queue
  entries under it, under `specs/<feature>/`, or a file whose `PROCESS:` line cites the ident as a whole word - refused with the
  task and the default named, no escape. Where the procedure replaces the plan review, the block prints a `PROCEDURE` line in
  place of the plan-section line and the default SHAPE line, its STOP POINT reads "its Working checklist, then hand in; the
  close-out is the session's - no plan section, `make decide`, plan review or claims step", and its hand-in waits on "the checks
  clean", not "review CLEAR"; a default task's block is unchanged. `common.md` gains THE PROCEDURE. Red-first: the four new tests
  of `builder_brief/tests/procedure.rs` failed 4 of 4 on the old code (2026-12-12, `make rust-test ONLY=builder_brief::tests::procedure`);
  round 1's fifth test (a repair's brief), T26's refusal and round 2's sixth (a fix-up's line) were not run red, each written after
  its fix.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: one brief's text and refusals, no engine step | - | - | - | - |

### T03 Approach (checklist part A)

1. **The goal, in the world.** A conversion task's builder is briefed with the conversion's procedure and never asked for a plan
   section, `make decide` or a plan review; a conversion whose declared scope reaches past one decision is refused before any tree
   is taken; every other task's brief is as it was.
2. **The constraints.** FR-003, FR-006; US1 scenarios 3 and 4 (a procedure naming no replacing close-out keeps the plan review),
   US2 scenarios 1 and 5; SC-001's refusal at the opening check, SC-003; plan D3 (the brief), D4 (the opening check, before the
   take, no escape), D6 (a diff growing past the scope is the close-out record's).
3. **Where each comes from.** G: the GM's proposal (`request.md`); R: 485 T01's file (`a90bc7661a`, on `staging`), whose parts and
   `replaces:` line the reader parses; O: the block's 2,000-character bar, `agent-prefix-hooks`' `SHARED` (`rust/guard/src/guards/agent_prefix_hooks.rs`), held by the crate's tests.
4. **Do they describe the world here?** Measured 2026-12-12: T01's file has the three headings and `replaces: plan review`
   (`git show a90bc7661a`); T02's `l7r_shared::procedure` is not on `staging` or `develop` (`git log`; `task/485-T02` has no
   commit), so the tag is read by a local function, T07 filed to switch; the conversion's brief measured 1,842 characters on the
   test's real-length count, under the bar, only once the default SHAPE line gave way to the procedure's checklist (2,048 with it).
5. **The order.** After T01 (its file) and beside T02 (the shared reader, T07 after both); before T04 (the gates and `make
   procedure-close`, which the block names).
6. **The exits.** Green: `make builder-checks CRATE=rust/gate/crates/task` clean, the six new tests and every earlier brief test
   passing. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE="rust/gate/crates/task"`: 577 tests passed, the 6 crates built on it compiled,
   no file past the 1,000-line bar (2026-12-12).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** The block's room under 2,000 characters: the procedure's parts are carried by name, count
    and file, not their ~6,000 characters of text (below).
12. **Before any fix.** nothing: not a defect - a new behavior of the brief.

Decisions the plan did not dictate, with why:
- The block carries the three parts by name, their item counts and the file to read whole, not the file's text: D3's "prints the
  procedure file's three parts" taken whole would put ~6,000 characters in a block held under 2,000 by its tests, and a second
  conversion's brief in a session would repeat them, which `agent-prefix-hooks` refuses (its PROCESS decision
  `AGENT_SHARED_PROMPT_IN_FILE`: a shared prompt stays in the file it names).
- The default SHAPE line is dropped for a replacing procedure, the checklist named "your SHAPE": red-first is no conversion's
  shape, and the line's ~230 characters were the room the `PROCEDURE` line needed (2,048 with both). A fix round's source-notes
  SHAPE line (477 T410) still stands.
- A replacing procedure briefed as any kind but `fix` is refused, naming `KIND=fix` (the conversion's queue line is `KIND=fix`,
  and the build-half and measurement stop points each ask their own review steps); a bundle mixing procedures is refused, each
  briefed alone; a `main` repair's brief reads no tag (it has no feature and no task line).
- A lane repair's brief of a tagged task (a `fix` entry) carries the procedure as its first brief does, its opening check run
  again (round 1's objection: FR-003, SC-001).
- A batch's fix-up whose tasks run a procedure carries a line `PROCEDURE <name>: <tasks>.` for each procedure with a file (round
  2's objection, its option (a): FR-003), its ask - read the file, fix those tasks' reds by its Working checklist - said once in
  `common.md`'s THE PROCEDURE: the fix-up's block stood at 1,986 characters on the test's real-length count with that line
  (measured 2026-12-12, two tasks, a lint red), and a longer line naming the file and its ask ran it to 2,108 on three tasks. No
  opening check runs on a fix-up: it mends the batch's reds in the files its tasks already changed, declaring no scope of its
  own, and refusing it would stall the batch the lane owes; its block already asks none of the steps a procedure replaces ("No
  plan section, decide, review, claims or task-start", `FIXUP_STOP`). A fix-up spanning procedures is never refused: one line
  each.
- A tagged task whose queue entries declare no `files=` is refused at the opening check, naming the `make queue-add ... FILES=`
  that declares it (round 1's objection: FR-005, FR-006 - an empty declaration cannot be checked, and D6's record would catch it
  only after the edits).
- D3, the plan's summary and T03's task line say the brief "prints" the parts; the block carries them by name, count and file
  (the first decision above, ruled legitimate in round 1). Their wording is a plan amendment's, the session's to run.
- A procedure naming no replacing close-out keeps the default lines and adds its `PROCEDURE` line after the plan-section line (US1
  scenario 4).
- `builder_brief.rs` reached 1,024 lines (measured 2026-12-12, `make builder-checks`' file-scale check); the repair entry's functions (`repair_of`, `one_builder`, `held_by`, `RUNNER`) moved
  whole to `builder_brief/repair_of.rs`, unchanged.

**Found and left?**
- The tag is read by `procedure.rs`'s own `tag` and parse while T02's `l7r_shared::procedure` builds beside this task; two readers
  of one tag could drift. Not fixed here: T02 has not landed. Filed as T07; lands before T06.

**Performance work?** no.

**Decided by a measurement?** no.

<!-- plan-archive: archived 2026-12-13 -->
### T02 (spec US1 scenarios 1-3, FR-001, FR-003; plan D1, D2: the procedure tag and the one reader of a procedure file, which T03's brief and T04's gates read)

- **Approach**: a new shared module `l7r_shared::procedure` (`rust/guard/shared/src/procedure.rs`) - `of` reads a line's
  `[procedure: <name>]`, `tagged` writes it after the leading tags (over `change_kind::placed`, the kind tag's placing pulled out
  of `change_kind::tagged`), `parse` reads a file into its three parts and `replaces:` line, `find` answers a name (`Some` its
  file, `None` one of US3's `LISTED` names with no file, refused with neither), `check` every file under
  `docs/process/procedures/`. `l7r-gate check procedures` (the checks crate) runs `check` and `make quick` runs it after
  `check process-idents`. `make task-add PROCEDURE=` (`task_add/procedure.rs`, `TASK_PROCEDURE`) writes the tag after the kind
  tag; `make queue-add PROCEDURE=` (`builder_queue/procedure.rs`, its 10th argument) copies the line's tag onto the entry as
  `procedure=<name>`, a new named field of the shared queue entry. T01's file (a90bc7661a), extracted to a scratch root, passes
  `check procedures` (2026-12-12, method: the gate run on it).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: tooling only, no engine step | - | - | - | - |

