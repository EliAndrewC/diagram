# Inventory, unit e: constitution Principles I to V, VII to IX, XI and XVII

Load this file when: you need the ruling on a rule of those ten principles (feature 496 T05; plan D1; spec FR-001).

**What was read**: `.specify/memory/constitution.md` at tree commit `d25f4a26c6` (its own last commit `5d9037d897`, 2026-12-08, the
one units a to d read), lines 744-872, 1114-1172, 1461-1514 and 2224-2253. Line numbers below are that file's. Nothing is deleted or
moved by this file.

## Parts

- [pages-and-pool.md](e-writing-and-pool/pages-and-pool.md): Principles I, II, III, VII and VIII, rows I-01 to VIII-02
- [gm-source-and-setting.md](e-writing-and-pool/gm-source-and-setting.md): Principles IV, V, IX, XI and XVII, rows IV-01 to XVII-04

## How a rule was ruled

By unit a's rules ([its head file](a-verify-and-workflow.md), "How a rule was ruled") and unit c's on a check an agent makes. "No check
found" and "lacks it" rest on searches of `docs/`, `scripts/`, `rust/`, `.claude/`, `l7r/` and the `Makefile` on 2026-12-18, not on a
reading of every process decision. One thing of this unit's own: most of these principles were written for gm-assistant, whose skills
make relics, names and vows. A rule about a kind of thing this repository does not make is `dropped`, its ground saying so;
gm-assistant's own constitution holds all ten principles and is not touched by this feature.

## Counts

| section | rows | enforced | wanted | dropped |
|---|---|---|---|---|
| Principle I | 7 | 1 | 1 | 5 |
| Principle II | 3 | 0 | 0 | 3 |
| Principle III | 2 | 0 | 0 | 2 |
| Principle IV | 3 | 0 | 1 | 2 |
| Principle V | 5 | 3 | 2 | 0 |
| Principle VII | 3 | 0 | 0 | 3 |
| Principle VIII | 2 | 0 | 1 | 1 |
| Principle IX | 6 | 1 | 5 | 0 |
| Principle XI | 9 | 0 | 8 | 1 |
| Principle XVII | 4 | 2 | 2 | 0 |

No row rests on a RETIRED mark, so all 17 dropped rows are for T08 to rule on: I-01 to I-05, II-01 to II-03, III-01, III-02, IV-02,
IV-03, VII-01 to VII-03, VIII-02 and XI-03. I-01 to I-05 and II-01 to II-03 carry a NOT APPLICABLE mark in the text.

## For T08

- **Principles I and II: their mark rests on something no longer so.** The text says this repository ships "not browser pages". It has
  written an interactive HTML page beside every map since feature 134, and builds the research site (`research/site/`). The plan
  template says of Principle I that a browser page added here "is the signal to reinstate the gm-assistant entry, not to skip it". The
  rows are `dropped` as marked, since no page here was found to have been held to them. Whether some of it is wanted for those pages is
  for T08: I-01, the GM's own viewport and zoom, first.
- **XI-03**: the macron rule is dropped because the record and the modals write macrons. The alternative is to call those a defect.

## For T11

Done by T11, 2026-12-19: each row says where its rule stands. The list below is what stood before it.

- The GM's words under XVII-01 stand whole in no live file but the constitution, and are carried whatever the row's ruling. The row is
  ruled enforced, so a move of the wanted rows alone would lose them.
- `usage/part-1.md` (17,014 bytes of its 20,000) takes the seven rows XI-02a to XI-07 but for XI-03, none of them written
  there yet; `CLAUDE.md` takes IX-01 and IX-05, a clause each (`wc -c`, 2026-12-18).
- V-01b: the guard's gap is filed as T27. The rule's home has its words already.

## For T12 and T13

Files that cite Principle I only for "the author is not a reliable reviewer" take I-06a's decision or I-06b's home:
`scripts/container/append-system-prompt.md`, `scripts/gates/review-gate.sh`, `docs/guidance/maps/usage/part-1.md` and `part-2.md`, and
`docs/guidance/maps/migration-plan/part-1.md`.

## Headings and clauses that hold no rule

| lines | what it is |
|---|---|
| 744, 800, 820, 835, 856, 1114, 1129, 1155, 1461, 2224 | the ten headings |
| 746-750, 802-805 | the two NOT APPLICABLE marks, and where map style is governed |
| 871 | that our own text may be changed freely: a permission |
| 1510-1513 | why Principle XI binds |
| 2229-2238 | why a README is the wrong place, and the case behind it, the reason for XVII-01 and XVII-03 |
| 2247-2248 | what a README is still for |
