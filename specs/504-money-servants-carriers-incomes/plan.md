# Implementation Plan: money research - servants (diagram#32), hired carriers (diagram#33), what a year brought in (diagram#39) (feature 504)

**Spec**: `spec.md` (FAITHFUL, round 2, e9ed988af0; its periods reworded after, 7486b8a4c9, FAITHFUL, round 3) | **Request**: `request.md` | **Date**: 2026-12-22

## Summary

A research-record feature answering the questions of #32, #33 and #39 from a search pass an issue, copied whole into `passes/`.
One page-session queue an issue: a write session, its continuations, a check session; each queue in any free page tree, the third after
feature 488's street food queue (D6). Each issue's reply follows its own queue (FR-002). Beside them T08 and T09 correct
standing questions the passes flagged (D8, D9). No code, map or canon change.

## Technical Context

- **The passes are leads, not citations**: a write session reads every passage on its page before citing it; the passes' readings,
  arithmetic, matching of names and verdicts are theirs, tested by the session (D2 to D4 name what is tested first).
- **Read on the page image**: much of pass b, and part of a and c, was read from National Diet Library scans by machine. The spec's
  edge case binds: such a passage is cited only once read on the image, which then goes to the checks.
- **Provisional verdicts**: an archive search still owed makes its question's SILENTs provisional (D1).
- **The day wages** (FR-008): 0250 and 0275; an Edo price of the 1800s stands beside both of Edo's, which disagree threefold
  (observed 2026-12-14, method: 0250's Mitsui laborer and 0275's tobi compared, by feature 488's plan).
- **One question for each issue question** (FR-003), each a new money question; one over 20,000 bytes splits along Japan and China, or
  along its trades.
- **The write cap** (FR-004): a write session's questions and new registry keys stay within FR-004's bounds. The new sources each pass names, each
  checked for a standing entry by its address or author (observed 2026-12-22, method: every registry entry of the coordinator and the three
  page trees grepped for the address and, where that found nothing, the author or title; a GUESS where a source stands under words not
  tried). No count is given: a brief ranks its own.

| Queue | Issue | Questions | New sources (GUESS) | Held already |
|---|---|---|---|---|
| A | #32 | 3 | Saito 1985 and 1986; Hamano 2006 and 2007; Nagashima's page; Mathias 2011; Hayami 1982; Chimoto 2017; Nagata 2002; Nagakura 1968; Yoshida 2010; the examiners on Ichikawa; Mitsui Bunko; the Nagara, Tako, Nerima, Nagano and Koshigaya (Shijo) histories; Ehime's page on artisans' pay; the pages on processions (Kaga, Kuwana, Matsushiro, nippon.com, the Bank of Japan museum); China's general history at dushu.com and web articles | `isoda-2002-tsuyama-chugen`, `saito-factor-markets-labour`, `saito-1993-bakumatsu-wages`, `mitsui-tedai-kumamoto-2013`, `takeya-1999-osaka-tetsudai`, `edo-rakugo-kuchiire-ya`, `liu-2022-china-wages-1530-1840`, `gamble-burgess-1921-peking-survey`, `allen-2009-china-wages` (perhaps the same paper) |
| B | #33 | 4 | Shoho jiroku; the magistrates' files of 1842-43 and of 1863-65; the posts' history of 1882; Koji ruien; two Morisada volumes; the Nihonbashi, Kobe, Niigata, Shimada and road-station books; the Iwashimizu account; the Edo-Okayama contract; the Hakone guide; two Postal Museum bulletins; the ferrymen's stipends (four books); Akita, Toji, the medical history; for China the *Dupian xinshu*, juan of the Zhifang dian, Xiong, Qiu, the war-carriers' newsletter, the treaty-port books, Cooper, Morrison, Bird, the Customs' reports, Shenbao, four Japanese surveys | `oishi-1966-tenpo13-bukka-kakiage`, `makishima-2016-village-courier`, `makijima-2013-hikyaku-kinyu`, `miyashiro-hyakken-honmura-shiryo`, `matsumura-1994-oigawa`, `cheng-2024-transport-cost`, `chow-2010-mingqing-book-prices`, `matsuura-2010-qing-junk-shipping`, `timkovski-1827-travels-vol2`; `morisada-manko-5-ndl` in 488's tree |
| C | #39 | 4 | Kobata on Ikuno, on Innai and on the Sumitomo mines; Sado City's Aikawa and Tsuruko reports; Murakushi on coal; Wakino on Kiso; Imai on ironworks; Yamaguchi on Kuryo; Howell; Koga on whaling; Saito 1973; Matsuura Toshitaka on reeling; for China Yu and van Nederveen Meerkerk, Cheng, Satoi, Kim, Chiu, Matsuura's inland shipping volume | `feng-erkang-2010-xiaoyezhu`, `nippon-com-2020-botefuri-morisada`, `tanigama-2014-edo-sumo`, `reimeikan-satsuma-horei-2`, `takahashi-2021-kitamaebune-incentive`, `nakano-iwami-kaisen`, `kibe-1999-hagi-kaimai-unchin`, `tosa-kano-2024-genbun-tetsuzan`, `hinata-1989-nakai-carvers`, `miyashiro-kumehara-1698`, `oamishirasato-tenpo13-bukka`, `jiangnan-tongzhi-097`, `qingshigao-122-caoyun`, `liu-2022-china-wages-1530-1840`, `allen-2009-china-wages`, `pomeranz-cotton-textiles-women`, `huang-pomeranz-jas-2003`; `ehara-foodculture-edo-vegetables` in 488's tree |

- **Size**: each brief stays under the 20,000-byte bar with what the six share in `briefs/shared.md`.

## Performance bookends

N/A: no generator change.

## Constitution Check

- I-XI: N/A. XII: the question tasks are `research: physical` with their five boxes. XIII: `make record CHECK=1` stays green. XVI: built as
  the spec's FRs.

## Decisions

- [`plan/decisions-01-d1-to-d9.md`](plan/decisions-01-d1-to-d9.md): D1 the passes and the searches owed; D2 to D4 the three issues; D5 the
  searches' hits; D6 the queues; D7 the implementation check, the replies and the canon; D8 the correction of 0115 and 0361; D9 the
  correction of 0357 and 0279.

## Task sections

### T01 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D2, D5 to D7; FR-001 to FR-011 (FR-011 as its last clause gives it for #32).
3. **Where each comes from.** The FRs named, from `request.md`; the session's rulings as D1, D8 and D9 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** `briefs/launch.md` filled in, then queue A in a free page tree: S1, its continuations, C1.
6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-002, SC-003: `make record-owed` names no unit of any new question of its issue; `make record CHECK=1` passes; every write session within FR-004's bounds; every servant's wage says how board stood; each question gives its figures by period and by employer where the sources allow.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T02 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D2, D7; FR-001, FR-002, FR-006, FR-009.
3. **Where each comes from.** The FRs named, from `request.md`; the session's rulings as D1, D8 and D9 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** After queue A lands, whatever the others do.
6. **The exits.** Green: the reply posted on #32. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #32: every part and figure with a fragment file, a verdict and what is still open, an archive search still owed named there; the setting's own lines beside the history.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T03 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D3, D5 to D7; FR-001 to FR-009, FR-011.
3. **Where each comes from.** The FRs named, from `request.md`; the session's rulings as D1, D8 and D9 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** `briefs/launch.md` filled in, then queue B in a free page tree: S2, its continuations (China, then the rest of Japan), C2.
6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-002, SC-003: `make record-owed` names no unit of any new question of its issue; `make record CHECK=1` passes; every write session within FR-004's bounds; each question names its empty periods and classes.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T04 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D3, D7; FR-001, FR-002, FR-006, FR-009, FR-011.
3. **Where each comes from.** The FRs named, from `request.md`; the session's rulings as D1, D8 and D9 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** After queue B lands, whatever the others do.
6. **The exits.** Green: the reply posted on #33. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #33: every part and figure with a fragment file, a verdict and what is still open, an archive search still owed named there; the setting's own lines beside the history.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T05 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D4, D5 to D7; FR-001 to FR-009, FR-011.
3. **Where each comes from.** The FRs named, from `request.md`; the session's rulings as D1, D8 and D9 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** After 488's third queue lands, or with the fallback where it does not (D6): `briefs/launch.md` filled in, then queue C in a free page tree: S3, its continuations, C3.
6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-002, SC-003: `make record-owed` names no unit of any new question of its issue; `make record CHECK=1` passes; every write session within FR-004's bounds; each question names its empty periods and classes; 488's stall keeper question is named, not repeated.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T06 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D4, D7; FR-001, FR-002, FR-006, FR-009, FR-011.
3. **Where each comes from.** The FRs named, from `request.md`; the session's rulings as D1, D8 and D9 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** After queue C lands, whatever the others do.
6. **The exits.** Green: the reply posted on #39. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #39: every part and figure with a fragment file, a verdict and what is still open, an archive search still owed named there; the setting's own lines beside the history.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T07 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D7; FR-005.
3. **Where each comes from.** The FRs named, from `request.md`; the session's rulings as D1, D8 and D9 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** After all three queues have landed.
6. **The exits.** Green: `implementation-check.md` landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make impl-check F=504` reports nothing missing.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task closes the feature's record of what no code decides.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T08 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D8; FR-007 (history only).
3. **Where each comes from.** The coordinating session's ruling of 2026-12-22 (D8); the flags from `passes/a-servants-2-live-in-live-out-and-china.md` and `-3-live-out-pay.md`.
4. **Do they describe the world here?** Yes.
5. **The order.** After queue A lands, whose handoff may hold lines under `FOR T08:`. The article's page images first; then 0115 and 0361 under `make research-claim`; with feature 487's T10, or whichever is second reading the first, so each page and entry is changed once.
6. **The exits.** Green: landed, or a question left as it is with the reason in the task's handoff. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make record-owed` names no unit of 0115 or 0361; every changed sentence rests on a passage read on its page image; `make question-sizes` lists neither.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** A reader of 0115 or 0361 sees that part of Tsuyama's samurai service was done by villagers who came in, where the article's page bears it; nothing else in either moves.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T09 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D9; FR-007 (history only).
3. **Where each comes from.** The coordinating session's ruling of 2026-12-22 (D9); the flags from `passes/c-incomes-7-searches-and-leads.md`, their passages in `-3-sailors.md` and `-5-woodcutters-charcoal-china-mines.md`.
4. **Do they describe the world here?** Yes.
5. **The order.** After queues B and C land, whose handoffs may hold lines under `FOR T09:`. The sources' pages first; then 0357 and 0279 under `make research-claim`.
6. **The exits.** Green: landed, or a question left as it is with the reason in the task's handoff. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make record-owed` names no unit of 0357 or 0279; every changed sentence rests on a passage read on its page; `make question-sizes` lists neither.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** A reader of 0357 or 0279 no longer meets "none was found" where a source the archive holds has the figure, and reads what that figure covers; nothing else in either moves.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no
