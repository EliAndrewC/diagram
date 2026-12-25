<!-- Part 1 of specs/520-money-martial-arts-learning-and-printing/plan.md: its decisions D1 to D7, whole and in order; plan.md lists every part -->

## D1 - The search sessions, and the archive searches they are owed

Each queue opens with a search session (`p1-search.md`, `p2-search.md`, `p3-search.md`) that runs one search pass a question and copies it whole
into `passes/`: `a-arms-` (#59), `b-arts-` (#60), `c-writing-` (#61), as feature 518's queues did.

- **What it leaves**: a file or more a question, and one file of searches run, pages unreadable, leads, ranked sources with the keys they
  stand under or are held under, and traps. The write briefs send their sessions to those files.
- **It cites nothing and writes no question**, and reserves no number and no key.
- **Archive searches owed, all twelve**: 520a-1 to 520a-4, 520b-1 to 520b-4, 520c-1 to 520c-4.
- **The hold** (the coordinating session, 2026-12-22): ON since the container's memory filled. No session of this feature runs one while it
  is ON; the hold's state and each command are in `briefs/launch.md`. A grep of the record's questions and registry stands in.
- **So a SILENT or NOT ATTESTED is PROVISIONAL** until its search has run, and the reply names it under "what is still open".
- **Machine text of a page image** is read on the image before it is cited.

## D2 - #59, martial training and sword care (US1; FR-001 to FR-003, FR-006 to FR-012)

Four new questions in two write sessions, S1 (Q1, Q2) and S2 (Q3, Q4).

- **Held already, by file**: 0374 holds most of what is known of a polish and a mounting (1662, 1665, 1763, 1814, 1840): Q3 names it and writes
  what it lacks. 0375 and 0376 hold new and used armor. 0165 and 0166 hold the halls; 0165 says that no page read gives a monthly fee.
- **The nearest leads**: the register of 1665 behind 0374 lists polishers' fees in several steps, of which 0374 took one; two standing uncited
  pages on Edo's sword halls as a business; the village halls of the Tama valley, whose patrons kept papers.
- **Tested first**: whether those steps are grades or lengths; whether a grade's fee is a period paper's or a modern school's word.

## D3 - #60, arts and learning (US2; FR-001 to FR-003, FR-006 to FR-011, FR-013)

Four new questions in two write sessions, S3 (Q1, Q2) and S4 (Q3, Q4).

- **Held already, by file**: 0367 (writing schools and China's tutors), 0271 (Zheng Banqiao's list of 1759). Not landed: 0518 (`pages3`, doors
  re-papered). Nothing on a head school or a mounter.
- **The nearest leads**: Morisada on teachers of shamisen; the standard history of the head schools; `tao-2025-runli`, standing, which names a
  Chinese list of 1629.
- **Tested first**: a month's fee against a gift at the seasons; a rank bought in the blind musicians' guild against a pupil's license; a price
  list against a sum paid.

## D4 - #61, writing and printing (US3; FR-001 to FR-003, FR-006 to FR-011, FR-014)

Four new questions in two write sessions, S5 (Q1, Q2) and S6 (Q3, Q4).

- **Held already, by file**: 0264 (paper by the sheet and ink by weight, Beijing 1736), 0305 (books sold, lent and copied), 0307 (scribes of legal
  papers), 0430 (a lawful scribe's fee for a complaint). Not landed: 0497 (`pages10`, a letter written).
- **The nearest leads stand in the registry**: `sato-1994-bakin-junpitsuryo` and `chow-2010-mingqing-book-prices` hold what blocks and printing
  cost and were cited for sale prices alone; `shen-bang-wanshu-zaji` itemizes the supplies of examinations at Beijing in 1593.
- **Two keys of other trees** hold Nara's scripture-copying office of the 700s (tools and copyists' pay): D5.
- **Tested first**: characters to a leaf, before a rate by the hundred characters becomes one by the leaf; a double-faced block.

## D5 - The searches' hits, and what waits on other features

The write briefs list each question's search and its hits (observed 2026-12-23, method: a script over the visible text of the questions of
every page tree). Each write session sorts its own list, with the questions written since, as held (it gives a figure the issue asks) or a
false hit, in its handoff. A held one is named by file in the question it bears on.

Questions other features had written and not landed (0497, 0511, 0515, 0518) are named by file where the base holds them when a queue here
writes; where it does not, that goes under `WAITS ON:`. So does a source whose key another tree is defining. T04 (#59, after queue A), T06
(#60, after B) and T08 (#61, after C) each write in their own issue's parts, waiting only for the files and keys those lines name; what such a
file is silent on, or one that will not land, is searched and answered here (FR-009). None waits on another's.

## D6 - The queues

- **Three, one an issue, one landing each** (FR-004): A (#59: `p1-search.md`, `s1-write.md`, `s2-write.md`, `c1-check.md`), B (#60:
  `p2-search.md`, `s3-write.md`, `s4-write.md`, `c2-check.md`), C (#61: `p3-search.md`, `s5-write.md`, `s6-write.md`, `c3-check.md`). Three
  because the issues share almost no source. What all share is `briefs/shared.md`; what is filled in at launch, `briefs/launch.md`.
- **A at once, B and C as page trees come free**: none waits on another. A source two of them want is taken by the queue whose
  brief names it; the other uses it once it has landed, or leaves the part under `WAITS ON:`.
- **No page is written by two of them**: each writes its own new questions, passes, handoff and checks file; a standing page's fault goes
  under `FOR A CORRECTION TASK:`.
- **The key cap sends work on, by design**: a pass ranks its sources and the write session says what its continuations take. The checks run
  after the last.

## D7 - The implementation check, the replies and the canon

- Each write session puts its lines for `implementation-check.md` in its handoff; T10 joins them into the one file, since three trees
  would each create it, and runs `make impl-check F=520` (FR-005).
- One reply an issue (FR-002): #59 after A and T04, #60 after B and T06, #61 after C and T08, from the handoffs and the landed questions:
  each part and figure with its fragment file, verdict and what is still open, a search still owed among it, and what was found empty.
- Every reply says that the prices are the history's own money beside the laborer's day, for gm-assistant to convert.
- The canon is quoted in the replies alone. A contradiction of it goes in the reply and to the GM through `escalation-check`; nothing edits
  the canon.
