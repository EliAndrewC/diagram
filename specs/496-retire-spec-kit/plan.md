# Implementation Plan: feature 496, retire Spec Kit

**Branch**: none (main, in the coordinator's tree) | **Date**: 2026-12-18 | **Spec**: `spec.md` (FAITHFUL, 2026-12-18 round 3, 7b6bbaf521)

**Input**: `spec.md`; `request.md`, both sections, as it stood at 775383552b. A bare `T<n>` is this feature's. Where this plan says "the
session's choice", neither the GM nor the proposal he approved says it. Out: the extraction into another project, and what
features, tasks and backlogs become (489 T92, T93).

## Summary

The inventory comes first and only reads and writes the rulings (T01 to T07). The GM is shown the list, and nothing is deleted before
he answers it (T08). Then the rules still wanted go to their homes (T09 to T11), the citations follow (T12, T13), the constitution is
deleted (T14), the live documents give our own route (T15) and Spec Kit's files are deleted (T16). Our own files move to `.tooling/`
(T17 to T20). Last, the name leaves our code, once 494 T39 and T40 land (T21 to T23), and T24 runs the closing searches. The task
lines are in `plan/d10-task-list.md`.

## Technical Context

Markdown for T01 to T16, Rust for T12 and T16 to T23: the gate's `author`, `archive`, `record`, `downloads`, `research`, `checks`,
`cohort`, `land`, `plan`, `trials` and `measure_time` crates, `rust/guard/`, `rust/embed/`. HELD files, each opened by `make
guard-edit FILE=<file> WHY="<reason>"` before its first edit: `rust/guard/shared/src/**` but its tests, the root `Makefile`,
`scripts/*.sh`. Tested by `make rust-test CRATE=<crate>`, `make hooks-test` and `make done`. Single-artifact target and performance
bookends: N/A, no generator or engine change.

## Constitution Check

It stands until T14 deletes it, so this plan answers it.

- **I, II, III, VII, VIII, IX, XI, XII, XIX**: N/A - no interface, pool content, in-world text, generator or map change; their rules
  are ruled by the inventory like the rest.
- **IV, V**: PASS - a GM quotation moves whole, with its date, to one home (D4); no SOURCE block is edited, and no words of
  his already in `request.md` (T08 adds his answer).
- **VI, XIII**: PASS - each task line says what proves it; `make done` is green at each landing, each deleting or moving line naming
  what must change in the same landing (D5 to D7).
- **X, XVIII**: PASS - red-first tests; the shared ledgers' test is SC-006's (D7).
- **XIV, XV, XVI, XVII**: PASS - no README of ours is touched (the one deleted is Spec Kit's own extension's); every choice is labeled.

## Decisions

**D1 - the inventory, split by section** (FR-001, FR-007; US1 scenarios 1 to 3). The spec's "first task" is one inventory in six
units and a second reader, the session's choice: the constitution without its change log is 123,622 bytes (measured 2026-12-18,
`wc -c` less the change log), and each rule ruled already enforced also costs opening the decision or check that enforces it. Units,
by the bytes of their sections (measured 2026-12-18, `awk` over the headings); the cut itself is a GUESS at one builder's load:

| task | what it rules | bytes | writes |
|---|---|---|---|
| T01 | VI; Development Workflow | 30,819 | `inventory/a-verify-and-workflow.md` |
| T02 | X; XVIII; Technical Standards | 24,057 | `inventory/b-code-and-guards.md` |
| T03 | XII; XIX | 29,217 | `inventory/c-research-and-placement.md` |
| T04 | the opening, before Principle I; XIII to XVI; Governance | 24,584 | `inventory/d-defects-and-fidelity.md` |
| T05 | I to V; VII to IX; XI; XVII | 14,945 | `inventory/e-writing-and-pool.md` |
| T06 | rules of ours in Spec Kit's files (D2) | 250,539 | `inventory/f-spec-kit-files.md` |

Each unit writes only its own file under this feature's directory, so they run side by side. A file past the 20,000-byte bar is
split by section. A row holds: id (`VI-07`), where the rule stands, the rule in a line, the ruling (`enforced`, `wanted` or
`dropped`), the ground, and any GM words it quotes with their date. `enforced` names the decision or check opened and the clause
found there; a rule enforced in part is split, a row for each part. `wanted` names the home: the decision or document that owns the subject, or, where
none does, the one `CONCERN_FITS_EXISTING_IDENT` and `CONCERN_NEEDS_OWN_IDENT` give. A heading or clause with no rule is listed as
holding none (SC-001). Each file records the constitution's commit it read.

**D2 - the files to be deleted are read whole** (FR-007; US3 scenarios 2 and 3). Spec US3 scenario 3's search gives 42 files: 13 of the
14 skills and 29 under `.specify/` (measured 2026-12-18, sha256 against the two manifests, our own templates, `affects.json` and the
constitution left out). `git log` from each file's first commit helps tell our lines from Spec Kit's; it replaces no reading. T06 also
rules the templates by a search it records. The same search run for this plan on 2026-12-18 (`git grep` outside Spec Kit's commands and
scripts, the specs and records left out) gives: **ours**, `trial-template.md`, `derivation.md`, `phase-checklist.md`,
`plan-template.md` (read by the `docs_mechanism` check) and `spec-template.md` (read by the `spec_figures` tests); **unused**,
`tasks-template.md`, `checklist-template.md` and `constitution-template.md`, the second named only by a baseline row.

**D3 - the list and the GM's answer** (FR-002; US1 scenarios 4 to 6). T07 is done by a builder who ruled no row: it looks for a
rule with no row, then writes `inventory/list.md`: every dropped rule with why, every enforced rule with what enforces it, and the
change log, named as not carried. T08 is the session's, not a builder's: it puts the list before the GM by `make gm-question`, quotes his
answer with its date in `request.md`, and changes the rows he changes. T08 is ticked only on a message of his that answers the list.
Every task that deletes waits on T08, in its `(waits: ...)` and in words.

**D4 - the homes** (FR-003). T09 to T11 write each `wanted` row, with its GM words, into its home, and mark the row with where it
now stands. They delete nothing, but wait on T08, since his answer may change a ruling (the session's choice). Three tasks is a GUESS:
the rows are not counted until the inventory is done, so T08 records the count for each unit and the session files another task where
one builder could not hold a share. Such a task takes a number outside the ranges T12 and T13 wait on, so its line says it lands before
each of the two, by number, in the words the queue reads (`set_down_hooks.rs`'s `BEFORE`).

**D5 - the citations and the constitution** (FR-004, FR-005; US2; US4 scenario 2). T12 takes code (`rust/`, `scripts/`, the `Makefile`,
`tests/`), T13 text (`CLAUDE.md`, `.claude/agents/`, `docs/`, `research/`, `pool/`, `l7r/`, `legacy-hand-authored-pool/`, where only
the notes' citations change and never a map, and the templates of ours). Both search for every form: by numeral, by "Principle N", by clause, by path, and a bare "(XIII)". A citation is repointed by its row's home, and a
review agent names a file its reader can open. T13 also rules each line of the plan template's Constitution Check by its row, and renames
`docs/process/spec-kit-and-reviews.md` and its parts `docs/process/feature-work.md` (the session's choice: it says what the file is
about), after the homes are written, since that file holds rule text a row may name as its home. T14
first compares the constitution with the commits the inventory read: a rule added since gets a row, and where one would go, T14's
builder stops there and hands back, deleting nothing, until the session has shown it to the GM as T08's were and he has answered. Then it deletes the file and runs SC-003's search, which must be clean but
for FR-005's exceptions and the files T16 deletes, each named in the record; T24 runs it again over the whole tree with FR-005's
exceptions alone. In the same landing: `docs_mechanism.rs`'s OPERATIVE list and
the house-style case table's constitution row.

**D6 - Spec Kit's files and our own route** (FR-006 to FR-008; US3). T15 writes the route in `CLAUDE.md` first, then the other live
documents: `make claim`, the GM's words in `request.md`, the spec and its `spec-fidelity` review, the plan sections, the tasks.
It changes the sentences that give a route or only name Spec Kit, and leaves every sentence that states a rule, so it does not wait on
the answer. T16 deletes the 14 skills, the scripts, extensions, integrations,
workflows and their settings, the unused templates and `l7r-gate speckit`. In the same landing: the `author` crate's `reads` line, the
baseline row of `checklist-template.md` in `docs/settings/process-citation-baseline.jsonl`, the event log's "a speckit skill" arm with
its hook test, and `CLAUDE.md`'s Folders line.

**D7 - the new home is `.tooling/`** (FR-009, FR-010; US4), at the root of each tree and of the mirror: `.tooling/templates/`,
`.tooling/affects.json`, each tree's `feature.json`, and the mirror's ledgers, locks, archive and caches under the names they have. The
session's choice. One directory, because the spec asks for a home and `docs/settings/` cannot hold the uncommitted state; `.tooling`,
because the name is free, fits files that are no map's, and is not mistaken for the engine's `l7r/` as `.l7r/` would be.

- **One resolver** (T17): a function of the shared crate gives each path, and every reader and writer asks it. It answers the new path
  where that exists, else the old one where that exists, else the new one. So code from after the move works on a tree or a mirror not
  yet moved.
- **The old path stays a link** until T20. Guards run `develop`'s shared build against every tree (489 T01), so old code meets moved trees
  and new code meets unmoved ones. Each tree's `.specify/feature.json` is a link its writer makes; `.specify/affects.json` and each moved
  template leave a tracked link, the lane's reader of `phase-checklist.md` (`land/cheap.rs`) among their old readers.
- **The shared state moves by exchange** (T17 writes the command, `make tooling-home`; the session runs it, T19). For each name the
  mirror's status lists, it puts at `.tooling/<name>` a link to `../.tooling/<name>`, which does not resolve and so reads as absent,
  then swaps the two names in one step (`renameat2` with `RENAME_EXCHANGE`). The old name is then a link to the file at the new one,
  and at no moment is either name free to be created afresh. Tried on 2026-12-18 in a scratch directory of `/diagram`'s disk: a lock
  held across the swap still refused a taker by either path, and rows appended by both paths reached one ledger. A directory swaps the
  same way. T17's test repeats it for feature numbers, download ids and prefixes, an old-path taker and a new one at once (SC-006).
- **The ignore lines land first**, for the new names and for the old ones as links: today's lines for the four directories end in a
  slash, which matches no link (tried 2026-12-18 in a scratch repository: the link showed as untracked), so T17 writes them without it.
  The command refuses where `git check-ignore` in `/diagram` would not ignore a new path, or an old one once a link (its line ends in a
  slash), so no state shows as untracked or is committed. It copies and deletes nothing, can be run again, and prints each name moved.
- **Moving files in the same landing** (T18): the `plan` crate's `reads` line, `docs_mechanism.rs`'s list, the checklist scan and its
  baseline row, the clone-sync guard's re-track check, and the path lists of `stamp.rs` and the builders' policy.
- **The end** (T20): once every tree of `git worktree list` holds T18's commit and T16 has landed, the fallback, the links and the old
  ignore lines go, and the gate, a claim, a trial's start and the archive's search are run in a tree with no `.specify/` (SC-005).

T17 to T19 delete nothing and do not wait on the GM's answer (US1 scenario 5), so they may be built beside the inventory.

**D8 - the new names** (FR-011; US5; the session's choice). The shared module `speckit` becomes `features`, in whichever crate 494 T40
leaves it. `make speckit-todo` and `l7r-gate speckit-todo` become `make open-features` and `l7r-gate open-features`, the `cohort`
module `open_features`; no old name is kept beside the new. The event log's category "spec-kit step" is written "feature step", and the
where-time readers book the old words in old rows to the same column (FR-011's exception). `SPECIFY_FEATURE` and
`SPECIFY_FEATURE_DIRECTORY` stay. T22 records the open-feature list before and after (SC-008). T23 takes the comments in code files.

**D9 - what waits, and how the tools read it.** A line's `(waits: ...)` holds one task or one range of this feature alone
(`set_down_hooks.rs`'s `LANDS`), so T21's wait on 494 is in its words and in its queue entry, which the session writes: `make queue-add
F=496 T=T21 KIND=build-half WAITS="494:T39 494:T40"`. Were one of those
two withdrawn, its wait is dropped. T22 and T23 wait on T21. T08 and T19 are the session's own, and the queue reads no words that say
so: the session gives each its entry as it files it, `make queue-add F=496 T=T08 KIND=closing-half WAITS=session` and the same for T19,
the word that keeps a task from every builder (470 T72). So no builder can tick T08 and release the tasks that delete. T24 waits on
every other task and runs SC-003, SC-005, SC-007 and SC-008 over the whole tree.

**D10 - the tasks** are in `plan/d10-task-list.md`. T01 was filed by `make task-add`; the session files the rest from the list in its
order, since each such filing also joins the pool's standing run list.

## Review history

- 2026-12-18, round 1: CHANGES REQUIRED, 3 items (the constitution's opening unassigned; T14's search before T16; the legacy pool's
  notes in no task), applied, with the `request.md` wording.
- 2026-12-18, round 2: FAITHFUL.

## Task sections

<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/01-t01-to-t02.md`
- `plan/02-t03-to-t04.md`
- `plan/03-t05-to-t06.md`
- `plan/04-t07-to-t08.md`
- `plan/05-t09-to-t10.md`
- `plan/06-t11-to-t12.md`
- `plan/07-t13-to-t14.md`
- `plan/08-t15-to-t16.md`
- `plan/09-t17-to-t18.md`
- `plan/10-t19-to-t20.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T21 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T21 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

### T22 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T22 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

### T23 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T23 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

