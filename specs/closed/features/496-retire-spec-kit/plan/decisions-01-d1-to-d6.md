<!-- Part 1 of specs/496-retire-spec-kit/plan.md, its head's oldest decisions, whole and in order (477 T384); plan.md lists every part -->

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

**D3 - the list and the session's rulings on it** (FR-002; US1 scenarios 4 to 6). T07 is done by a builder who ruled no row: it looks for a
rule with no row, then writes `inventory/list.md`: every dropped rule with why, every enforced rule with what enforces it, and the
change log, named as not carried; a rule dropped on judgment, not on a RETIRED mark, is marked so. T08 is the coordinating session's, not
a builder's, and asks the GM nothing: "I don't need to sign off on the speckit deletions, I trust you to handle them based on the plan
you've outlined" (the GM, 2026-12-19). The session reads the list whole, rules on each row so marked (it stays dropped, or becomes
`wanted` or `enforced`), and records the ruling, its ground and its date on the row in the inventory; T08 is ticked on those recorded
rulings. That check in his place is the session's choice. Every task that deletes waits on T08, in its `(waits: ...)` and in words.

**D4 - the homes** (FR-003). T09 to T11 write each `wanted` row, with its GM words, into its home, and mark the row with where it
now stands. They delete nothing, but wait on T08, which may change a ruling (the session's choice). Three tasks is a GUESS:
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
builder stops there and hands back to the session, deleting nothing, until the session has ruled on it as on T08's rows. Then it deletes the file and runs SC-003's search, which must be clean but
for FR-005's exceptions and the files T16 deletes, each named in the record; T24 runs it again over the whole tree with FR-005's
exceptions alone. In the same landing: `docs_mechanism.rs`'s OPERATIVE list and
the house-style case table's constitution row.

**D6 - Spec Kit's files and our own route** (FR-006 to FR-008; US3). T15 writes the route in `CLAUDE.md` first, then the other live
documents: `make claim`, the GM's words in `request.md`, the spec and its `spec-fidelity` review, the plan sections, the tasks.
It changes the sentences that give a route or only name Spec Kit, and leaves every sentence that states a rule, so it does not wait on
T08. T16 deletes the 14 skills, the scripts, extensions, integrations,
workflows and their settings, the unused templates and `l7r-gate speckit`. In the same landing: the `author` crate's `reads` line, the
baseline row of `checklist-template.md` in `docs/settings/process-citation-baseline.jsonl`, the event log's "a speckit skill" arm with
its hook test, and `CLAUDE.md`'s Folders line.

