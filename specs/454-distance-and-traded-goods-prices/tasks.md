# Tasks - feature 454, what distance did to the price of traded goods

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

The question tasks are `research: physical` with their five boxes; the rest are `research: rendering`.

## Occasions

- none: no map, sheet, glyph or placement changes

## Tasks

- [ ] T03 S3+C3: what a trader kept (D3; FR-001, FR-002, FR-005, FR-006, FR-007)
      research: physical
      - [ ] research pass
      - [ ] source-reader confirmed
      - [ ] recorded and cited
      - [ ] quote-check confirmed
      - [ ] source-applicability confirmed
      verify: `make record-owed` names no unit of the new questions; `make record CHECK=1` passes
- [ ] T04 S4+C4: sea freight (D4; FR-001, FR-002, FR-005, FR-006, FR-007)
      research: physical
      - [ ] research pass
      - [ ] source-reader confirmed
      - [ ] recorded and cited
      - [ ] quote-check confirmed
      - [ ] source-applicability confirmed
      verify: `make record-owed` names no unit of the new questions or of 0280; `make record CHECK=1` passes
- [ ] T05 S5+C5: coastal ships (D5; FR-001, FR-002, FR-005, FR-006, FR-007)
      research: physical
      - [ ] research pass
      - [ ] source-reader confirmed
      - [ ] recorded and cited
      - [ ] quote-check confirmed
      - [ ] source-applicability confirmed
      verify: `make record-owed` names no unit of the new questions; `make record CHECK=1` passes
- [ ] T06 The implementation check, the reply on #24 and the report (D6; FR-001, FR-003, FR-004, FR-008)
      research: rendering
      verify: `make impl-check F=454` reports nothing missing; the reply is on diagram#24
- [ ] T07 [blocking] [bugfix] house-style red keeps lane-266 red (round arbiter ask:lane-479-T33): specs/454-distance-and-traded-goods-prices/briefs/c3-checks.md lines 5 and 7 write the British spelling the C3 brief reports (Ng 1980's quoted word); name it without writing it (line 5: Ng's British spelling restored; line 7: the British -re ending rewritten to -er in Ng 1980's quoted sentence)
      research: rendering
- [ ] GM review (make gm-reviewed F=454) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
