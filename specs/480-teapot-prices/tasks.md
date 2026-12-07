# Tasks - feature 480, what a teapot cost, plain to fine

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

The question task is `research: physical` with its five boxes; the rest are `research: rendering`.

## Occasions

- none: no map, sheet, glyph or placement changes

## Tasks

- [ ] T01 S1+C1: teapots, plain to fine (D1; FR-001, FR-002, FR-005, FR-006, FR-007)
      research: physical
      - [ ] research pass  - [ ] source-reader confirmed  - [ ] quote-check confirmed  - [ ] source-applicability confirmed  - [ ] recorded and cited
      verify: `make record-owed` names no unit of the new question; `make record CHECK=1` passes
- [ ] T02 The implementation check, the reply on #25 and the report (D2; FR-001, FR-003, FR-004)
      research: rendering
      verify: `make impl-check F=480` reports nothing missing; the reply is on diagram#25
- [ ] GM review (make gm-reviewed F=480) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
