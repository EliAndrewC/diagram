<!-- Part 1 of specs/506-money-funerals-weddings-rites/plan.md: its decisions D1 to D7, whole and in order; plan.md lists every part -->

## D1 - The search passes, and the archive searches they are owed

Two passes an issue, copied whole into `passes/` (`passes/index.md`): `a-death-` and `a2-death-` (#34), `b-life-` and `b2-life-` (#35). The
second of each was given the first's empty cells.

- **Web only.** The coordinating session put archive searches on hold on 2026-12-22, the container out of memory; no pass ran one, and
  none scanned the archive's text. The record itself was grepped.
- **The session's ruling** (the coordinating session, later that day): the hold is lifted for running queues. The nine searches are the
  queues' OWN FIRST JOB, five for A and four for B, one at a time across every tree under the shared lock; one killed for memory stays owed.
- **So every SILENT and NOT ATTESTED is PROVISIONAL** until its question's search has run: the write session settles it by the result, or
  marks it in the handoff, and the reply names a search still owed under "what is still open". Neither the plan nor a queue's start waits.
- **Where the state stands**: `briefs/launch.md` holds the hold's state and each search's command, its words set right (the passes joined
  alternatives with `|`, which the search reads as all required); each queue records its own results in its own handoff, so that no file is
  written by both. The plan holds no copy of that state.

## D2 - #34, what a death cost (US1; FR-001 to FR-010)

Four new money questions, `subject=money` first, Japan then China.

- **New in the passes** (leads): an Osaka academy's funeral accounts of 1785, 1803 and 1804, item by item; what a temple west of Edo took
  for funerals, names and anniversaries, 1785-1814, and its income to 1841; an Aki farmer's tariff; a Kaga accountant's funerals of 1849-1852;
  Kyoto's fees for bier and grave, 1398-1704; grave filling by class at Uji and Yamada, 1650; a mason's day, 1649; the coin a Hitachi
  household gave its temple, 1745, and the parishioners' share of temple income, 1776; for China Beijing's county accounts of 1586-1593,
  burial societies, Shanghai's charity account of 1844 and Huizhou's of 1849.
- **Tested first**: every table read from machine text; shares worked by the pass; the temple's takings against the household's spending;
  Tamamuro's two figures for one burden; the figures that came through a student's paper, a web digest or a reader's table; the list of
  Basho's funeral, a forgery's, never used.
- **The passes' SILENTs stand unless S1 finds the source**: the whole funeral of a poor commoner, a headman or a great house, and any
  before 1700; Edo's and Osaka's cremation fee; the tub coffin; a household's cut gravestone; Obon and equinox gifts per household; dues by
  class in one parish; the rebuilding levy.
- **Canon** (acceptance scenario 4): the issue's stone lanterns; the lines `passes/canon-search.md` sorts as on the thing.
- **Splits**: Q1 and Q2 along Japan and China are expected (a GUESS from the pass files' sizes).

## D3 - #35, what a life's rites cost (US2; FR-001 to FR-010)

Four new money questions, `subject=money` first, Japan then China.

- **New in the passes** (leads): an Osaka fish wholesaler's wedding of 1827, part by part; a Kofu farmer's of 1829; a great Edo
  merchant's two sons married out, 1863; what brides paid the village youths by the goods they brought, 1763 and 1816; bannermen's dowries of
  15 to 60 ryo; a Kawachi farm's spending in the years two daughters married; a court noble's coming-of-age, 1553; the gifts at a
  foot-soldier's rites, 1832-1857; an Owari ascetic's prayer fees, 1775-1845; Nara's rites paid in rice, 1566-1592; Edo diviners' fees, from
  24 mon to 2 shu; for China bride-price, 1736-1896, and Fuzhou's diviners.
- **Tested first**: which family paid, where the pass or an article guesses it; everything read from machine text; dates the pass read into
  a source; gifts received, fees to the youths, ceilings and customs told in 1880 against what a household spent; novels, a play and a story,
  named as that.
- **The share of a year's income** (Q2) is SILENT for Japan in both passes: the Kawachi farm gives a share of SPENDING, by this project's
  arithmetic, and stands as the nearest.
- **The passes' SILENTs stand unless S2 finds the source**: a poor commoner's wedding by total; a domain samurai's; a fee to marry; a great
  merchant's daughter; a commoner's coming-of-age; naming and the first shrine visit; the sixtieth birthday; a pocket amulet; a great
  temple's prayer; China's prices before 1850 outside novels.
- **Not answered here** (FR-009): the midwife's fee is diagram#38 Q1's; what the passes met of it goes in the handoff under `FOR #38:`.
- **Canon** (acceptance scenario 4): the issue names none; the lines `passes/canon-search.md` sorts as on the thing.
- **Splits**: Q1 and Q4 along Japan and China, or along their rites, are expected (a GUESS from the pass files' sizes).

## D4 - The hits of the record and of the canon

- The spec's two searches of the record returned 85 and 96 questions (observed 2026-12-22, method: acceptance scenario 5's greps). Each write
  session sorts its own list, with the money questions written since, as held (it gives a figure the issue asks) or a false hit, in its
  handoff. A held one is named by file in the question it bears on. What the spec marks SILENCE is searched and answered here.
- The canon search the spec asks of the plan is `passes/canon-search.md`: its two commands' terms, every hit's line, and each sorted as on
  the thing (97 and 170 lines hit; observed 2026-12-22, method: the same terms run over the four files of `/host-l7r-repo/setting/`).

## D5 - The queues

- **One an issue, each a write session, its continuations, then a check session**: A (#34: `s1-write.md`, `c1-check.md`), B (#35:
  `s2-write.md`, `c2-check.md`). What all four share is `briefs/shared.md`; what is brought up to date at launch is `briefs/launch.md` (the tree
  in place of `@TREE@`; which tree holds which questions; the state of D1's searches).
- **Side by side**: any free page tree, in either order or at once, beside the queues of 488 and 504. No page is written by both: each
  writes only its own new questions, numbered by `make reserve`, and its own handoff and checks file; a registry entry or page that stands
  is cited and not edited; what a source says against a standing page goes in the handoff (D7). One archive search on the machine at a time
  (`shared.md`, section 1).
- **The key cap sends work on, by design**: the new sources of each issue pass ten (Technical Context), so each brief ranks them and says
  what its continuations take. The checks run after the last continuation.

## D6 - The implementation check, the replies and the canon

- Each write session puts its lines for `implementation-check.md` in its handoff; T06 joins them into the one file, since two trees would
  each create it, and runs `make impl-check F=506` (FR-005).
- One reply an issue after its own queue lands (FR-002), from the handoff and the landed questions: each part and figure with its
  fragment file, verdict and what is still open, a search still owed among it; the periods and classes found and empty.
- A contradiction of the canon goes in the reply and to the GM through `escalation-check`; nothing edits the canon.

## D7 - The standing silences, a task of their own (T05)

Four standing questions say that nothing was found for a thing the passes now have a lead on, or that the new questions ask again:

- **0269**, "No day wage of a mason was found": the passes have Tottori's of 1649, a lord's work with tools and board found by the mason.
- **0274**, "No price for one amulet or talisman was found": the passes have an offering to an agent (1822, 1831) and one talisman at 12 mon, as
  remembered in 1913. Each stands as what it is.
- **0271** (perpetual memorial, a shroud, a rite to pacify an angry spirit) and **0258** (depositing remains at a temple): no pass has a figure;
  they change only where a queue finds one.

FR-003 names new questions only; this follows the project's rule that a defect found in the work at hand is mended. The coordinating
session ruled that a correction of a standing page is a task of its own, its source read first, and no queue's work.

- **The source first**: T05 reads the page behind the figure (on its image where it is a scan) before the sentence changes. Where it does not
  bear the figure, the question is left as it is and the task's handoff says so.
- **Only where a landed new question gives the figure**: the standing sentence keeps what it found and points to the new question's file. A
  silence the new questions also keep is left as it stands. No figure is written twice (FR-009), and no other sentence of the four moves.
- **After both queues**, so that each page changes, and its checks run, once. It takes the lines both handoffs and checks files leave under
  `FOR T05:`. What they leave under `FOR A CORRECTION TASK:`, on any other page, the coordinating session makes a task of its own.
