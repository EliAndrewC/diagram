# Inventory, unit d: the constitution's opening, Principles XIII to XVI and Governance

Load this file when: you need the ruling on a rule of those sections (feature 496 T04; plan D1; spec FR-001).

**What was read**: `.specify/memory/constitution.md` at tree commit `808fd96b79` (its own last commit `5d9037d897`, 2026-12-08, the
one units a to c read), lines 727-742, 1857-2187 and 2549-2594. Line numbers below are that file's. The change log above line 727 is
not ruled: it is carried nowhere (spec FR-004). Nothing is deleted or moved by this file.

## Parts

- [opening-and-governance.md](d-defects-and-fidelity/opening-and-governance.md): the opening, rows OP-01 and OP-02, and Governance,
  rows GV-01 to GV-09
- [regressions-and-defects.md](d-defects-and-fidelity/regressions-and-defects.md): Principle XIII, rows XIII-01 to XIII-20, and
  Principle XIV, rows XIV-01 to XIV-09
- [persistence-and-fidelity.md](d-defects-and-fidelity/persistence-and-fidelity.md): Principle XV, rows XV-01 to XV-07, and
  Principle XVI, rows XVI-01 to XVI-15

## How a rule was ruled

By unit a's rules ([its head file](a-verify-and-workflow.md), "How a rule was ruled") and unit c's on a check an agent makes: it is
`enforced` where the push refuses the work until that check has an answer and the agent's contract holds the clause. "No check found"
and "stands in no other file" rest on searches of `docs/`, `scripts/`, `rust/`, `.claude/`, `specs/` and the `Makefile` on 2026-12-18,
not on a reading of every process decision. A check a switch has turned down is still named, and the row says where the switch stands.

## Counts

| section | rows | enforced | wanted | dropped |
|---|---|---|---|---|
| the opening | 2 | 0 | 0 | 2 |
| Principle XIII | 23 | 4 | 18 | 1 |
| Principle XIV | 10 | 1 | 9 | 0 |
| Principle XV | 9 | 2 | 6 | 1 |
| Principle XVI | 18 | 8 | 10 | 0 |
| Governance | 11 | 2 | 2 | 7 |

Dropped on judgment, the text marking none of them RETIRED: OP-01, OP-02, XIII-19, XV-07, GV-01, GV-02a, GV-03, GV-04, GV-05, GV-06
and GV-08. All but XV-07 and GV-08 are rules about the constitution itself.

## For T08

- **XIV-01 and what is done now.** The rule has every defect fixed where it is found, but for an architectural change. The GM,
  2026-12-05 (`docs/gm-rulings/part-2.md`, "A tier review's edge finding is carried as a task, not fixed in place"), asked whether
  "our 'fix in place' policy is too rigid", and such a finding is now filed; a builder too files what it finds and leaves
  (`scripts/container/builder/common.md`). The row is `wanted` as written; whether it is moved with that narrowing is for T08.
- **GV-01**: whether a line should say which document wins once the constitution is gone.

## For T11

Done by T11, 2026-12-19: each row says where its rule stands. The list below is what stood before it.

- Nearly every wanted row stands already in `docs/process/spec-kit-and-reviews/part-1.md` or `part-2.md`, which T13 renames. Part 2
  has 2,566 bytes left of its 20,000, part 1 has 8,301 (`wc -c`, 2026-12-18).
- What those homes lack is named on the rows: XIII-01, XIII-07, XIII-08, XIII-16, XIII-18, XIII-20, XIV-05, XV-02a, XV-06, XVI-07,
  XVI-10b and XVI-11.
- One passage of the GM's stands in no other file and is carried whatever its row's ruling: XV-02b's, of 2026-08-23. GV-05's, of
  2026-09-06, stands in none either, and its rule is dropped with the version it speaks of.
- To correct: part 2 opens by calling a waiver "the GM's to grant", and its last bullet on regressions says it is the round arbiter's,
  which is right (XIII-17a). Part 1's "One constitution for the whole repo, deliberately" goes with the constitution.

## Headings and clauses that hold no rule

| lines | what it is |
|---|---|
| 727, 742, 1857, 1984, 2048, 2099, 2549 | the headings |
| 729-732, 736-737 | what the constitution governs, and where it came from |
| 1859-1861, 1986-1990 | the GM's words, quoted for XIII-01 and XIV-01 |
| 1978-1982, 2045-2046 | why the two principles bind |
| 2018-2026 | why a defect is fixed on contact, the reason for XIV-01 |
| 2050-2058 | how the GM works, and his words, the reason for XV-01 and XV-02 |
| 2081-2083 | feature 126's four wrong diagnoses, the reason for XV-04 |
| 2128-2133, 2138 | feature 169's third round, the reason for five rounds (XVI-08) |
| 2149-2151 | why an amendment's rounds count apart, the reason for XVI-10a |
| 2159-2169 | feature 126's carve-out, the reason for XVI-01 and XVI-02 |
| 2171-2176 | the author of a thing is not its reviewer: Principle I's, unit e's to rule |
| 2594 | the version line |
