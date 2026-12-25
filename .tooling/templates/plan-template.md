# Implementation Plan: [FEATURE]

**Branch**: `[###-feature-name]` | **Date**: [DATE] | **Spec**: [link]

**Input**: Feature specification from `/specs/open/features/[###-feature-name]/spec.md`

**Note**: `spec-amend` starts a feature's first plan from this template (`docs/process/feature-work/part-1.md`, "The route").

## Summary

[Extract from feature spec: primary requirement + technical approach from research]

## Technical Context

<!--
  ACTION REQUIRED: Replace the content in this section with the technical details
  for the project. The structure here is presented in advisory capacity to guide
  the iteration process.
-->

**Language/Version**: [e.g., Python 3.11, Swift 5.9, Rust 1.75 or NEEDS CLARIFICATION]

**Primary Dependencies**: [e.g., FastAPI, UIKit, LLVM or NEEDS CLARIFICATION]

**Storage**: [if applicable, e.g., PostgreSQL, CoreData, files or N/A]

**Testing**: [e.g., pytest, XCTest, cargo test or NEEDS CLARIFICATION]

**Target Platform**: [e.g., Linux server, iOS 15+, WASM or NEEDS CLARIFICATION]

**Project Type**: [e.g., library/cli/web-service/mobile-app/compiler/desktop-app or NEEDS CLARIFICATION]

**Performance Goals**: [domain-specific, e.g., 1000 req/s, 10k lines/sec, 60 fps or NEEDS CLARIFICATION]

**Constraints**: [domain-specific, e.g., <200ms p95, <100MB memory, offline-capable or NEEDS CLARIFICATION]

**Scale/Scope**: [domain-specific, e.g., 10k users, 1M LOC, 50 screens or NEEDS CLARIFICATION]

**Single-artifact target** (REQUIRED for any generator change; `docs/guidance/engine/loop.md`, "A generator feature"): [the ONE named
artifact this is proven on before any sweep - e.g. `pool/hamlets/inashiro.gen.py`. State its
rebuild time. Iterate on it alone (`make map MAP=<map>`) and widen to the pool only once it is clean (`make cohort` for a hamlet cohort,
`make rust-test CRATE=rust/mode_a` for the pool sheets). If the feature adds a knob, name one artifact per knob
VALUE.]

**Every step is two steps.** Each phase below must separate "working on the reference settlement"
from "working across the pool". The second is its own task with its own verification - if a phase
lists only the first, it is not finished being planned.

## Performance bookends (REQUIRED for any diagram-generator change; `docs/process/performance-checklist.md`)

A change made for speed may move maps - ALWAYS (the GM, 2026-10-18: *"anytime we are trying to make things faster, it's
always okay for maps to change, so long as the changes don't violate our research findings"*). Hold it to the rules and the
research claims (the cohort, the gate, impl-drift) rather than to identical output; an equivalence test is needed only where an
answer is kept on purpose. So may any port or change (`docs/process/feature-work/part-2.md`, the GM 2026-11-18): its outputs may differ so long as
everything works - its tests pass, it does its job for its callers, its research claims hold; a drawn output must pass its checks,
and a ported check must still do its job (its red fixtures still fail, the sheets it passed still pass), never matching bytes.

| | counted work | notes |
|---|---|---|
| before | `make work-budget` (a stage of the building and compound maps: `make budget-sheets`) | taken on UNMODIFIED code, before the first edit |
| after | the same command | taken before the push |

A stage's counted operations rising past its budget is diagnosed here, in writing, with the number - fixed, or accepted with a
reason (the work budget's rules, feature 443). A timing is recorded as evidence, never a gate (feature 427 T03).

## Rules Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

Three gates: what no tool can judge. The project's other rules hold for the plan all the same, each asked where its work is done:
by a tool, by the approach checklist in each task's plan section (`docs/process/approach-checklist.md`), or by the file for that
kind of work.

Each gate must be marked PASS, N/A (with one-line justification), or DEFERRED
(with a Complexity Tracking entry). DEFERRED gates require explicit GM
approval before the tasks are filed. Each gate names the file that holds its rule.

- **The historical grounding bookends (NON-NEGOTIABLE)** (`docs/guidance/research/research-doctrine/part-1.md`,
  "The historical grounding bookends"): does the feature
  change what a generator ASSERTS ABOUT THE WORLD (any settlement
  or compound change; any generator that draws or states how a place was
  farmed, built, or lived in)? If yes, the plan MUST commit to BOTH bookends:
  - **Opening (Phase 0, in `research.md`)**: for each element added or
    changed, state what the historical reality was (China-first, Japan
    corroborating) in checkable detail, state explicitly whether the proposed
    design matches it, and name WHAT DETERMINES the element in reality
    (topography / season / tenure / economy). A design that does not match is
    changed or dropped HERE, not implemented and revisited. Grounding that
    led to REJECTING a design MUST be recorded too.
  - **Closing (final phase, before "done")**: re-examine the RENDERED
    ARTIFACT (the PNG - not the code, not the intent) and confirm each element
    still matches the Phase 0 findings. This is separate from the automated
    gate: a check of the finished map proves internal consistency, never historical truth.
    A map can pass every check and still depict something that never existed.

- **The GM's setting** (`CLAUDE.md`, its opening and "House style"): the plan MUST cross-reference the
  GM's notes it draws on (`make canon TERMS="<a>|<b>"` searches them) and
  MUST NOT invent setting details that contradict them. A new
  name MUST NOT be one already used in them or in a campaign.

- **Placed right, never repaired** (`docs/process/MAP_RULE_KEPT_BY_ITS_PLACER/`): does the feature
  place, move or remove anything on a map? If yes, the plan MUST name, for
  each rule the placement keeps, the ONE predicate its placer asks of every
  candidate before placing - and MUST NOT add a pass that moves, cuts, thins
  or drops what was placed, a finished-map check inside the generator's run,
  or a second copy of a rule. Where no candidate is admitted, the plan gives
  more room; it never relaxes the rule or refuses the map. The other questions
  of map work are in `docs/process/map-work-checklist.md`.

Document each gate's status in a short bulleted Rules Check section
in the plan output before proceeding to Phase 0.

## Project Structure

### Documentation (this feature)

```text
specs/[###-feature]/
├── plan.md              # This file
├── research.md          # Phase 0 output
├── data-model.md        # Phase 1 output
├── quickstart.md        # Phase 1 output
├── contracts/           # Phase 1 output
└── tasks.md             # Phase 2 output (each task filed by `make task-add`)
```

### Source Code (repository root)
<!--
  ACTION REQUIRED: Replace the placeholder tree below with the concrete layout
  for this feature. Delete unused options and expand the chosen structure with
  real paths (e.g., apps/admin, packages/something). The delivered plan must
  not include Option labels.
-->

```text
# [REMOVE IF UNUSED] Option 1: Single project (DEFAULT)
src/
├── models/
├── services/
├── cli/
└── lib/

tests/
├── contract/
├── integration/
└── unit/

# [REMOVE IF UNUSED] Option 2: Web application (when "frontend" + "backend" detected)
backend/
├── src/
│   ├── models/
│   ├── services/
│   └── api/
└── tests/

frontend/
├── src/
│   ├── components/
│   ├── pages/
│   └── services/
└── tests/

# [REMOVE IF UNUSED] Option 3: Mobile + API (when "iOS/Android" detected)
api/
└── [same as backend above]

ios/ or android/
└── [platform-specific structure: feature modules, UI flows, platform tests]
```

**Structure Decision**: [Document the selected structure and reference the real
directories captured above]

## Complexity Tracking

> **Fill ONLY if the Rules Check has violations that must be justified**

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|-------------------------------------|
| [e.g., 4th project] | [current need] | [why 3 projects insufficient] |
| [e.g., Repository pattern] | [specific problem] | [why direct DB access insufficient] |
