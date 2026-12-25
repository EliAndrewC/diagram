<!-- Part 1 of specs/507-money-dues-upkeep-services/plan.md: its decisions D1 to D8, whole and in order; plan.md lists every part -->

## D1 - The search passes, and the archive searches they are owed

Two passes an issue, the second on the first's empty cells, copied whole into `passes/` (`passes/index.md`). #36 has both. #37 and #38 have
the first; the second is run before their briefs are written, so neither queue starts without it.

- **Web only.** The coordinating session put archive searches on hold on 2026-12-22, the container out of memory; no pass ran one. The
  record itself was grepped.
- **The session's ruling**: the archive searches are the queues' own job and stay ON HOLD until the coordinating session writes OFF in
  `briefs/launch.md`; each then runs alone, under the shared lock; one killed for memory stays owed.
- **So every SILENT and NOT ATTESTED is PROVISIONAL** until its question's search has run: the write session settles it by the result, or
  marks it in the handoff, and the reply names a search still owed under "what is still open". Neither the plan nor a queue's start waits.
- **Where the state stands**: `briefs/launch.md` holds the hold's state and each search's command, its words set right (the passes joined
  alternatives with `|`, which the search reads as all required); each queue records its own results in its own handoff, so that no file is
  written by two. The plan holds no copy of that state.

## D2 - #36, what commoners paid the government (US1; FR-001 to FR-011)

Four new money questions, `subject=money` first, Japan then China.

- **New in the passes** (leads): Edo's great bridge at 1 or 2 mon, warriors free, 1726-1791; a pass handed in for 32 mon; two long
  criminal examinations at Edo, 241 and 500 ryo; for China the scribe's, the litigation master's and the clerks' fees; shares of rice
  brokers, bathhouses, barbers and village brewers; Osaka's thank-silver by guild; the sake dues of 1371, 1697 and 1802; brokers' licenses by
  grade; the code's fines; China's table for buying off a sentence; service paid in silver at Edo and Kyoto; province levies; two Sakai houses' levies in a year.
- **Tested first**: everything read from machine text; years guessed from an animal year; what is a fee by law, a valuation, a sum in a
  criminal case or a story; shares worked by dividing a guild's due.
- **The passes' SILENTs stand unless S1 finds the source**: women's barrier passes; a headman's or a domain's fee for a pass; a fee on a
  traveler in China; a short or local suit in Japan, with the scribe's and the suit broker's fees; a pawnbroker's share; an inn's dues; the ward
  levies of China's great cities as sums.
- **Not answered here** (FR-009, acceptance scenario 6): ferries (504's), boats' dues and river tolls (#41's), the rice brokers' trade (#50's).
- **Splits**: Q3 and Q4 along Japan and China, or along their parts, are expected (a GUESS from the pass files' sizes).

## D3 - #37, repairs and upkeep (US2; FR-001 to FR-012)

Four new money questions, `subject=money` first, Japan then China.

- **New in the first pass** (leads): the shogunate's repair schedule of 1751 in carpenter-days, by the piece and by the tsubo; Edo's
  itemized repair bills; the Hama garden's yearly weeding and a stretch of its pond dredged, 1727; walls and roofs by the tsubo; mats
  re-covered and shoji re-papered, 1837; repair as a share of a rental lot's price.
- **Tested first**: everything read from machine text; two bills whose lines do not add up; the official standard of days against days
  worked; an estimate, a bid and a receipt each as what it is; 1871, outside the window.
- **The three jobs of the GM's example** (FR-012): a gazebo or pagoda, a pond, courtyard walls, a verdict each, the nearest named where a job has no figure.
- **Not answered here**: what stone, tile, lime or timber cost by itself is #46's.

## D4 - #38, services in a town (US3; FR-001 to FR-011, FR-013)

Four new money questions, `subject=money` first, Japan then China.

- **New in the first pass** (leads): medicine by the packet, 1711-1841; the bath's fee from the 1640s to 1866; hair dressed, men's and
  women's; the masseur's 48 mon; two prices of sewing; the pawn scale of 1701 and its cuts of 1842; rates to samurai on stipends; China's cap and
  Fuzhou's pawnshops.
- **Tested first**: everything read from machine text; Dutch-style doctors' house calls, printed two ways; Canton's pawn rates, which rise
  with the sum; what a pledge's "5 and 6 mon" of 1459 is counted on; a cap against a rate charged.
- **Q4 is answered whole here** (FR-013); diagram#50 cites it. What #50 alone asks is a lead in the handoff.
- **The midwife's fee is this feature's** (506's question on a birth names it so): what its passes met is in 506's handoff under `FOR #38:`.

## D5 - The hits of the record and of the canon

- The spec's three searches of the record returned 96, 121 and 50 questions (observed 2026-12-22, method: acceptance scenario 5's greps).
  Each write session sorts its own list, with the money questions written since, as held (it gives a figure the issue asks) or a false hit, in
  its handoff. A held one is named by file in the question it bears on. What the spec marks SILENCE is searched and answered here.
- The canon search the spec asks of the plan is `passes/canon-search.md`: its commands' terms, every hit on the thing by its line, and the
  kinds of the false ones.

## D6 - The queues

- **One an issue, each a write session, its continuations, then a check session**: A (#36: `s1-write.md`, `c1-check.md`), B (#37:
  `s2-write.md`, `c2-check.md`), C (#38: `s3-write.md`, `c3-check.md`). What all share is `briefs/shared.md`; what is brought up to date at
  launch, with which queues are READY, is `briefs/launch.md`.
- **Side by side**: any free page tree, in any order or at once, beside the queues of 488, 504 and 506. No page is written by two: each
  writes only its own new questions, numbered by `make reserve`, and its own handoff and checks file; a standing page is never corrected by a
  queue: what a source says against it goes in the handoff (D8). One archive search on the machine at a time (`shared.md`, section 1).
- **The key cap sends work on, by design**: each brief ranks its sources and says what its continuations take. The checks run after the
  last continuation.

## D7 - The implementation check, the replies and the canon

- Each write session puts its lines for `implementation-check.md` in its handoff; T09 joins them into the one file, since three trees would
  each create it, and runs `make impl-check F=507` (FR-005).
- One reply an issue after its own queue lands (FR-002), from the handoff and the landed questions: each part and figure with its
  fragment file, verdict and what is still open, a search still owed among it; the periods and classes found and empty.
- A contradiction of the canon goes in the reply and to the GM through `escalation-check`; nothing edits the canon.

## D8 - The standing pages, two tasks of their own (T07, T08)

FR-003 names new questions only; both tasks follow the project's rule that a defect found in the work at hand is mended. The coordinating
session ruled that a correction of a standing page is a task of its own, its source read first, and no queue's work.

- **T07, 0315's bath**: 0315 says an order of 1841 set the adult's bath at 8 mon, as a magazine reports the *Morisada manko*. The first pass
  on #38 read, in machine text only, the trade's own handbook of 1851 (NDL 2539997, koma 25-28): 8 for adults and 6 for children until 1842,
  then 6 for all in 1843. The task reads both on the page, with Morisada's own (NDL 2592411, koma 13), and writes what they bear; where they
  disagree both stand. It may turn out that 0315 needs no change. It holds 0315 alone, so it waits for no queue.
- **T08, the silences**: standing questions that say no price was found for a thing the new questions ask: 0256 (roofs of cypress bark and
  of shingle), 0261 (the sewing of a kimono), 0264 (Mino paper, met only as shoji re-papered), 0268 (red or black finishes), 0307 (what a
  suit inn or broker charged to write a plaint). After all three queues, so that each page changes, and its checks run, once.
  - Only where a landed new question GIVES the figure: the standing sentence keeps what it found and points to the new question's file. A
    figure for a neighboring thing (a mausoleum's lacquer, a board base under tiles) mends no silence. A silence the new questions also keep is
    left as it stands. No figure is written twice (FR-009), and no other sentence moves.
  - What the handoffs leave under `FOR A CORRECTION TASK:`, on any other page, the coordinating session makes a task of its own.
