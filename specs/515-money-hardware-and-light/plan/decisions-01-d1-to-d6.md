<!-- Part 1 of specs/515-money-hardware-and-light/plan.md: its decisions D1 to D6, whole and in order; plan.md lists every part -->

## D1 - The search passes, and the archive searches they are owed

One pass for each two questions, a write session's: `a-hardware-` (#52 Q1, Q2), `b-ironware-` (#52 Q3, Q4), `c-light-` (#53 Q1, Q2),
`d-lantern-` (#53 Q3, Q4), copied whole into `passes/`. What a second pass would have sought stands in each pass's last file as leads, and
each write brief names the ones to try.

- **Owed, all eight**: 515a-1, 515a-2, 515b-1, 515b-2, 515c-1, 515c-2, 515d-1, 515d-2. No pass ran one: a plain grep of the record stood in.
- **The hold** (the coordinating session, 2026-12-22): ON since the container's memory filled. No session of this feature runs one while it
  is ON; the hold's state and each command are in `briefs/launch.md`.
- **So a SILENT or NOT ATTESTED is PROVISIONAL** until its search has run, and the reply names it under "what is still open".
- **Most Japanese passages are machine text** of page images: a write session reads each on its image before citing it.
- Neither the plan nor a queue's start waits on a search.

## D2 - #52, small metal goods (US1; FR-001 to FR-003, FR-006 to FR-011)

Four new questions in two write sessions, S1 (Q1, Q2) then S2 (Q3, Q4) in one tree; one comparative question at most, last.

- **New in the pass** (leads): Edo's nail lists of 1784, 1811-44 by size and weight; a table of 130 nail prices, 1697-1862; locks with the
  day wage on the same account, 1736-1867; pots by size beside a wage, 1692-1850; a tinker's year in Suo.
- **Found in saved machine text, and missed by the passes** (unread on the page): Tsuyama's fixed nail, scissors and box-fitting rates of
  1665; Kitami's nails of 1692; Fushimi Inari's locks and lock mendings, 1787-1845; a tinker's 4 monme for a kettle (Aomori, about 1836)
  and 10.5 for a gaol's large pot.
- **Tested first**: a nail's trade name read as its length; Kyoto's wage beside Osaka's nails; a gaol's great lock read as a "good" one; a
  pot return dated a year late; a founder's price that equals the selling price; the domain's paper silver.
- **Silent unless the session finds the source**: a storehouse lock, a folding hinge; nails counted against pegs; a packet of needles, a
  fishhook; an iron kettle; a mending by the hole; a Chinese shop's price, a Chinese tinker's charge.
- **By reference**: 0205, 0256, 0270, 0276, 0306, 0339, 0385, 0400 to 0402, 0437; feature 507's question on small trades for the tinker's
  rounds (no price in it, so the price waits on nothing).

## D3 - #53, light and heat (US2; FR-001 to FR-003, FR-006 to FR-012)

Four new questions in two write sessions, S3 (Q1, Q2) then S4 (Q3, Q4) in one tree; one comparative question at most, last.

Oil and candles (S3):

- **New in the pass** (leads): Edo's retail lamp oil by the month, 1841-42; fish oil by the cask, 1790-1842; a guard post's oil and
  candle a night, 1843; a rush wick and a candle weighed as they burned, 1997; candles by weight, Edo and Sakai, 1842.
- **Missed by it, in the record's own sources**: a candle's price by the 100 monme in Kyoto, Edo and Osaka, 1710-1871 (the Mitsui
  file); the *Tiangong kaiwu* chapter on oils, standing uncited; a day wage in the Wanping accounts.
- **Tested first**: every sum of hours. "10 to 20 times" oil's hour holds for one thin modern wick; against the guard post's lamp some
  6 to 11, the shogun's 2.5 to 4.5. No source compares the cost of an hour: said first, the arithmetic after (FR-012).
- **Silent unless the session finds the source**: hours in a period text; *haze* by name; villages in money; lamp oil by name before 1700.
- **By reference**: 0249, 0286, 0290, 0292 to 0294, 0301, 0304 (oil by the year), 0288 (China's sesame oil).

Lanterns, braziers and fire-making (S4):

- **New in the pass** (leads): lanterns new and re-papered, Edo 1790 to 1868, Sakai 1842; andon in three grades, Sakai; earthen braziers,
  1666, box ones, 1764 to 1865; steel, flint, tinder and kindling on one page, Sakai 1842.
- **Missed by it**: Edo's lantern list and Imado braziers of 1842 in print (Oishi, standing); day wages in the Dazaifu account and beside
  the brazier of 1834; a brazier of 1615; the Wanping accounts, standing.
- **Tested first**: lanterns dated "1831", which are the gaol's of 1867; a soldier's keep read as a day's wage; one Beijing price counted twice.
- **Silent unless the session finds the source**: a small garden lantern; a bronze or lacquered brazier; fire-making before 1800.
- **By reference**: 0269 with 0268, 0270, 0279, 0387, 0391, 0416; feature 507 for a re-papering of about 1699. The gaol's books and the
  braziers of 1666 wait on keys other trees hold.

## D4 - The searches' hits, and what waits on feature 507

Acceptance scenario 5's greps list the questions to sort (observed 2026-12-23, method: the greps written there). Each write session sorts
its own list, with the questions written since, as held (it gives a figure the issue asks) or a false hit, in its handoff. A held one is
named by file in the question it bears on.

Feature 507's queue C writes what small trades charged (diagram#38 Q3), a mender of pots among them. Its passes hold no price for a tinker's
mending and no hire of a lantern (`specs/507-money-dues-upkeep-services/passes/`), so both are searched and answered here at once, and wait on
nothing. What those passes do hold is named by file where the question has landed when a queue here writes; where it has not, that goes under `WAITS ON:`. T03 (#52, after queue A) and T05 (#53, after
queue B) each write in their own issue's parts, waiting only for the files those lines name; what such a file is silent on, or one that will
not land, is searched and answered here (FR-009). Neither waits on the other's.

## D5 - The queues

- **Two, one landing each** (FR-004): A (#52: `s1-write.md`, `s2-write.md`, then one `c1-check.md`), B (#53: `s3-write.md`,
  `s4-write.md`, then one `c2-check.md`). Not three: #52's four questions rest on the same price lists and building accounts, and a source
  two trees both define is refused to the second. What all share is `briefs/shared.md`; what is filled in at launch, `briefs/launch.md`.
- **A and B at once, in any two free page trees**: neither waits on the other. A new source both want is taken by the queue its brief says;
  the other uses it once it has landed, or leaves the part under `WAITS ON:`.
- **No page is written by two of them**: each writes its own new questions, handoff and checks file; a standing page's fault goes under
  `FOR A CORRECTION TASK:`.
- **The key cap sends work on, by design**: a brief ranks its sources and says what its continuations take. The checks run after the last.

## D6 - The implementation check, the replies and the canon

- Each write session puts its lines for `implementation-check.md` in its handoff; T07 joins them into the one file, since two trees
  would each create it, and runs `make impl-check F=515` (FR-005).
- One reply an issue (FR-002): #52 after A and T03, #53 after B and T05, from the handoffs and the landed questions: each part and
  figure with its fragment file, verdict and what is still open, a search still owed among it, and what was found empty.
- Both replies say that the prices are the history's own money beside the laborer's day, for gm-assistant to convert; the reply on #53 says
  what each hour of light rests on (FR-012).
- The canon is quoted in the replies alone. A contradiction of it goes in the reply and to the GM through `escalation-check`; nothing edits
  the canon.
