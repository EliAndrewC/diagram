# Implementation Plan: money research - bows (diagram#26), household servants by rank (diagram#27), the trades by grade (diagram#28) (feature 487)

**Spec**: `spec.md` (FAITHFUL, round 2, 4badaac9b1) | **Request**: `request.md` at 5ff6dcf410 | **Date**: 2026-12-14

## Summary

A research-record feature answering three issues' nine questions (observed 2026-12-14, method: the numbered questions of `request.md`'s three issue sections) from three search passes, copied whole into `passes/`: `a-bows.md`
(#26); `b-servants-1-menservants-japan.md`, `-2-menservants-qing-and-women.md`, `-3-stewards-perquisites-and-leads.md` (#27); and
`c-trades-1-carpenters.md`, `-2-grooms-cartwrights-and-teachers.md`, `-3-embroiderers-fletchers-and-leads.md` (#28). Passes b and c are
cut at their own headings into parts under the 20,000-byte bar; the parts of each, joined in order, are the pass byte for byte. One
page-session queue for each issue in the pages tree (`/diagram/.worktrees/pages`), in the issues' order, each a write session and a check-and-apply
session; each issue's reply follows its own queue (FR-002). No code, map or canon change.

## Technical Context

- **The passes are leads, not citations**: a write session reads every passage on its page before citing it (`make archive-find`, `make
  source-pages`). Their readings, verdicts and arithmetic are theirs, tested by the session: the laborer-days, the 60 monme and 6,500 mon to
  the ryo, Myoshinji's apprentice day implied at 1 monme, Kokodo's fee a pupil, the yonin's share of the Ikeda house's tax rice.
- **Read on the page image**: passes b and c read PDFs from downloads and page images in `/tmp/l7r-pass/`, which do not last; a session
  reads each table it cites again from the archive or `make source-pages`, and gives scans to the checks with `IMAGES=`.
- **The passes' sources of another kind**: *Hongloumeng* is a novel's depiction; Li Kaizhou 2015 is a newspaper's paraphrase of Ch'ü
  T'ung-tsu, third-hand; the Kanazawa chugen text is a modern sign; each is given as what it is. A figure after the period (Fukui 1869,
  Tsuyama's 1869 table, Ishiyama's 1872-1873 survey, Ueno's Meiji years, Gamble's Peking of 1918-1919) is given with its date and no verdict
  (the spec's edge case). 0252 is quoted as Regency England's ladder only.
- **One paper, two dates**: pass b cites the *Keizai kenkyu* 44-4 paper as Saito 1993 and pass c as Saito 1995, one URL; the registry holds
  it as `saito-1993-bakumatsu-wages`. The session that cites it takes the year from the paper.
- **The write cap**: at most four questions and ten new registry keys a write session; `make reserve`'s eleventh key writes a continuation
  brief, and no finding is dropped for the cap. The new keys each pass names (observed 2026-12-14, method: the file names of
  `research/sources/010-works-cited/` listed for each source's author or title word, and the directory grepped for its URL; a GUESS where a
  source may stand under another key):

| Queue | Session | Issue | Questions | New keys (GUESS) |
|---|---|---|---|---|
| 1 | S1, C1 | #26 | 1 | 3: Yukutake 2007; *Tiangong kaiwu*'s 弧矢 chapter; 欽定軍器則例 (1792) |
| 2 | S2, C2 (S2b, C2b) | #27 | 4 | 11 or 12: the Kanazawa chugen text; Isoda; Suzuki's Ikeda house law; imidas 若党/中間 and 武家奉公人; Li Kaizhou 2015; *Hongloumeng*; Fukui's allowance sheet; Matsuo 2008; Okazaki 2020; Watanabe 2011; Kumon's CIRJE-F-1154 if not the registry's `kumon-2020-work-year` |
| 3 | S3, C3 | #28 | 4 | 5: Morioka's register of 1849; Ueno 2022; Ishiyama 2003; the Yunnan gazetteer, 職方典 卷1501; kotobank 大工 |

  Three write sessions, as FR-004 asks at the least; #27's keys pass ten, so S2's continuation S2b and its check C2b are expected, run as
  454 ran S1b and C1b. Each of the nine questions is its own (FR-003); one over 20,000 bytes splits along Japan and China, and a split's
  extra question goes to the continuation session (S2 and S3 already hold four; observed 2026-12-14, method: the questions D3 and D4 list,
  against the 20,000-byte cap of `research/CLAUDE.md`).
- **One queue for each issue** (the plan's choice): each issue's questions are written, checked and answered alone. The passes share sources
  (Doolittle 1865, the Saito paper, the BOJ IMES 2017 budget, the Huidian zeli's juan 130 and 122, Morioka's register), so the queues run one
  after another and each later brief names the keys the earlier handoffs wrote. Briefs S1 and C1 are written now; T04 and T06 write their
  queues' briefs in the same shape, from the handoffs before them.

## Performance bookends

N/A: no generator change.

## Constitution Check

- I-XI: N/A. XII: the question tasks are `research: physical` with their five boxes. XIII: `make record CHECK=1` stays green. XVI: built as
  the spec's FRs.

## D1 - #26, bows and bowstrings (US1; FR-001 to FR-008)

One new money question, `subject=money` first: Japan, then China, each part and figure of US1 its own verdict. China's ordinary bow is
largely held: 0263 gives the 1650 allowance of 1 tael, Beijing's 1.2 taels of 1736 and Tan Lun's costed set, named by file and not
repeated (its Jintan entry prices arrows only). New in pass a: Jintan's commuted bow-arrows-and-quiver levy (about 0.74 tael a set, its count
of bows inferred from the horn line) and its horn at 0.4 tael a pair, the VOC's Hirado lot of 1615 (11 bows, 300 arrows and 28 strings for 95 monme; no bow alone), the 1727
ruling's two kinds of string without prices, the Kangxi bowyers' headcount, the drying waits of *Tiangong kaiwu* (1637) and the *Wubian*
text (its Song attribution unverified), the 1792 service lives, and Gao 2022's rate of 800 cash a tael. The pass's SILENTs stand unless S1
finds the source: a fine bow in either country, a bowstring's price, bowyer-days, strings worn a year, Japanese seasoning (modern practice
only). Wages: 0257's Osaka day of 1620-1621 beside the 1615 lot, named as of another decade; 0250; Gao's 75 and 154 cash of 1736.

## D2 - 0263's unconverted wages of 1736 (the flag pass a raised)

0263 says its 1736 Beijing wages are not converted because "this record does not give the rate between the two" (its `units-decision`
note). Gao 2022, which 0263 already cites (`gao-shouxian-jiuqing-wuliao`), quotes 800 cash to the tael in the capital. The plan's choice,
for `spec-fidelity` to rule on, since FR-003 names new questions only: a task of its own, S1's second item, under `make research-claim
Q=0263`. S1 reads the note first; where the rate stands on Gao's page, 0263's answer gives it, the conversion labeled this project's
arithmetic; where the note rests on a reason the rate does not answer, 0263 is left and the handoff says why. C1 checks 0263's owed units,
and the reply on #26 names the change.

## D3 - #27, household servants by rank (US2; FR-001 to FR-009)

Four new money questions: menservants of a samurai household by rank (Q1), women in service (Q2), the men who spoke for the household (Q3),
tips, perquisites and the rise with years (Q4). FR-009, in order:

1. **Pass b was briefed without 0115 read first**: it was running as the spec was written. It cites 0115 for the wakato's wage and the
   changeover days.
2. **0115 is read first** by S2, before any other neighbor is read or its #27 hits sorted; the S2 brief says so as its first step (observed 2026-12-14, method: the
   issue's own words, `request.md`, "Diagram 0115 ... is the neighbor to read first").
3. **What 0115 holds for Q1 and Q4**: a wakato's yearly wage of about 2 ryo 2 bu, from the Japanese encyclopedia article 武家奉公人
   (`buke-hokonin-wiki`, which pass b's J4 read as flagged unsourced); terms of a year, a half-year or a day; the changeover days, moved by a
   decree one reference work dates to 1669 and another to 1668; hiring through placement brokers. S2 follows the sources behind these, or
   lists each as open.
4. **0115 is named on #27 before any #27 question is written**: T04's first step is a comment on #27 naming 0115 and what it holds for Q1
   and Q4, posted before queue 2 starts - the plan's reading of FR-009 beside FR-002's one reply, for `spec-fidelity` to rule on (observed 2026-12-14,
   method: FR-009's and FR-002's wording in `spec.md`).

0307 holds Morisada's manservant, the Ooku ladder of the 13th shogun, the Mitsui clerks, Wang Huizu's secretaries and the 1828 contract
(3 ryo 2 bu), named by file; pass b reads that contract as a komono's and quotes it for Q1: S2 tests the reading. The pass's SILENTs stand unless S2 finds the source: the groom's own wage, the upper maid, a dowry or placement, a hired
yonin's cash wage, the chief clerk under that title, a perquisite share for household servants, the wage after ten years, a Qing private
door-keeper's wage. A groom for hire found here goes to #28 Q2 (the spec's edge case).

## D4 - #28, the trades by grade (US3; FR-001 to FR-008)

Four new money questions: carpenters by grade (Q1), grooms and cartwrights (Q2), tutors and teachers (Q3), embroiderers and fletchers (Q4).
Held and named by file: 0275, 0262, 0259 and 0255 (carpenters' days), 0268 (Hinata's carvers), 0206 (writing schools), 0260 (horse-hire
fares, not a driver's share), 0263 (the Board of War's arrowsmiths, no pay), 0306 (small masters' crews, a lead not re-searched). The
pass's SILENTs stand unless S3 finds the source: the master's own day and income, the years between grades, the groom and the cartwright as
asked (the carter of 1818 and the Qing carter of 1677 are neighbors), the Japanese household tutor, a Kyoto nuihaku's day, an arrow-maker's
own wage. A samurai household's live-in groom found here goes to #27 Q1.

## D5 - the passes' own ledger notes

- **Pass a**: Yukutake 2007's read was logged by a fetch that could not decode the PDF; S1 runs `make sources-consulted URL=<u>` before
  citing it and records `cited:<key>`. 欽定軍器則例 juan 3 was recorded nothing-found for price and labor and is used for service life: cited,
  it is recorded again `cited:<key>`.
- **Pass b**: five `make source-outcome` rows were stamped feature 488, in the attempts log (`research/source-attempts.jsonl`) and on the
  host-wide sources-consulted ledger (observed 2026-12-14, method: `research/source-attempts.jsonl` read for rows of feature 488 whose
  URL pass b names under "Pages read that did not bear"): edo-tokyo-museum.repo.nii.ac.jp `record/318/files/kiyo13_1(226)-23(204).pdf` (Tahara) and
  `record/2000141/files/kenkyu12_175-198.pdf`, kanazawa-u.repo.nii.ac.jp `record/31768/files/car-annualreport2010-10-37.pdf` and
  `record/2002334/files/aa12392821-17-1-56.pdf`, nichibun.repo.nii.ac.jp `record/516/files/nk40002.pdf`. A row's feature is
  `SPECIFY_FEATURE`, else `.specify/feature.json` (`rust/guard/shared/src/consulted.rs`), which pointed at 488 as pass b ran; no make
  target rewrites a row. So S2 records each again with `SPECIFY_FEATURE=487 make source-outcome URL=<u> OUTCOME=nothing-found
  SOUGHT=<the pass's>`, and the 488 rows stand as written (the plan's choice; observed 2026-12-14, method: the same read of the attempts
  log, and `consulted.rs`'s `context`).
- **Pass c**: Ishiyama 2003 was recorded `unreadable` though read and bearing; S3 records it again, `cited:<key>`, or `rejected:<why>` where read and not cited. Ishiyama
  2003 and Ueno 2022 were read from downloads and are not archived; S3 runs `make archive URL=<u> KEY=<k>` before citing either.

## D6 - the searches' hits

The spec's acceptance scenario 5 leaves to the plan which neighbors give a figure asked and every hit of its searches (36, 136 and 174
questions; observed 2026-12-14, method: the counts and lists the spec's `spec/01-user-scenarios.md` gives from its greps) classified held
or a false hit, from the passes' reading. The passes read the neighbors D1, D3 and D4 name, not the hit lists.
The plan's choice: each write session sorts its own issue's hits first, each held (it gives a figure the issue asks) or a false hit (the
term matched, no figure asked), into its handoff, from the hit's matching lines; S2 sorts #27's after reading 0115. The reply names the held
ones by file.

## D7 - the implementation check and the replies (FR-001, FR-002, FR-005)

Each write session adds its questions' lines to `implementation-check.md` (`- NNNN: no code implements it - consumed by gm-assistant's
money skill; searched: grep -rnIi -E '<the question's terms>' l7r pool rust`), the grep run. Each reply goes on its issue once its queue has
landed: part by part and figure by figure, Japan then China, the fragment file, the verdict and what is still open, the issue's canon
beside the history; a contradiction of the canon goes to the GM through `escalation-check` first. The last reply's task runs `make
impl-check F=487`.

### T01 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D5, D6; FR-001 to FR-008.
3. **Where each comes from.** The FRs above, from `request.md`.
4. **Do they describe the world here?** Yes.
5. **The order.** Queue 1 in the pages tree (`make page-session BRIEF="<s1-write.md> <c1-check.md>"`): S1 writes, then C1 checks and applies; before the reply on #26.
6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-002, SC-003: `make record-owed` names no unit of the new question; `make record CHECK=1` passes.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T02 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D2; FR-007, FR-008.
3. **Where each comes from.** The FRs above, from `request.md`.
4. **Do they describe the world here?** Yes.
5. **The order.** S1's second item, in queue 1, after S1 reads 0263's `units-decision` note; C1 checks 0263's owed units.
6. **The exits.** Green: landed, or 0263 left with the handoff's reason. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make record-owed` names no unit of 0263; the handoff says what changed in 0263 or why nothing did.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** 0263's readers see its 1736 wages beside the bow and arrow prices in one unit, where Gao's page bears the rate; nothing else of 0263 moves.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T03 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D7; FR-001, FR-002, FR-006.
3. **Where each comes from.** The FRs above, from `request.md`.
4. **Do they describe the world here?** Yes.
5. **The order.** After queue 1 lands.
6. **The exits.** Green: the reply posted on #26. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #26: every part and figure of US1 with a fragment file, a verdict and what is still open.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T04 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D3, D5, D6; FR-001 to FR-009.
3. **Where each comes from.** The FRs above, from `request.md`.
4. **Do they describe the world here?** Yes.
5. **The order.** First the comment on #27 naming 0115 and what it holds for Q1 and Q4; then briefs s2-write.md and c2-check.md, in the shape of s1-write.md and c1-check.md, naming queue 1's new keys; then queue 2 in the pages tree: S2 (S2b and C2b where the key cap sends them), then C2.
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

### T05 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D7; FR-001, FR-002, FR-006, FR-009.
3. **Where each comes from.** The FRs above, from `request.md`.
4. **Do they describe the world here?** Yes.
5. **The order.** After queue 2 lands.
6. **The exits.** Green: the reply posted on #27. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #27: every part and figure of Q1-Q4 with a fragment file, a verdict and what is still open; 0115 named.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T06 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D4, D5, D6; FR-001 to FR-008.
3. **Where each comes from.** The FRs above, from `request.md`.
4. **Do they describe the world here?** Yes.
5. **The order.** Briefs s3-write.md and c3-check.md, in the shape of s1-write.md and c1-check.md, naming queues 1 and 2's new keys; then queue 3 in the pages tree: S3, then C3.
6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-002, SC-003: `make record-owed` names no unit of the four new questions; `make record CHECK=1` passes.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T07 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D7; FR-001, FR-002, FR-005, FR-006.
3. **Where each comes from.** The FRs above, from `request.md`.
4. **Do they describe the world here?** Yes.
5. **The order.** After queue 3 lands; the feature's last task before the GM review.
6. **The exits.** Green: the reply posted on #28 and `make impl-check F=487` clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #28; SC-002: `make impl-check F=487` reports nothing missing.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

## Review history
- 2026-12-14, round 1: FAITHFUL.
- 2026-12-14, round 2: FAITHFUL.
