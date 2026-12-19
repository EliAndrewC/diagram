# Inventory, unit c: constitution Principles XII and XIX

Load this file when: you need the ruling on a rule of those two principles (feature 496 T03; plan D1; spec FR-001).

**What was read**: `.specify/memory/constitution.md` at tree commit `e491278116` (its own last commit `5d9037d897`, 2026-12-08, the
one units a and b read), lines 1515-1856 and 2254-2275. Line numbers below are that file's. Nothing is deleted or moved by this file.

## Parts

- [grounding.md](c-research-and-placement/grounding.md): Principle XII to line 1750, rows XII-01 to XII-14: the bookends, when
  research comes first, the labels
- [citations.md](c-research-and-placement/citations.md): Principle XII from line 1752, rows XII-15 to XII-22: sources, quotations,
  footnotes, the research boxes
- [principle-xix.md](c-research-and-placement/principle-xix.md): Principle XIX, rows XIX-01 to XIX-07

## How a rule was ruled

By unit a's rules ([its head file](a-verify-and-workflow.md), "How a rule was ruled"), with the same limit: "no owner found", "no
check found" and "nothing does" rest on searches of `docs/`, `scripts/`, `rust/`, `.claude/` and the `Makefile` on 2026-12-18, not on
a reading of every process decision. Two things of this unit's own:

- **A check an agent makes** is ruled `enforced` where the push refuses the work until that check has an answer, and the agent's
  contract holds the clause. The push asks that an answer is recorded, not that it is clean.
- **A test named by the constitution that went with pytest** enforces nothing today. Where no Rust check was found in its place the
  rule is `wanted`, though `research-doctrine/part-2.md` and `part-3.md` still name the old test as what holds it.

## Counts

| section | rows | enforced | wanted | dropped |
|---|---|---|---|---|
| Principle XII, to line 1750 | 34 | 3 | 29 | 2 |
| Principle XII, from line 1752 | 36 | 17 | 15 | 4 |
| Principle XIX | 10 | 1 | 8 | 1 |

Dropped on judgment, not on a RETIRED mark: XII-09d, XII-14a, XII-15b, XII-15g, XII-16c, XII-19b and XIX-07a. These are for T08 to rule on.

## For T10

Done by T10, 2026-12-19: each row says where its rule stands. The list below is what stood before it.

- Five passages of the GM's stand in no other file: the ones under XII-08a, XII-09a, XII-10a and XII-12b in `grounding.md`.
- The research doctrine stands at 17,141 bytes of its 20,000 and takes most of the wanted rows it lacks; its part 1 (9,844) and part
  4 (11,008) have room (`wc -c`, 2026-12-18).
- What the rows ask corrected: the doctrine's "only if it is silent does the GM rule" and its part 1, step 4 (XII-09d, if it stays
  dropped); `_knobs.py` in part 1 (XII-09c); the roster in `research-record-rules/part-2.md` (XII-15b); the repair passes in
  `placement/part-3.md` and "The settle" in `gate.md` (XIX-03).

## Headings and clauses that hold no rule

| lines | what it is |
|---|---|
| 1515, 2254 | the two section headings |
| 1543-1555 | the `rape` overlay, the reason for XII-04 and XII-05 |
| 1557-1565 | the dike-pond claim that was wrong, the reason for XII-06 |
| 1602-1604 | why an unresearched question costs the GM, the reason for XII-08a |
| 1613-1620 | the project's goal behind the knob, the reason for XII-09a |
| 1651-1656 | the marsh margin, the reason for XII-10a |
| 1669-1671 | the record-the-why rules of the root `CLAUDE.md`, named and not stated here; the doctrine holds them |
| 1685-1691, 1723-1726, 1733-1736 | examples, and why the record is kept now |
| 1748-1750 | why the principle binds |
| 1755-1758, 1772-1773 | whom a source is named for, the reason for XII-15a and XII-16a |
| 1775-1777 | the 228 sources linked on 2026-08-28, and the test that went |
| 1787 | a stray `\g<0>`, left by an edit |
| 1814-1818 | why a source is read, and the ruling of 2026-08-27 that XII-18a superseded |
| 1853-1855 | the end of a sentence begun at line 1818, cut apart by an insertion: how much rigor the project wants |
| 2267-2269 | feature 417's inventory of the Python engine |
| 2273-2275 | a target that went, and that no guard holds the principle |
