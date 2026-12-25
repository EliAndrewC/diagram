# Implementation Plan: [what the feature does, in one line]

<!--
  Size: about 2 KB, and 0.7 KB for each decision (GUESS, S1585). A DECISION stands here only where two tasks or more rest on it, or
  where it fixes what a requirement leaves open. How one task does its work is that task's own plan section, written by its builder
  with the code open (`make decide`), and is not written here first. A heading with nothing to say is left out, but not Rules Check.
-->

**Spec**: [spec.md](spec.md) | **Date**: [DATE]

## Summary

[The approach, in a few sentences.]

**Single-artifact target** (REQUIRED for any generator change; `docs/guidance/engine/loop.md`, "A generator feature"): [the ONE named
artifact this is proven on before any sweep, with its rebuild time; one for each VALUE of a knob the feature adds. Iterate on it alone
(`make map MAP=<map>`), and widen only once it is clean (`make cohort` for a hamlet cohort, `make rust-test CRATE=rust/mode_a` for the
pool sheets). The work on that artifact and the work across the pool are two tasks, each with its own verification.]

## Performance bookends (REQUIRED for any diagram-generator change; `docs/process/performance-checklist.md`)

A change made for speed may move maps - ALWAYS (the GM, 2026-10-18: *"anytime we are trying to make things faster, it's
always okay for maps to change, so long as the changes don't violate our research findings"*). It is held to the rules and the research
claims, never to identical output; so is any port (`docs/process/feature-work/part-2.md`).

| | counted work | notes |
|---|---|---|
| before | `make work-budget` (a stage of the building and compound maps: `make budget-sheets`) | taken on UNMODIFIED code, before the first edit |
| after | the same command | taken before the push |

A stage's counted operations rising past its budget is diagnosed here, with the number: fixed, or accepted with a reason. A timing is
evidence, never a gate.

## Rules Check

Three gates, what no tool can judge, each marked PASS, N/A (one line why) or DEFERRED (the GM's approval, before the tasks are filed).
The project's other rules are asked where their work is done.

- **The historical grounding bookends (NON-NEGOTIABLE)** (`docs/guidance/research/research-doctrine/part-1.md`,
  "The historical grounding bookends"): does the feature change what a generator ASSERTS ABOUT THE WORLD? If yes, the plan commits to BOTH:
  - **Opening (in `research.md`, before any code)**: for each element added or changed, the historical reality (China-first, Japan
    corroborating) in checkable detail, whether the design matches it, and WHAT DETERMINES the element in reality (topography /
    season / tenure / economy). A design that does not match is changed or dropped HERE, and a rejected one is recorded too.
  - **Closing (before "done")**: the RENDERED ARTIFACT re-examined - the PNG, not the code or the intent - element by element against
    those findings. A map can pass every check and still depict something that never existed.

- **The GM's setting** (`CLAUDE.md`, its opening and "House style"): the plan names the GM's notes it draws on (`make canon
  TERMS="<a>|<b>"` searches them) and invents no setting detail against them. A new name is not one used in them or in a campaign.

- **Placed right, never repaired** (`docs/process/MAP_RULE_KEPT_BY_ITS_PLACER/`): does the feature place, move or remove anything on a
  map? If yes, the plan MUST name, for each rule the placement keeps, the ONE predicate its placer asks of every candidate before
  placing - and MUST NOT add a pass that moves, cuts, thins or drops what was placed, a finished-map check inside the generator's run,
  or a second copy of a rule. Where no candidate is admitted, the plan gives more room; it never relaxes the rule or refuses the map.
  The other questions of map work are in `docs/process/map-work-checklist.md`.

## Decisions

### D1 [the decision, in a line] (T01, T02; FR-001)

[What is chosen, and why. What was turned down, one line each. Each exception named, with its bound.]

## Tasks

| task | requirements | what will be seen when it is done | after |
|---|---|---|---|
| T01 [title] | FR-001, FR-002 | [the visible result] | - |
