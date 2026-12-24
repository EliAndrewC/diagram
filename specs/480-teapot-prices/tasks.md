# Tasks - feature 480, what a teapot cost, plain to fine

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

The question task is `research: physical` with its five boxes; the rest are `research: rendering`.

## Occasions

- none: no map, sheet, glyph or placement changes

## Tasks

- [x] T01 [kind: docs/map] S1+C1: teapots, plain to fine (D1; FR-001, FR-002, FR-005, FR-006, FR-007)
      research: physical
      - [x] research pass  - [x] source-reader confirmed  - [x] quote-check confirmed  - [x] source-applicability confirmed  - [x] recorded and cited
      verify: DONE. 0359 written and checked 2026-12-07 to 2026-12-13 (95465de927, 6fd1a19d2d, 988018dd67; briefs/c1-checks.md, c2-checks.md): source-reader, quote-check, source-applicability answered; no unit of 0359 owed 2026-12-24
- [ ] T02 [kind: docs/map] The implementation check, the reply on #25 and the report (D2; FR-001, FR-003, FR-004)
      research: rendering
      verify: `make impl-check F=480` reports nothing missing; the reply is on diagram#25
- [ ] T09 [kind: mechanism/tooling] planhold (rust/guard/shared/src/checks/planhold.rs) wrote a stale hold's text into a tree re-dispatched to another task: 477 T468 r507's held plan section (66 lines, +5,612 bytes, 56-t468-to-t470.md to 21,923 bytes, past md-size) was written back into pool tree b2 after every Bash call of 480 T08's builder on 2026-12-13, though r507 was answered moot and b2 freed - its review agent never returned; a hold should die with its tree's release (observed 2026-12-13, method: git status and wc -c across the pool trees)
      research: rendering
- [ ] GM review (make gm-reviewed F=480) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
