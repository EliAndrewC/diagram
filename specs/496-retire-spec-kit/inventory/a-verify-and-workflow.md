# Inventory, unit a: constitution Principle VI and the Development Workflow

Load this file when: you need the ruling on a rule of those two sections (feature 496 T01; plan D1; spec FR-001).

**What was read**: `.specify/memory/constitution.md` at tree commit `ab2711115a` (its own last commit `5d9037d897`, 2026-12-08),
lines 873-1112 and 2328-2547. Line numbers below are that file's. Nothing is deleted or moved by this file.

## Parts

- [principle-vi.md](a-verify-and-workflow/principle-vi.md): Principle VI, "Verify Before Reporting Done", rows VI-01 to VI-29
- [development-workflow.md](a-verify-and-workflow/development-workflow.md): the Development Workflow, rows DW-01 to DW-39

## How a rule was ruled

- **enforced**: a process decision or a check (a guard, a gate step, a make target that refuses or does it) was opened and the
  clause found there. The ground names it. Such a row goes into the list the session rules on (T08).
- **wanted**: nothing enforces it and it still holds. A rule that stands only in a guidance document is here, not under `enforced`,
  since nothing holds a session to it. `Home` is the document or decision that will hold it; "stands there" means the rule is
  already written in it, so the move is to check the words and repoint. A part of the rule it lacks is named.
- **dropped**: it no longer matters, and the ground says why. Such a row goes into the list the session rules on (T08).
- A rule whose parts are ruled differently is a row for each part (`VI-13a`, `VI-13b`).
- `CONCERN_FITS_EXISTING_IDENT` and `CONCERN_NEEDS_OWN_IDENT` were opened for the rules no document owns: both say "No procedure
  yet", the judgment being the session's. The home such a row names is this builder's judgment, and the row says "No owner found".
- "No owner found" and "no check found" rest on searches of `docs/`, `scripts/`, `rust/`, `.claude/` and the `Makefile` on
  2026-12-18, not on a reading of every process decision.

## Counts

| section | rows | enforced | wanted | dropped |
|---|---|---|---|---|
| Principle VI | 33 | 12 | 17 | 4 |
| Development Workflow | 44 | 10 | 19 | 15 |

## Settled with another unit

Principle X (unit b, T02) states two of these rules again: VI-06 (saved fixtures) and DW-10 (a failing test first). One home serves
both; where T02's row names another, T09 takes one and repoints the other. DW-35 is VI-11 stated again and shares its home.

## Headings and clauses that hold no rule

| lines | what it is |
|---|---|
| 873, 2328 | the two section headings |
| 881-882, 2363-2365 | the notes on the Python checks that went |
| 894-897 | the roll counts of features 213 to 219, within VI-07 |
| 926-930 | feature 126's 48-map cohort, the reason for VI-12 |
| 964-967 | why a sequential run is cheap, the reason for VI-15 |
| 987-993 | the three guards walked around in feature 126, the reason for VI-18 and VI-19 |
| 1070-1076 | why a clock is no gate (feature 375), the reason for VI-25a |
| 1082-1084, 1107-1109 | feature 126's slowdown, the reason for the retired bookends (VI-26) |
| 2347-2350 | why a number is claimed under a lock, the reason for DW-03 |
| 2401-2402 | the measured cost of three serial reviews, the reason for DW-14 and DW-15 |
| 2413-2418, 2455-2465 | the GM's words on the two audits, quoted for DW-18, DW-23 and DW-25 |
| 2522-2525 | the measured cost of cycles, the reason for DW-30 to DW-34 |
