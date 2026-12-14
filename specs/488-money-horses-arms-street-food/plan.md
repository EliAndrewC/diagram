# Implementation Plan: money research - horses (diagram#29), swords and armor (diagram#30), street food and fruit sellers (diagram#31) (feature 488)

**Spec**: `spec.md` (FAITHFUL, round 2, 4135c5d180) | **Request**: `request.md` at 758d67c563 | **Date**: 2026-12-14

## Summary

A research-record feature answering three issues' eleven questions from three search passes, copied whole into `passes/` and cut at
their own headings into parts under the 20,000-byte bar; the parts of each, joined in order, are the pass byte for byte
(observed 2026-12-14, method: `cat` of the parts compared with `cmp` to the pass): `a-horses-1-farm-horses-japan.md`,
`-2-farm-horses-china-and-warhorses.md`, `-3-keep-working-life-and-leads.md` (#29); `b-arms-1-swords.md`, `-2-sword-work-and-armor.md`,
`-3-second-hand-and-leads.md` (#30); `c-street-food-1-stall-food-japan.md`, `-2-stall-food-china-and-stall-keepers.md`,
`-3-fruit-and-leads.md` (#31). Each pass's archive search was cut short (D1): a follow-up batch for each runs alone before its issue's
queue. One page-session queue for each issue in the pages tree (`/diagram/.worktrees/pages`), in the issues' order, each a write
session and a check-and-apply session, all three after 487's queues (D9); each issue's reply follows its own queue (FR-002). No code,
map or canon change.

## Technical Context

- **The passes are leads, not citations**: a write session reads every passage on its page before citing it (`make archive-find`, `make
  source-pages`). Their readings, verdicts and arithmetic are theirs, tested by the session: the laborer-days, the textbook 60 monme and
  4 kanmon to the ryo (which pass a says moved, most of all after 1859), 1842's 6,500 mon to the ryo, Aizu's 12.4 koku of soybeans a
  horse, Tsuyama's blade share, the 1840 invoice's shares, the mon a piece of sushi.
- **Read on the page image**: the passes read PDFs from WebFetch downloads by `pdftotext` (Kawamoto, Kubota, Dai 2024, the Kiyomaro
  caption), the Tsuyama register by NDL's OCR outside `make source-pages`, Oishi 1966 across facing pages of its images, and saved pages
  under `/tmp/l7r-pass/`, which do not last. A session reads each passage again from the archive or `make source-pages`, archives a
  download first (`make archive URL=<u> KEY=<k>`), and gives scans to the checks with `IMAGES=`.
- **The passes' sources of another kind**, each given as what it is: blogs citing primaries they quote but the pass did not see (the
  msystem blog; the review of Kanehira's book, read through web.archive.org; Kudo's reprinted article; note.com after a village
  history); a historian's estimate (Abele after Yagi; Kawato's uchigatana); a magazine quoting Morisada (nippon.com); Sesko's prices,
  undated and without a primary; Wikipedia on 甲冑師 relaying *Mimibukuro* and Muta; a forum relay (militaria.co.za); a comic novel
  (*Ukiyoburo*, as Ehara quotes it); modern conventions that are no observation (the BOJ teaching sheet's soba at 16 mon; note.com's
  *Edo no okanjo*); a museum's summary table whose items are not on its own transcription slides (Handa).
- **Figures outside the period** (the spec's edge case), given with their dates and no verdict: the 1597 campaign ration (#29 Q3); the
  ox of 1870 (Abele); the Sengoku tachi, uchigatana and gusoku and the Hojo craftsman's 50 mon (Kawato), outside #30, whose questions
  name no Sengoku fallback; Gamble's Peking of 1921 and Buck's survey of 1930. Late Sengoku stands only as #29 Q2's fallback.
- **The two Edo wages** (FR-008): 0250's Mitsui laborer (0.90-0.92 monme of the 1830s-1850s, about 96-100 mon at 1842's rate) and
  0275's Morisada tobi (300 mon, 1830s-1853) disagree threefold (pass c: observed 2026-12-14, method: its wage block read). Every question that sets an Edo price beside a laborer's day
  states both and picks neither, in all three queues.
- **The comparative rows** (FR-009): the medieval Lucca and Marseille horses and the Regency carriage horse are quoted as the ledger's
  rows where #29's canon is quoted, and never answer a Japanese or Chinese figure.
- **One question for each issue question** (FR-003): eleven new money questions. #31 Q3 is a new question, not written into 0272 (the
  plan's choice, for `spec-fidelity` to rule on): 0272 answers #5's "What did fruit cost?" (the Kanto villages' persimmon, yuzu and melon;
  the Qing court's purchase prices; Shengjing's tax credits; the Ming valuation; its prices apiece; read 2026-12-14 by its headings, answer and notes) and holds
  neither who sold fruit, nor a season, nor Peking's prices of 1821; it is named by file and left as it is. A question over
  20,000 bytes splits along Japan and China.
- **The write cap**: at most four questions and ten new registry keys a write session; `make reserve`'s eleventh key writes a
  continuation brief, and no finding is dropped for the cap. The new keys each pass names (observed 2026-12-14, method: the file names
  and text of `research/sources/010-works-cited/` grepped for each source's author, title word or URL; a GUESS where a source stands
  under another key):

| Queue | Session | Issue | Questions | New keys (GUESS) |
|---|---|---|---|---|
| 1 | S1, C1 (S1b, C1b) | #29 | 4 | 12: Kudo (komonjokan.net); the msystem blog; note.com's Tenmabayashi page; Kawamoto (Yamaguchi archives 51); Kubota 2016; the Kanehira review; Dai 2024; Huc's *Travels in Tartary*; 清史稿 卷141; kotobank 馬飼料; Yamamoto (Tokaido fares); Kanazawa 2022 |
| 2 | S2, C2, then S2b, C2b | #30; 0276 (D5) | 4; 0276 | 6: Sesko 2019 (markussesko.com); Sesko on nihonto.com; the Token Museum's Kiyomaro caption; ja.wikipedia 甲冑師; the militaria.co.za thread; the Gunma museum's 土岐家御貸具足 |
| 3 | S3, C3 | #31 | 3 | 6 or 7: the komonzyokai transcription of Morisada vol. 6; nippon.com g00940 and g00988; Ehara (Kikkoman *FOOD CULTURE* 19-20); Macgowan 1907; Chang Jianhua 2024 (The Paper); note.com's *Edo no okanjo* if cited |

  Held, by the same method: `abele-2018-kawata`, `michie-siberian-overland`, `rockhill-1891-land-of-the-lamas`, `mingshi-80-chafa`,
  `timkovski-1827-travels-vol2`, `oishi-1966-tenpo13-bukka-kakiage`, `kibi-gunsho-2-sakushuki`, `rinseishi-booklet-9-kashimo`,
  `kawato-2020-sengoku-weapons`, `daqing-huidian-zeli-130`, `daqing-huidian-zeli-122`, `tan-lun-memorials-07`,
  `zhifangdian-zhenjiang-arrows` (職方典 卷731), `gao-shouxian-jiuqing-wuliao`, `wubian-qianji-05`, `ehime-kenshi-joka-shokunin`,
  `shichiya-kotobank`, `takabe-2012-tokoname-ryutsu`, `handa-museum-otsukawa-1842-prices`, `nichimen-soba-shinagaki`,
  `kobayashi-2017-kahei-shi`, `tanigama-2014-edo-sumo`, `muraoka-edo-izakaya`, `boj-imes-edo-ichiryo`,
  `nippon-com-2020-botefuri-morisada`, `nerima-kushi-meisaicho`, `feng-erkang-2010-xiaoyezhu`. 487's sessions will have written keys
  488's passes also name (Morioka's register of 1849; 欽定軍器則例): each brief has its session read 487's handoff and the registry
  before reserving.

  #29's twelve pass ten, so S1's continuation S1b and its check C1b are expected, as 487 plans S2b (the plan's choice over splitting
  #29's questions between two sessions by design). Queue 2's S2b is 0276's correction (D5), a session of its own because S2 holds four
  questions (observed 2026-12-14, method: #30's questions counted in `request.md`).

## Performance bookends

N/A: no generator change.

## Constitution Check

- I-XI: N/A. XII: the question tasks are `research: physical` with their five boxes. XIII: `make record CHECK=1` stays green. XVI: built as
  the spec's FRs.

## Decisions

<!-- plan's decisions split into plan/ (477 T384): the oldest decisions that stood here are in the parts listed below, in order - read one by `make plan-section T=D<n>`, amend it in its part -->
- `plan/decisions-01-d1-to-d9.md`
<!-- the decisions' parts end here: a decision below it was added since the last split -->

## Task sections

### T01 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1; FR-006 (the leads not tried named).
3. **Where each comes from.** R: the passes' own notes of the cut-short searches (`passes/`); memguard's kill and its word, as the dispatch gives them.
4. **Do they describe the world here?** Yes.
5. **The order.** After 487's last queue lands and before queue 1 (D9): first how `l7r-embed` is launched and at what size, then KEY=488-horses and 488-horse-keep, one after the other, no other embed run beside them.
6. **The exits.** Green: the batches read and `passes/a-horses-4-archive-followup.md` committed. Where no launch smaller than the one memguard killed can be set, that recorded, the task set down and the GM asked. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** each KEY run until a batch adds no bearing source or none is left; the follow-up file lists each batch read and what bears.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task reads the archive the pass left unread.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T02 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D2, D3, D7, D8, D9; FR-001 to FR-009.
3. **Where each comes from.** The FRs above, from `request.md`.
4. **Do they describe the world here?** Yes.
5. **The order.** After T01, and after 487's last queue lands: queue 1 in the pages tree (`make page-session BRIEF="<s1-write.md> <c1-check.md>"`): S1 writes, then C1 checks and applies; S1b and C1b where the key cap sends them; before the reply on #29.
6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-002, SC-003: `make record-owed` names no unit of the four new questions; `make record CHECK=1` passes; no session over four questions or ten new keys; pass a's two wrong ledger rows recorded again (D3).
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T03 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D2, D8; FR-001, FR-002, FR-006.
3. **Where each comes from.** The FRs above, from `request.md`.
4. **Do they describe the world here?** Yes.
5. **The order.** After queue 1 lands.
6. **The exits.** Green: the reply posted on #29. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #29: every part and figure of Q1-Q4 with a fragment file, a verdict and what is still open; the setting's own horse prices named beside the history.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T04 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1; FR-006 (the leads not tried named).
3. **Where each comes from.** R: the passes' own notes of the cut-short searches (`passes/`); memguard's kill and its word, as the dispatch gives them.
4. **Do they describe the world here?** Yes.
5. **The order.** After queue 1 lands and before queue 2 (D9), on the launch T01 found: KEY=488-arms-work, then 488-arms-words, no other embed run beside them.
6. **The exits.** Green: the batches read and `passes/b-arms-4-archive-followup.md` committed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** each KEY run until a batch adds no bearing source or none is left; the follow-up file lists each batch read and what bears.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task reads the archive the pass left unread.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T05 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D4, D7, D8, D9; FR-001 to FR-008.
3. **Where each comes from.** The FRs above, from `request.md`.
4. **Do they describe the world here?** Yes.
5. **The order.** After T04: briefs s2-write.md and c2-check.md, in the shape of s1-write.md and c1-check.md, naming queue 1's and 487's new keys and T04's follow-up file; then queue 2 in the pages tree: S2, then C2; then T06's S2b and C2b.
6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-002, SC-003: `make record-owed` names no unit of the four new questions; `make record CHECK=1` passes; no session over four questions or ten new keys.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T06 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D5; FR-007, FR-008.
3. **Where each comes from.** The pass's flag (`passes/b-arms-1-swords.md`, S1) and 0276's own `wage-1665-absence` note; FR-008 from `request.md`.
4. **Do they describe the world here?** Yes.
5. **The order.** S2b in queue 2, after S2 has read the register's images, then C2b; briefs s2b-write.md and c2b-check.md written with T05's.
6. **The exits.** Green: landed, or 0276 left with the handoff's reason. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make record-owed` names no unit of 0276; S2b's handoff says what changed in 0276 or why nothing did; `make question-sizes` run on 0276 before and after (D5).
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** 0276's readers see the register's own day wages of 1665 beside its knife, where p. 125's image bears them; nothing else of 0276 moves.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T07 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D4, D5, D8; FR-001, FR-002, FR-006.
3. **Where each comes from.** The FRs above, from `request.md`.
4. **Do they describe the world here?** Yes.
5. **The order.** After queue 2 lands.
6. **The exits.** Green: the reply posted on #30. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #30: every part and figure of Q1-Q4 with a fragment file, a verdict and what is still open; 0276's change named.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T08 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1; FR-006 (the leads not tried named).
3. **Where each comes from.** R: the passes' own notes of the cut-short searches (`passes/`); memguard's kill and its word, as the dispatch gives them.
4. **Do they describe the world here?** Yes.
5. **The order.** After queue 2 lands and before queue 3 (D9): KEY=488c-streetfood, 488c-fruit, then 488c-trade, no other embed run beside them.
6. **The exits.** Green: the batches read and `passes/c-street-food-4-archive-followup.md` committed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** each KEY run until a batch adds no bearing source or none is left; the follow-up file lists each batch read and what bears.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task reads the archive the pass left unread.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T09 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D6, D7, D8, D9; FR-001 to FR-008.
3. **Where each comes from.** The FRs above, from `request.md`.
4. **Do they describe the world here?** Yes.
5. **The order.** After T08: briefs s3-write.md and c3-check.md, in the shape of s1-write.md and c1-check.md, naming the earlier queues' new keys, T08's follow-up file and both Edo wages; then queue 3 in the pages tree: S3, then C3.
6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-002, SC-003: `make record-owed` names no unit of the three new questions; `make record CHECK=1` passes; every Edo price beside a laborer's day sets both Edo wages beside it.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T10 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D6, D8; FR-001, FR-002, FR-005, FR-006.
3. **Where each comes from.** The FRs above, from `request.md`.
4. **Do they describe the world here?** Yes.
5. **The order.** After queue 3 lands; the feature's last task before the GM review.
6. **The exits.** Green: the reply posted on #31 and `make impl-check F=488` clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #31; SC-002: `make impl-check F=488` reports nothing missing.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

## Review history

- 2026-12-14, round 3: FAITHFUL.
- 2026-12-14, round 4: FAITHFUL.
