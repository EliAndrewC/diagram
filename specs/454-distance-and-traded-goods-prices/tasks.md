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
- [ ] T10 write the settle briefs s7-write.md and c7-check.md (+ c7-checks.md stub) for one page-session queue in /diagram/.worktrees/pages, in the shape of s6-write.md and c6-check.md: S7 settles C6's STILL OWED (briefs/c6-checks.md last line: the Yurihama .doc decoded text.txt in its archive entry; the new glossary wordings Koxinga, Cheng variants and C5's Kanpo/Matsumae/yiyou read by no check; 0355 kudo 'the year's tax rice' wording; ng-1980-amoy-network-4 p. 213 note 30 gloss; liu-jin's Chongming gazetteer comment; Tao's 900 later revised to over 1,000) and the round arbiter's rows in specs/454-distance-and-traded-goods-prices/arbiter.jsonl for round:quote-check|q:0358@4 (the nine 0358 PARTIALs and the 'In Rokugan the koku' block), round:translation-check|q:0357@3 (the 丑２日 translation), round:source-reader|q:0357@3 (the homachi EDIT) and q:0358@3; C7 checks what S7 moved; then T06 (implementation-check.md, make impl-check F=454) is the coordinator's (owed #194)
      research: rendering
- [ ] T11 archive: a Word .doc capture gets no text.txt - rust/gate/crates/research/src/verbatim/fetch.rs:542 'the page would not decode in any charset tried' (archive cb/cb820aa46b30, served.doc, yurihama-tanbaya-sengokubune, 0357 fn-3), so C6's source-reader round 5 read a scratch catdoc extraction it could not tie to the sha256; decode a .doc at archive time (catdoc is in the container) and write its text.txt, so the next bundle carries it (arbiter rows 29 and 30, item 3; S7 item 1 bridges with EXTRA=)
      research: rendering
- [ ] GM review (make gm-reviewed F=454) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
