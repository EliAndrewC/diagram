# Inventory, unit b: constitution Principles X and XVIII and the Technical Standards

Load this file when: you need the ruling on a rule of those three sections (feature 496 T02; plan D1; spec FR-001).

**What was read**: `.specify/memory/constitution.md` at tree commit `175fe46301` (its own last commit `5d9037d897`, 2026-12-08, the
one unit a read), lines 1173-1460, 2188-2223 and 2276-2327. Line numbers below are that file's. Nothing is deleted or moved by this
file.

## Parts

- [principle-x.md](b-code-and-guards/principle-x.md): Principle X, "Code Discipline", rows X-01 to X-15
- [guards-and-standards.md](b-code-and-guards/guards-and-standards.md): Principle XVIII, rows XVIII-01 to XVIII-07, and the Technical
  Standards, rows TS-01 to TS-12

## How a rule was ruled

By unit a's rules ([its head file](a-verify-and-workflow.md), "How a rule was ruled"), with the same limit: "no owner found" and "no
check found" rest on searches of `docs/`, `scripts/`, `rust/`, `.claude/` and the `Makefile` on 2026-12-18, not on a reading of every
process decision. Two things it did not meet:

- A guard suite or a check names what it enforces in code, so some `enforced` rows quote the code and no decision. X-12a is one that
  has no live decision at all.
- A clause that says it binds the Python alone (X-07, X-08) is ruled as written. Whether its thought is wanted of the Rust is a new
  rule, not this inventory's to make; the row says so for T08.

## Counts

| section | rows | enforced | wanted | dropped |
|---|---|---|---|---|
| Principle X | 45 | 13 | 27 | 5 |
| Principle XVIII | 10 | 3 | 7 | 0 |
| Technical Standards | 14 | 2 | 8 | 4 |

Dropped on judgment, not on a RETIRED mark: X-04d, X-05c, X-07, X-08, X-12c, TS-01, TS-03, TS-04 and TS-07. These are for T08 to rule on.

## Where this unit's home differs from unit a's

- **The rules of how code is written** (X-01b, X-05d, X-05e, X-09 to X-12, X-14) have no document. This unit names a new one,
  `docs/guidance/engine/rust-code.md`. Unit a names `docs/guidance/engine/rust-tooling.md` for **VI-06** (saved fixtures, X-05d here)
  and DW-24 (no list of tests). That file is an inventory of what each Python check became, and at 19,704 bytes it is 296 short of the
  20,000-byte bar (`wc -c`, 2026-12-18), so it cannot take them.
- **DW-10** (test first, X-04a here): unit a names `l7r/diagram/CLAUDE.md`. This unit names `scripts/container/builder/common.md`,
  which every builder reads before any work, where the other is attached only under the engine's folders. The other is also at 18,247
  bytes, and unit a sends DW-11, DW-12, DW-30, DW-31 and DW-32b there too.
- VI-05 and X-05a are one rule, and both units rule it enforced by the same decision.

T09, 2026-12-19, took this unit's home for VI-06, DW-24 and DW-10, for the reasons above; unit a's three rows say where they stand.

## The Technical Standards' repeats

| lines | the row that rules it |
|---|---|
| 2291-2292 (lint, function cap, exceptions) | X-01a, X-12a, X-12b |
| 2293 (format) | X-01b, X-02 |
| 2294-2295 (testing under make; 100% of a crate's lines) | VI-04, X-05a |
| 2296-2297 (dependencies) | X-06a to X-06c |
| 2309-2311 (fixtures) | X-05d |
| 2312-2313 (test names, variant inputs) | X-09, X-10 |
| 2324 (secrets gitignored) | X-06d |

## Headings and clauses that hold no rule

| lines | what it is |
|---|---|
| 1173, 2188, 2276 | the three section headings |
| 1175-1182 | Principle X's opening: what code it binds, and that one broken rule refuses "done", which is VI-01 |
| 1187-1190, 1193-1194, 1201-1204 | which tool did each check before the Rust |
| 1230-1231, 1233-1240 | the measured surface that had to be opted into, the reason for X-05b |
| 1268-1269 | the Python's lockfile, gone |
| 1287-1288 | the Python's form of X-10 |
| 1292-1294 | why the root is never a literal, the reason for X-11 |
| 1296-1299 | the first function cap, past 1,000 statements, replaced by X-12a |
| 1307-1309, 1348-1351, 1355-1359 | growth, the reason a size is checked and not felt (X-12a, X-13a) |
| 1317-1319, 1323-1327 | the Python's function check, gone |
| 1328-1331, 1370-1374, 1401-1406, 1452-1460 | the case behind each of clauses 12 to 15 |
| 2193-2201 | why both halves of Principle XVIII are asked, but for the rule in 2195-2197 (XVIII-03) |
| 2208-2210 | the seven false firings of feature 127, the reason for XVIII-04 |
| 2278, 2290, 2299, 2315, 2323 | the labels of the Technical Standards' lists |
| 2284-2287 | what Python tooling went, and when |
