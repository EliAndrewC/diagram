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
- [ ] T11 archive: a Word .doc capture gets no text.txt - rust/gate/crates/research/src/verbatim/fetch.rs:542 'the page would not decode in any charset tried' (archive cb/cb820aa46b30, served.doc, yurihama-tanbaya-sengokubune, 0357 fn-3), so C6's source-reader round 5 read a scratch catdoc extraction it could not tie to the sha256; decode a .doc at archive time (catdoc is in the container) and write its text.txt, so the next bundle carries it (arbiter rows 29 and 30, item 3; S7 item 1 bridges with EXTRA=)
      research: rendering
- [ ] GM review (make gm-reviewed F=454) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
