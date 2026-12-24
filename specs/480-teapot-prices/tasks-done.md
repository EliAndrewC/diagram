# 480-teapot-prices - the ticked tasks, archived by `make tick` (feature 449 T142; the open ones are in tasks.md)

- [x] T01 [kind: docs/map] S1+C1: teapots, plain to fine (D1; FR-001, FR-002, FR-005, FR-006, FR-007)
      research: physical
      - [x] research pass  - [x] source-reader confirmed  - [x] quote-check confirmed  - [x] source-applicability confirmed  - [x] recorded and cited
      verify: DONE. 0359 written and checked 2026-12-07 to 2026-12-13 (95465de927, 6fd1a19d2d, 988018dd67; briefs/c1-checks.md, c2-checks.md): source-reader, quote-check, source-applicability answered; no unit of 0359 owed 2026-12-24
- [x] T02 [kind: docs/map] The implementation check, the reply on #25 and the report (D2; FR-001, FR-003, FR-004)
      research: rendering
      verify: DONE. the reply is on diagram#25: issuecomment-7720050528, 2026-12-15; make impl-check F=480 reports nothing missing, 2026-12-24
- [x] T03 write the settle briefs s2-write.md and c2-check.md (+ c2-checks.md stub) for one page-session queue in /diagram/.worktrees/pages, in the shape of s1-write.md and c1-check.md: S2 settles C1's STILL OWED (briefs/c1-checks.md line 7: round 3 with the round arbiter first on round 2's own edits - record-format 0359, translation-check 0359 handa and oishi, source-reader 0359#oishi-1966-tenpo13-bukka-kakiage-2; oishi-2's translation 'the people's response' for 諸民 against the caste rule; 'fire-colored' (火色) undefined; the 0273/Takabe date question), C2 checks what S2 moved
      research: rendering
      verify: DONE. landed in batch 477:T91+477:T97+477:T96+477:T100+477:T98+477:T101+477:T103+477:T105+477:T95+477:T107+477:T108+477:T102+477:T104+477:T110+477:T112+477:T118+477:T115+477:T114+477:T116+477:T117+477:T113+477:T120+477:T119+477:T123+477:T125+480:T03+454:T08+454:T09+479:T38+479:T36+481:T01+481:T11+481:T04+481:T02: 480 T03: the settle briefs s2-write.md and c2-check.md (+ c2-checks.md stub) for one page-session queue in the pages tree - landed by the lane, batch lane-281
- [x] T04 [kind: docs/map] 0359: gloss 'fire-colored' (火色, hiiro) inline in the Takashimaya, Mikiya and Hiroseya blocks - raised by record-format rounds 1 and 3, filed as a row by the round arbiter's batch ruling on q:0359 (2026-12-07)
      research: rendering
      verify: DONE. 0359 glosses fire-colored (hiiro) at the Takashimaya, Mikiya and Hiroseya bills, on staging as 95296f5692; quote-check and record-format clean 2026-12-24
- [x] T05 [kind: docs/map] 0359: reconsider 'the people's response' for 諸民 in oishi-1966-tenpo13-bukka-kakiage-2 #5 (the house style keeps 'people' for samurai; 諸民 is the commoners at large) - a style point record-format passed on; translation-check found #5 faithful; filed as a row by the round arbiter's batch ruling on q:0359
      research: rendering
      verify: DONE. 0359's note reads the commoners' response for 諸民 on staging already; nothing left to edit
- [x] T06 [kind: docs/map] 0359 Yixing section: Zhang Dai's price line says 'a pot ... fetched five or six gold, so that the clay or pewter and its price weighed the same' - pewter arrives unannounced; record-format's EDIT: 'a clay pot or a pewter ewer, just off the maker's hands, fetched five or six "gold"' (Zhang prices 'one pot or one ewer'); filed as a row, not applied, since applying re-owes every check (477 T123) and lane-280 waits
      research: rendering
      verify: DONE. 0359 gives Zhang Dai's price for a clay pot or a pewter ewer, on staging as 95296f5692; quote-check SUPPORTS
- [x] T07 [kind: docs/map] 0359 leftovers from the round arbiter's accept of quote-check round 3 (2026-12-13): King's 1909 needs a quoted place or the year dropped; Takabe p. 161's circle character recorded unverified until a text layer is read; Oishi 2#5's fullwidth comma confirmed against the p. 70 text layer
      research: rendering
      verify: DONE. reached develop 9aadcc80b6 by the correctness tier's promotion (check-2618), its checks green - ticked there (477 T198, the GM 2026-12-08)
- [x] T08 [kind: local/tooling] the pages tree's 480 S2/C2 commits (d5e60e689a and four before it) never reach staging: make file-staged refuses them on md-size - the pages tree is 6 days behind develop and its S2 appended download entry 338 (Otsukawa's 諸品直段書上帳) to research/to-download.md, which develop rolled into research/to-download/part-NNN.md (477 T202) and which now reads 402,335 bytes: sync the pages tree onto develop, carry entry 338 into the list's last part, and file the five commits so 480 T02 (the implementation check and the reply on #25) can run
      research: rendering
      verify: DONE. reached develop 988018dd67 by the correctness tier's promotion (check-2592), its checks green - ticked there (477 T198, the GM 2026-12-08)
- [x] T10 [kind: docs/map] apply the two check EDITs owed on 0359 (lane-470's record gate): quote-check (bundle /tmp/l7r-check/q-0359-quote-check, 2 VERBATIM 2 SUPPORTS) - in 'What did a teapot cost after 1868?' replace 'The soil scientist F. H. King (' with 'F. H. King (' (no quoted source gives his profession); source-reader (bundle /tmp/l7r-check/key-oishi-1966-tenpo13-bukka-kakiage-whole, 5 READ) - replace 'and goods sold in silver were not to be surveyed;' with 'and goods sold in silver did not need to be surveyed;' (不及 is an exemption, not a ban); then make record-checked CHECK=quote-check and CHECK=source-reader with those results
      research: rendering
      verify: DONE. reached develop 2f485cb0d7 by the correctness tier's promotion (check-2639), its checks green - ticked there (477 T198, the GM 2026-12-08)
