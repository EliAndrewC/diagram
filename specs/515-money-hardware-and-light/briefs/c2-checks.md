# 515, session C2: the checks on queue b's nine questions

Questions: 0490, 0491, 0501, 0506, 0519, 0520, 0524, 0525, 0528, and their 49 registry entries.

## Round 1 (done, recorded, applied; commit 3c28cbdf7e)

- intro-check: 9 questions - 8 NO-INTRO-NEEDED, 1 INTRO-OK (0524), 0 to fix.
- translation-check: 0490 109 pairs (5 LOOSE); 0491 53 (4 LOOSE); 0501 22 (all FAITHFUL); 0506 44 (4 LOOSE); 0519 72 (1 WRONG); 0520 59 (6 LOOSE, 1 WRONG, 1 CANNOT-TELL); 0525 22 (1 LOOSE, 1 WRONG); 0528 63 (12 LOOSE). Every WRONG corrected.
- record-format, VOCABULARY findings (0 SESSION NOTE, 0 HISTORY): 0490 5, 0491 5, 0501 9, 0506 6, 0519 7, 0520 5, 0524 4, 0525 5, 0528 8.
- source-applicability: 49 keys, 0 NOT-APPLICABLE, 1 APPLICABLE, 48 WITH-LIMITS; a limit was missing in 22 entries and overstated in 1, and 10 tags were wrong.
- quote-check, SUPPORTS/PARTIAL (0 DOES-NOT-SUPPORT): 0490 28/16, 0491 21/8, 0501 6/5, 0506 12/7, 0519 13/7, 0520 18/13, 0524 2/3, 0525 6/5, 0528 31/9.
- Edits: 232 blocks, 0 refused, 1 skipped (quote-check's wording of 0528's wage-1290s; translation-check's stands). The findings with no edit were fixed by hand. `make record`, `CHECK=1`, `make glossary`, `question-sizes` (0 over) and `money-candidates CHECK=1` (0 owed) all passed.

## Round 2 (done, recorded, applied; commit 57be35def4)

- quote-check, the changed notes only, SUPPORTS/PARTIAL (0 DOES-NOT-SUPPORT): 0490 9/3, 0491 2/0, 0501 1/0, 0506 9/0, 0519 3/4, 0520 8/5, 0525 4/1, 0528 16/0.
- translation-check: 0490 45 pairs (2 LOOSE); 0491 27 (1 LOOSE, 1 CANNOT-TELL: a stored original cut short, mended); 0501 16, 0525 17, 0528 9 (all FAITHFUL); 0506 31 (1 LOOSE); 0519 42 (1 LOOSE); 0520 53 (2 LOOSE, 1 WRONG, corrected).
- record-format, VOCABULARY findings (0 SESSION NOTE, 0 HISTORY): 0491 2 and 1 FORMAT, 0506 1, 0519 2, 0520 3, 0524 2, 0525 1, 0528 1; 0490 and 0501 none.
- source-applicability: 11 keys, all WITH-LIMITS; 2 lacked a limit, 2 had a detail wrong, all applied.
- source-reader: NOT RUN. Refused at the round cap for 0490, 0519 and 0520, and as not owed on the bundle for 0501 and 0506.
- Edits: 46 blocks, 43 applied, 0 refused, 3 skipped (two rival wordings of one sentence, one collision) and merged by hand. `make glossary`, `make record`, `CHECK=1`, `question-sizes` (0 over) and `money-candidates CHECK=1` (0 owed) all passed. New glossary terms 38260 to 38300.

## Closed on the round arbiter's ruling

ask:515-c2-third-round: ACCEPT, no third round. Every unit round 2's fixes moved is answered on it, and so is every source-reader unit of these pages. NO SOURCE-READER HAS READ THE LAST WORDS: round 2's quote-check read the passages (0491's eight by round 1's), and 0520's five database notes were matched by script to the records as served. The arbiter itself held against their sources the six passages, renderings or figures this session added by hand.

FOR THE MERGE: the lists in `qb-handoff.md`, `qb-handoff-2.md` and `qb-handoff-3.md` stand, none of them applied here. Since develop was merged (4ea1da9f7d) every entry they name stands in this tree, so nothing is waited on any longer: `chikkyo-yohitsu-ndl` (44450), `edo-gaol-accounts-ndl` (45300), `suo-fudoki-ndl-2560879` and `-2560865` (46610, 46350), `watanabe-onomatsu-ndl-980789` (46310), `kinsei-chiho-keizai-9-ndl-1171252` (46370), `waga-ie-waga-han-ndl` (44550), and feature 507's re-papering question (0518). Their figures for 0491, 0519, 0520 and 0525 are still to be WRITTEN, which is new claims and so a write session's work. The `Used for:` words are still to be added on `shoshiki-shirabe-16-ndl-2548856` (41620), `sakai-nesage-1842-ndl` (39590), `edo-bukka-1864-ndl-2578229` (41060), `wagaie-wagahan-ndl-950887` (41110) and `daqing-huidian-zeli-130` (33150); on `oishi-1966-tenpo13-bukka-kakiage` (33690), `shen-bang-wanshu-zaji` (40000) and `gao-shouxian-jiuqing-wuliao`, see first what stands. One scan, NDL 2587573, now has two keys here: `bukka-kakiage-ndl-2587573` (46760) and `bukka-kakiage-3-1842-ndl-2587573` (46820); keep one. C2 changed two shared glossary terms, `Kamakura period` and `white oil`, and added `yoseba`, which cites no source.
STILL OWED: archive searches KEY=515c-1 (0490, 0501, 0506, 0528), 515c-2 (0491, 0528), 515d-1 (0519, 0525), 515d-2 (0520), on launch.md's HOLD, every SILENT staying PROVISIONAL until they run; the figures and `Used for:` words above; `make page-check` for the new glossary terms 37940 to 38300. REFUSED HERE: the third rounds of quote-check, translation-check, record-format and source-reader on this queue's pages, closed on ask:515-c2-third-round.
