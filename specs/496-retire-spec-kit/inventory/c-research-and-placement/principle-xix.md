# Principle XIX, "Placed Right, Never Repaired": the rows

Load this file when: you need the ruling on a rule of constitution Principle XIX. How a rule was ruled, and the clauses holding none:
[the unit's head file](../c-research-and-placement.md).

| id | lines | the rule | ruling | ground, or home |
|---|---|---|---|---|
| XIX-01 | 2256, 2260-2261 | every rule a map keeps is one predicate; a rule coded in two places is a defect | wanted | Home: `docs/guidance/engine/gate.md`, "One predicate per rule, in the engine"; stands there, told of the Python. No check found. T10, 2026-12-19: stands in `placement/part-3.md`, "PLACED RIGHT, NEVER REPAIRED", and `gate.md`. |
| XIX-02 | 2256-2257 | the placer that could break the rule asks it of each candidate before placing it, and places only what it admits | wanted | Home: `docs/guidance/engine/placement.md` (its part 3 has room: 4,437 bytes), which lacks it. `gate.md` says where a rule goes, not when it is asked. T10, 2026-12-19: stands in `placement/part-3.md`, the same. |
| XIX-03 | 2257-2258 | nothing is placed and then moved, cut, thinned or dropped to make it lawful | wanted | Home: the same, which says the opposite: part 3's "A REPAIR PASS MUST RUN AFTER THE THINGS IT REPAIRS" gives repair a lawful place, and `gate.md`'s "The settle" describes one that "repairs until every lane-law predicate passes". Both tell of the deleted Python engine; T10 reconciles them. T10, 2026-12-19: stands in `placement/part-3.md`, the same; its repair rule and `gate.md`'s "The settle" corrected. |
| XIX-04a | 2258 | a check of the finished map calls the placer's own predicate | wanted | Home: `gate.md`; stands there in part, with XIX-01. The index `l7r/diagram/CLAUDE.md` says "placement and its test import the same predicate". T10, 2026-12-19: stands in both, as XIX-01. |
| XIX-04b | 2258-2259 | that check runs in the cohort and the tests alone, never inside the generator's run | wanted | Home: `gate.md`, which says where the check runs today and not that it may run nowhere else. `rust/phases/src/driver/check.rs` is called by the cohort, the seeds, `spec_check.rs` and tests; nothing holds it there. T10, 2026-12-19: stands in both, as XIX-01; `gate.md` names every caller. |
| XIX-05 | 2259 | its firing is an engine defect | wanted | Home: `gate.md`; stands there ("reports a defect in the code that placed the feature"). T10, 2026-12-19: stands in both, as XIX-01. |
| XIX-06a | 2259-2260 | where no candidate is admitted, the answer is more room (GM 2026-10-12) | wanted | Home: the doctrine's part 4 (`docs/guidance/research/research-doctrine/part-4.md`), "Room before packing"; stands there, his words in `docs/gm-rulings/part-3.md`. T10, 2026-12-19: stands in the home named, and `placement/part-3.md`. |
| XIX-06b | 2260 | never a relaxed rule, a dropped feature or a refused map | wanted | Home: the same, which lacks it. T10, 2026-12-19: stands in the home named, and `placement/part-3.md`. |
| XIX-07a | 2271 | every plan's Constitution Check asks the principle | dropped | the Constitution Check goes with the constitution (plan D5). What it asks is XIX-01 to XIX-06. T08, 2026-12-19: stays dropped, on this ground. |
| XIX-07b | 2271-2272 | code a deletion leaves with no caller is refused | enforced | `scripts/gates/static-run.sh`: its `rust lint` step runs clippy with `-D warnings`, so `dead_code` is red, and its `rust dead` step names each `pub fn` nothing calls (`rust/gate/crates/rustc/src/rustc.rs`) |

## The words these rows quote

**XIX-01 to XIX-06**, the GM 2026-10-24 and 2026-10-25 (lines 2263-2264), which stand in `specs/417-all-seeds-pass/research.md`, R4:

> a general rule that 'place then check' is not something we want **anywhere** in the codebase

> I also approve the new principle for the constitution.

The principle's own text is what he approved, so T10 carries lines 2256-2261 whole, not a summary of them.
