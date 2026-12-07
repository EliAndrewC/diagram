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
- [ ] T12 the tier review of batch lane-284: finding f360 (edge, on 1db6bc82fd, 454 T10; carried, not fixed in place, 468 T165) - Item 2 of s7-write.md lists only the nine glossary files that C6's STILL OWED line and arbiter line 27 name. The task line asks S7 to settle "the new glossary wordings ... read by no check", and that set is bigger. `29900-bottomry.json` was written in a26a292928, the same C6 commit as Koxinga and the Cheng variants that item 2 does list. It makes an unchecked factual claim ("the money advanced to junk traders at Canton about 1850"). `29820-Ming-Zheng.json` was reworded by C5's hand fix af9aa22c05 and has not been read since, because record-format cannot open a term file. Fix: add both files to item 2's list, so they go to the handoff and to C7's record-format `EXTRA=`. Also have S7 build the list from `git log` of `l7r/diagram/interactive/assets/glossary/` over the 454 C5/C6 commits, not from the arbiter's examples alone.
      research: rendering
- [ ] T13 research verbatim: quote-verbatim's live fetch (rust/gate/crates/research/src/verbatim/fetch.rs:542) still marks a Word .doc NOT-CHECKED 'the page would not decode in any charset tried' - decode it with catdoc as the archive now does (454 T11, b28b366fd1) or read the archived text.txt; and strip Word EQ field codes (furigana, e.g. EQ \o\ad(\s\up 7(ふたなり),二形)) from the extracted text to their base characters, so a quote spanning one matches verbatim (Yurihama 5294.doc, 0357 fn-3)
      research: rendering
- [ ] T14 the tier review of batch lane-285: finding f361 (edge, on b28b366fd1, 454 T11; carried, not fixed in place, 468 T165) - T11 asks that the Word .doc capture (cb/cb820aa46b30, 5294.doc) get its text.txt "so the next bundle carries it". The commit only teaches future captures to extract the text. Its Decisions push the recapture of that capture to a hand `make archive URL=https://www.yurihama.jp/uploaded/attachment/5294.doc KEY=yurihama-tanbaya-sengokubune` "after landing", and nothing tracks that step: it is not in 454's tasks.md, and T13 assumes an archived text.txt exists. Today /diagram/.specify/source-archive/cb/cb820aa46b30/20261207T100047Z/ holds only capture.json and served.doc. The recapture itself would work, because `manifest::archive_url` fetches again and writes a new timestamped capture and manifest row. Fix: record that recapture as a step 454 tracks (a task line, or S7's handoff item 1), to run once b28b366fd1 lands and before the next C6 bundle is built. T11 counts as done only when cb820aa46b30's newest capture holds text.txt.
      research: rendering
- [ ] T15 research: make translation-owed Q=0358 leaves out a pair whose translation changed while its original stayed the same (liu-jin-shanghai-shachuan-2 #1, C7 round 4; feature 292 owes a check when either changes) - list it (454 found row 10)
      research: rendering
- [ ] T16 research: make check-bundle EXTRA= splits paths on spaces (Makefile's --extra $$EXTRA unquoted) so glossary files like '29470-Zheng regime.json' cannot be passed, and a failed build leaves a half-built bundle the next build refuses - quote it and clean up (454 found row 11)
      research: rendering
- [ ] T17 research: make archive URL= on the Ng 1980 thesis scan (bitstream 97162d98, a large PDF curl fetches) times out at 60 s and writes research/archive/9c/9ce466039896.json outcome unreachable with no bytes, yet the hook says a copy is archived and make record CHECK=1 passes - fetch large PDFs past the timeout, never report unreachable as archived, and archive that scan (454 T06 waits on it; found row 12)
      research: rendering
- [ ] T18 research: a translation-check gloss unit's fingerprint omits the glosses' own words - translation.rs fingerprint() reads the note keyed "a term's gloss", which no note has, plus the page's blocks, so a gloss changed in a notes file (page unchanged) keeps an answered fingerprint and record-owed owes no translation-check:<q>#gloss for it (rust/gate/crates/owed/src/record/translation.rs, found by 454 T15)
      research: rendering
- [ ] T19 454 T17's two new settings cite no process decision, so make quick's check-process-idents refuses batch lane-292 (attempt 1, ask:lane-292-record-gate): rust/gate/crates/archive/src/client.rs:25 WHOLE (Duration::from_secs(1_800)) and rust/gate/crates/archive/src/store.rs:19 POST_BUFFER (512 << 20) - tag each PROCESS: <IDENT>, GUESS or NONE
      research: rendering
- [ ] T20 the C8 brief: a page session answering the translation-check units 454 T15's fixed make translation-owed newly owes (the record gate of batch lane-292 names 4, first 0018#wuhurec-wanchun-5; T15's report names 0018#wuhurec-wanchun-5, 0093#netease-pingyao-yamen, 0357#canpan-bezaisen-booklet-4, 0357#kibe-1999-hagi-kaimai-unchin-5, 0358#matsuura-2010-qing-junk-shipping-3) at develop's content, as C7's brief (briefs/c7-check.md) is shaped, with a c8-checks.md stub; the ruling ask:lane-292-record-gate
      research: rendering
- [ ] GM review (make gm-reviewed F=454) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
