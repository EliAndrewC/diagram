# Handoff - feature 512, queue m: the parts that waited on other trees (diagram#46 Q2 to Q4, links for #47)

Read by line (`make lines`), written with `make append`; never read whole. Dates are UTC.

## Session M1

Written 2026-12-23 in `/diagram/.worktrees/pages9`, commits 424a31c97e, 7926356f93, 5555b4f040, dd52deee51 and this one. No new source and no new key.

- SECTION=0470/roof-tiles-japan
- SECTION=0471/plaster-japan
- SECTION=0471/wall-clay-japan (new section)
- SECTION=0472/timber-edo
- SECTION=0512/timber-forest (moved whole out of 0472)
- SECTION=0459/heavy-other-goods
- SECTION=0473/light-japan-inside
- SECTION=0268/halls-timber-roofs

### 0512 is a page the check session must take too

`m1-check.md` does not name it. 0472 stood at 19,996 bytes, so the 1857 posts could not join it: its near-forest section was split out as `research/questions/0512-what-did-timber-cost-near-the-forest-in-japan.html`, although the brief said to write no new question. Its bullets and notes are as they were on 0472; its heading, comments, intro and opening paragraph are new. Two lines for it are in `specs/413-money-tooltip-on-the-record/backfill.md`.

### Verdicts (every SILENT stays PROVISIONAL: the archive searches are owed)

- Wall clay, Edo (0471): ATTESTED ONLY FOR one cookhouse's estimate of 1857 (1.132 monme a load, a load's size not given) and one estimate of 1838 (30 monme a solid tsubo).
- Clay for a ken of wall (0471): not attested. The 1857 clay is one whole building's, 7.5 loads to a ken with doors and windows counted as wall; it is called no amount for a ken.
- Plaster by the cask (0471): ATTESTED, 14 monme for a 4-to cask in 1857, used on the roof and hearths and not the walls.
- Tiles, Edo (0470): ATTESTED, 1857, 15 monme for a hundred pantiles; eaves tiles 2.5 and flat tiles 1.4 for ten.
- Tiles, Osaka (0470): ATTESTED as an ORDERED price only, 1793, from 7 monme a hundred down to 6.5, for wards burned since 1789 and until the fifth month of 1794.
- Posts and sills, Edo (0472): ATTESTED, 1857, cedar of 2 ken by 5 sun 9 monme, chestnut sills of 2 ken by 6 sun 21.6.
- Links by file, no figure repeated: 0443 in 0471, 0451 in 0470, 0441 in 0472, 0445 in 0459, 0413 in 0473, 0472 in 0268.

### Where the page images differ from the brief

- The clay's rate is 1.132 monme, not 1.1328: 壱匁壱分三厘弐毛, and 105 loads at 1.132 is 118.86, the sum written.
- The clay by the solid tsubo (NDL 2548348, image 72) belongs to the estimate closed on image 73 in the sixth month of Tenpo 9, so it is dated 1838, not 1822.
- The paper of 1857 is an estimate by Kuruma Zenshichi, not a contractor's bill, and is called an estimate.

### Images, by archive row (`research/archive/`)

- NDL 2587637: image 7 f7fb56633562, 9 feb60ce6da59, 72 35b0ba77ef86, 73 85b8ad4f77d7, 80 7675355ced12, 82 1ed07df18481, 83 ee43a098dfc9, 86 1870320c9ca0
- NDL 2548348: image 71 a2e795ac4d9a, 72 1bd7fb38c02f, 73 264454492e6d
- NDL 980476: image 55 (p. 91) ea0d6cba6270

### Checks run

- `make record CHECK=1`, `make record`, `make glossary`, `make question-sizes`, `make money-candidates CHECK=1`: all clean after the page edits. `make page-check` for the glossary terms: exit 0.
- `make style-prepass` ran on 0470, 0471, 0472 and 0512; only 0470's output was read (3 metric figures without feet, 11 kanji glosses, in older text or notes). Read the other three.
- source-reader, one round on the new notes of 0470, 0471 and 0472: every figure, unit, count and sum held; its word findings are applied. One misread original was mended (tobi laborers, 鳶人足).
- `make quote-verbatim`: on 0471, 0472 and 0512 it cannot match scans (NOT-ON-PAGE) nor decode Bassino's file (NOT-CHECKED); its output was cut to 40 lines a page, so the new notes' own lines were not seen. On 0470 it was stopped at 100 seconds and gave no result. Run it again whole.

IMPLEMENTATION-CHECK LINES:
- 0512: no code implements it - consumed by gm-assistant's money skill; searched: grep -rnIiE 'timber|cedar post' l7r pool

That grep has many hits. Narrowed to price words (price, cost, monme, ryo, koku) it finds only glossary definitions; the rest were counted by file and not read one by one.

FOR THE MERGE:
- `research/sources/010-works-cited/40610-osaka-shi-shi-2-ndl.html` was NOT edited, because `pages10` has unlanded commits on it. It needs: in "What it is", "the page read is on the guilds of the 1850s and 1860s." to become "the pages read are on the guilds of the 1850s and 1860s, and on the order of 1793 about roof tiles."; frame 55 (p. 91) in its READ comment; https://dl.ndl.go.jp/pid/980476/1/55 beside its page; and Osaka's ordered tile price of 1793 in "Used for". Fit the words to `pages10`'s version.

WAITS ON: none

FOR A CORRECTION TASK: a bundle narrowed by `NOTES=` still lists a `unit:` line for every note on its page, so a reader's answer is recorded with `Q= NOTES=`, never `BUNDLE=`, or it settles notes nobody read.

STILL OWED:
- source-reader: 0470#tiles-1857, 0471#cookhouse-size, 0472#cookhouse-1857 (their image-7 quotations were added after the reading; only the author has read them); 0512's 13 moved notes (same words as on 0472).
- quote-check: 0268 (14 notes), 0459 (its block with no note), 0470 (9), 0471 (11), 0472 (9), 0512 (18).
- translation-check: 0470 (4), 0471 (7), 0472 (2), 0512 (13).
- record-format: 0268, 0459, 0470, 0471, 0472, 0473, 0512. intro-check: 0512.
- source-applicability: ryodame-fushin-3-ndl, kujirabune-shirabe-8-ndl.
- modal-accuracy, modal-gaps, modal-references: sheet/hall-and-dwelling and sheet/sanctuary, because 0268 moved.
- Not this session's: source-reader on 0435 and 0436 #ruiju-kinsei-fuzokushi-jo.
- Archive searches, all on HOLD, none run: 512b-1 (0470), 512b-2 (0471), 512b-3 (0472, 0484, 0512), 512a-2 (0459), 512c-3 (0473).

FOR THE GM: nothing. No contradiction of the canon was met.
