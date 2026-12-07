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
- [ ] T12 the tier review of batch lane-284: finding f360 (edge, on 1db6bc82fd, 454 T10; carried, not fixed in place, 468 T165) - Item 2 of s7-write.md lists only the nine glossary files that C6's STILL OWED line and arbiter line 27 name. The task line asks S7 to settle "the new glossary wordings ... read by no check", and that set is bigger. `29900-bottomry.json` was written in a26a292928, the same C6 commit as Koxinga and the Cheng variants that item 2 does list. It makes an unchecked factual claim ("the money advanced to junk traders at Canton about 1850"). `29820-Ming-Zheng.json` was reworded by C5's hand fix af9aa22c05 and has not been read since, because record-format cannot open a term file. Fix: add both files to item 2's list, so they go to the handoff and to C7's record-format `EXTRA=`. Also have S7 build the list from `git log` of `l7r/diagram/interactive/assets/glossary/` over the 454 C5/C6 commits, not from the arbiter's examples alone.
      research: rendering
- [ ] T13 research verbatim: quote-verbatim's live fetch (rust/gate/crates/research/src/verbatim/fetch.rs:542) still marks a Word .doc NOT-CHECKED 'the page would not decode in any charset tried' - decode it with catdoc as the archive now does (454 T11, b28b366fd1) or read the archived text.txt; and strip Word EQ field codes (furigana, e.g. EQ \o\ad(\s\up 7(ふたなり),二形)) from the extracted text to their base characters, so a quote spanning one matches verbatim (Yurihama 5294.doc, 0357 fn-3)
      research: rendering
- [ ] GM review (make gm-reviewed F=454) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
