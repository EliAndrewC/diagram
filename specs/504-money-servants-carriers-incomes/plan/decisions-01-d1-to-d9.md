<!-- Part 1 of specs/504-money-servants-carriers-incomes/plan.md: its decisions D1 to D9, whole and in order; plan.md lists every part -->

## D1 - The search passes, and the archive searches they are owed

One pass an issue, copied whole into `passes/`: `a-servants-1-` to `-5-` (#32), `b-carriers-1-` to `-7-` (#33), `c-incomes-1-` to `-7-`
(#39). Each archive search is asked with `LIMIT=500 RECORD_LIMIT=200`, so that a finished one leaves no later batch to read.

- **Finished**: 504a-livein (72 sources), 504a-liveout (69), 504b-2, palanquins (108) (observed 2026-12-22, method: the passes' last files
  read).
- **Owed, eight**: 504a-broker (#32 Q3), 504b-3 (couriers), 504b-4 (ferries), 504b-1 (porters), and all four of #39's, 504c-1 to 504c-4:
  killed or stopped when the container ran out of memory (observed 2026-12-22, method: the passes' last files and the run's log read). A
  plain text scan of the archive for the same words stood in for each; it finds words, not meanings.
- **The session's ruling** (the coordinating session, 2026-12-22): archive searches are on hold while memory is short. The queue's first
  session runs its queue's own, one at a time under the shared lock with the search program already built, and settles the verdicts that
  rest on them; until then those verdicts are PROVISIONAL. One killed for memory stays owed. The plan does not wait for them.
- **Where the state stands**: `briefs/launch.md` holds the hold's state, each search's command, and whether it is owed or done. The plan
  holds no copy of that state. While one is owed, the write session marks each SILENT and NOT ATTESTED of its question provisional in the
  handoff, and the reply names the search under "what is still open".

## D2 - #32, servants (US1; FR-001 to FR-011)

Three new money questions, `subject=money` first, Japan then China.

- **New in pass a** (leads): the ward registers of Osaka, Kyoto and Edo in the 1860s and about 1700, and of castle towns and villages
  (Saito, Hamano, Hayami); Tsuyama's servants of 1869 and one village's engagements (Isoda); Konoike's household allowance of about 1732
  (Chimoto); Edo's board money and hired guards of about 1842 (Nagakura); a farm hand's day with one meal and with three, 1829 (Nagara);
  processions about a third hired; the brokers' numbers and rules.
- **Tested first**: that a register's servant lived in (the spec's edge case: only where the source says the register shows residence);
  Tsuyama's chugen against its manservant, which is the pass's own pairing of two employers and two dates; the Osaka carpenter's unfed
  4.3 monme, seen only in a search extract, a craftsman's; every figure the pass marks as arithmetic. A source read only as a search
  extract is never cited, nor is the paper that asks not to be quoted.
- **The pass's SILENTs stand unless S1 finds the source**: live-in against live-out in one count within the period; women by the day;
  a servant's day fed and unfed; the share of a house's everyday menservants hired short-term; China's split.
- **Canon** (acceptance scenario 4): the issue's lines, and `/host-l7r-repo/setting/budgets.md`'s capital and provincial city tables,
  which count servants as 20% of the inhabitants and which the issue does not name.
- **Named by file**: scenario 5's list. 0115 and 0361 are not queue A's to edit (D8).

## D3 - #33, hired carriers (US2; FR-001 to FR-009, FR-011)

Four new money questions.

- **New in pass b** (leads): Edo's day hire and errands (1659, 1842-43); street kago fares, the litter's rent the bearers paid
  (1726-37), a mansion's litter-men; the couriers' tariffs of 1741 to about 1870 and what a village headman paid (1831-54); the Oi
  crossing from 1696, ferries from 1467, the Edo ferry boatmen's monthly pay (1863-65); China's chairs, porters, letter offices and
  ferries, about 1570 to 1909.
- **Tested first**: Edo's 1842-43 prices as ordered-down lists; fiction as fiction (Saikaku, the *Dupian xinshu*); the bearer of 200 to
  300 ryo as hearsay; the inferred year 1739; the tariffs of 1746 and 1753, printed two ways; tolls on which two books disagree; every
  distance and crew the pass supplies itself. Most of Japan was read by machine from page scans: cited only once read on the image.
- **The pass's SILENTs stand unless S2 finds the source**: a kumosuke's pay; a porter's year and days; a street kago's price and day;
  the street bearers' percent; letter fares of the 1600s, and China's before the 1880s; a boat with boatman by the day in Japan; an Oi
  crosser's year.
- **Canon**: the issue's lines; the setting's hinin porters and palanquin carriers (`l7r.md`), its mounted couriers and ferry stations
  (`budgets.md`), none of them a price.
- **Splits**: Q2 and Q4 along Japan and China are expected (a GUESS from the pass files' sizes).

## D4 - #39, what a year brought in (US3; FR-001 to FR-009, FR-011)

Four new money questions.

- **New in pass c** (leads): what a small trader's rent and capital were in Qing case records; the share rule of an Izu net village (1750)
  and a hand's share for a year (1836), a herring hand's season (1859), a whaling group's budget (1856-57); a coastal sailor's pay by the
  trip (1727, 1746) and by the year (about 1835, 1852, 1855-57); a mine owner's book at Ikuno with each man's days and year (1862), and day
  pay at Ikuno, Sado, Besshi and a coal pit; Kiso woodcutters (about 1818-30), sawyers (1777-1842), an ironworks' charcoal burner's year
  (about 1739); farm women's day pay beside men's (1788 on), contract silk reeling (1830s-1858); for China, boatmen, smelters and miners on
  shares, and estimates of a weaving woman's net in the Yangzi delta (1756-1849).
- **Tested first**: rows that do not add up (the Iwami schedule's 1.61 monme a koku, Sado's ninety shifts, the delta series' first row); a
  season's or a side income written as a year's; budgets, tariffs and ceilings written as wages paid; Sado's drainers, paid for a day and a
  night; the pass's rule of thumb on women's pay against men's; every yearly sum the pass works from a day's pay.
- **The pass's SILENTs stand unless S3 finds the source**, all provisional (D1): a small shopkeeper's year in either country; a peddler's
  year; the fee of the 1659 tags; a big net owner's year; pay on the Osaka to Edo cargo ships; Chinese fishermen; a woodcutter's, sawyer's
  or free charcoal burner's year; Chinese coal miners' wage; a Japanese rate for spinning, weaving, sewing or washing.
- **Canon**: the issue's lines; the setting's hinin charcoal burners and miners, and the Fox Clan's charcoal burners (`l7r.md`), none of
  them a wage.
- **Named by file**: scenario 5's list, with 0378 for the peddler's day (D6). 0357 and 0279 are not queue C's to edit (D9).
- **Splits**: Q2 along fishermen and sailors, Q3 along miners and the hill trades, are expected (a GUESS from the pass files' sizes).

## D5 - The searches' hits

The spec's three searches returned 61, 108 and 88 questions (observed 2026-12-22, method: acceptance scenario 5's greps). Each write
session sorts its own list, with the questions written since, as held (it gives a figure the issue asks) or a false hit, in its handoff.
A held one is named by file in the question it bears on.

## D6 - The queues

- **One an issue, each a write session, its continuations, then a check session**: A (#32: `s1-write.md`, `c1-check.md`), B (#33:
  `s2-`, `c2-`), C (#39: `s3-`, `c3-`). What all six share is `briefs/shared.md`; what is filled in at launch is `briefs/launch.md`
  (the tree in place of `@TREE@`; which tree holds which questions; the state of D1's searches).
- **Any free page tree, in any order**, beside each other and 488's: numbers and keys from `make reserve`, no page or entry another
  queue holds edited, one archive search on the machine at a time (`shared.md`, section 1).
- **C alone waits**: for 488's third queue to land its stall keeper question (FR-009; drafted as 0378 in `pages3`, observed 2026-12-22,
  method: that tree's `research/questions/` listed). Where it does not land, or leaves the peddler's day silent, S3 searches and answers
  that part.
- **The key cap sends work on, by design**: the new sources of each pass pass ten (Technical Context), so each brief ranks them and
  says what its continuations take. S2 writes Japan in all four questions, a continuation China, and another what is left of Japan;
  S3 writes Q1 and Japan in the rest, a continuation China, then what is left of Japan. The checks run after the last continuation.

## D7 - The implementation check, the replies and the canon

- Each write session puts its lines for `implementation-check.md` in its handoff; T07 joins them into the one file, since three trees
  would each create it, and runs `make impl-check F=504` (FR-005).
- One reply an issue after its own queue lands (FR-002), from the handoff and the landed questions: each part and figure with its
  fragment file, verdict and what is still open, a search still owed among it; on #33 and #39 the periods and classes found and empty.
- A contradiction of the canon goes in the reply and to the GM through `escalation-check`; nothing edits the canon.

## D8 - 0115 and 0361, a task of their own (T08)

Pass a, reading `isoda-2002-tsuyama-chugen` further than the record had, flags two standing questions. The coordinating session ruled (2026-12-22) that
their correction is a separate task and not queue A's work. FR-003 names new questions only; this correction follows the project's rule
that a defect found in the work at hand is mended, and it changes neither question's scope.

- **0115** says a samurai household's servants "lived in, inside their master's plot". The pass: at Tsuyama one village's men also served
  at retainers' houses by coming in from the village (13 of 29 engagements by the pass's count of table 6). That is one town, late; 0115's
  statement may need its case named, not reversed.
- **0361** sets the domain's own chugen (13 to 15 bales) beside menservants at 2 to 3 ryo and does not say that many of the first lived
  in their villages. That this explains the gap is THE PASS'S reading, not Isoda's.
- **The source first**: T08 reads the article's pp. 88-104 on the page images. Only what the page says is written; the pass's
  explanation is left out unless the author gives it, or stands labeled as this project's. Where the page does not bear a flag, that
  question is left as it is and the task's handoff says so.
- **After queue A, and once with feature 487's T10**: queue A reads the same article and names both pages, so T08 follows its landing and
  takes the lines its handoff leaves under `FOR T08:`. 487's T10 rewords the registry entry 0361 cites for Isoda ('Mimasaka' and 'western
  Japan' are not in the paper; 0361 says "a domain of western Japan") and 0364's notes. Whichever of T08 and T10 runs second reads what the
  first changed; if both are open, one session does both, so each page and entry is changed, and its checks run, once.

## D9 - 0357 and 0279, a task of their own (T09)

Pass c flags two more standing questions, and the coordinating session ruled the same way (2026-12-22): a task apart from T08 and from the
queues, each claim being the pass's reading, so its source is read before the page changes. The rule and scope are D8's.

- **0357** says that no dated wage for a hand on a Higaki, Taru or Kitamaebune ship was found. The pass: `takahashi-2021-kitamaebune-incentive`
  gives the crew's pay on a ship of the Ukon house, a Kitamaebune owner's, for about 1835. It does not say the pay is a year's.
  `nakano-iwami-kaisen` has dated crew pay too (1852, 1855-63), for coasters of eastern Iwami: whether these are ships of the kinds 0357
  names, or only a neighbor, is what T09 reads for.
- **0279** says that no count of the days of work in a firing, and no yield of charcoal from wood, was found. The pass:
  `tosa-kano-2024-genbun-tetsuzan` counts about 15 man-days to a kiln of about 1,000 kan, for an ironworks' charcoal, which is not the
  household charcoal 0279 prices. That limit is stated with it; no days in a household bale are worked from it.
- **The source first**: the pages are read on their images (Takahashi's in its text layer, which is usable). Where a page does not bear a
  flag, that question is left as it is and the task's handoff says so.
- **After queues B and C**: both name these two questions, and queue C reads the same three sources; T09 follows their landing and takes the
  lines their handoffs leave under `FOR T09:`.
