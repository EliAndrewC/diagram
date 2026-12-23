<!-- Part 1 of specs/518-money-pilgrimage-medicine-and-pleasure-quarters/plan.md: its decisions D1 to D7, whole and in order; plan.md lists every part -->

## D1 - The search sessions, and the archive searches they are owed

Each queue opens with a search session (`p1-search.md`, `p2-search.md`, `p3-search.md`) that runs one search pass a question and copies it whole
into `passes/`: `a-road-` (#56), `b-medicine-` (#57), `c-quarters-` (#58). Features 515 and 517 ran theirs before their plans; here each
queue runs its own, so that three queues can start at once.

- **What it leaves**: a file or more a question, and one file of searches run, pages unreadable, leads, ranked sources with the keys they
  stand under or are held under, and traps. The write briefs send their sessions to those files.
- **It cites nothing and writes no question**, and reserves no number and no key.
- **Archive searches owed, all twelve**: 518a-1 to 518a-4, 518b-1 to 518b-4, 518c-1 to 518c-4.
- **The hold** (the coordinating session, 2026-12-22): ON since the container's memory filled. No session of this feature runs one while it
  is ON; the hold's state and each command are in `briefs/launch.md`. A grep of the record's questions and registry stands in.
- **So a SILENT or NOT ATTESTED is PROVISIONAL** until its search has run, and the reply names it under "what is still open".
- **Machine text of a page image** is read on the image before it is cited.

## D2 - #56, pilgrimage (US1; FR-001 to FR-003, FR-006 to FR-012)

Four new questions in two write sessions, S1 (Q1, Q2) and S2 (Q3, Q4).

- **Held already, by file**: 0259, 0386, 0403, 0260, 0383 (the parts of a day); 0274, 0428, 0394, 0258 (an agent's round, a talisman at the
  door, a prayer); 0233 (clubs named). Not landed: 0523, 0497, 0498.
- **The nearest leads** come from feature 517: a historian's table of commoners' diaries on the road to Ise, among them one whole journey of
  35,771 mon (1845), and a farmer of Echigo's diary of 1840. Both stand as keys in `pages6`, taken for sandals alone.
- **Tested first**: whether a total holds gifts, amulets and a club's money; whether counts of a hundred mean 96 mon or 100.

## D3 - #57, medicines (US2; FR-001 to FR-003, FR-006 to FR-011, FR-013)

Four new questions in two write sessions, S3 (Q1, Q2) and S4 (Q3, Q4).

- **Held already, by file**: 0473, 0342, 0345 (drugs by weight, China's above all). Not landed: 0495, 0497, 0516, 0521 (packets, a moxa
  sitting, a massage, a needle doctor's fee, a household's year at Huizhou).
- **#57 stands closest to a feature still in its page tree** (507, `pages10`): its questions are named, never written again. What they hold on
  a week's course is a Dutch-style doctor's; the ordinary doctor's is this feature's.
- **Tested first**: a momme of weight against a monme of silver; a peddler's ledger of debts against money received.

## D4 - #58, gambling and the pleasure quarters (US3; FR-001 to FR-003, FR-006 to FR-011, FR-014)

Four new questions in two write sessions, S5 (Q1, Q2) and S6 (Q3, Q4).

- **Held already, by file**: 0406 (the fines), 0212 (the quarters as places), 0482 (service against a debt), 0382, 0384, 0415.
- **Beside feature 517's queue C**, which writes the geisha's fee and the banquet from some of the same books (Morisada's books 21 and 22, De
  Becker, *Qingbai leichao*): a courtesan's price is this feature's, an entertainer's is 517's, and a key either holds is never made twice (D5).
- **Economic history** (FR-014): sums, terms, law and debt.
- **Tested first**: a guide's asking price against a sum paid; a tale of a famous buy-out against a document; an advance against what the family
  kept.

## D5 - The searches' hits, and what waits on other features

Acceptance scenario 5's searches list the questions to sort (observed 2026-12-23, method: the script written there, over every page tree).
Each write session sorts its own list, with the questions written since, as held (it gives a figure the issue asks) or a false hit, in its
handoff. A held one is named by file in the question it bears on.

Questions other features had written and not landed (0495, 0497, 0498, 0505, 0511, 0516, 0521, 0522, 0523) are named by file where the base
holds them when a queue here writes; where it does not, that goes under `WAITS ON:`. So does a source whose key another tree is defining. T04
(#56, after queue A), T06 (#57, after B) and T08 (#58, after C) each write in their own issue's parts, waiting only for the files and keys
those lines name; what such a file is silent on, or one that will not land, is searched and answered here (FR-009). None waits on another's.

## D6 - The queues

- **Three, one an issue, one landing each** (FR-004): A (#56: `p1-search.md`, `s1-write.md`, `s2-write.md`, `c1-check.md`), B (#57:
  `p2-search.md`, `s3-write.md`, `s4-write.md`, `c2-check.md`), C (#58: `p3-search.md`, `s5-write.md`, `s6-write.md`, `c3-check.md`). Three
  because three page trees stood free and the issues share almost no source. What all share is `briefs/shared.md`; what is filled in at
  launch, `briefs/launch.md`.
- **All at once, in the page trees `briefs/launch.md` names**: none waits on another. A source two of them want is taken by the queue whose
  brief names it; the other uses it once it has landed, or leaves the part under `WAITS ON:`.
- **No page is written by two of them**: each writes its own new questions, passes, handoff and checks file; a standing page's fault goes
  under `FOR A CORRECTION TASK:`.
- **The key cap sends work on, by design**: a pass ranks its sources and the write session says what its continuations take. The checks run
  after the last.

## D7 - The implementation check, the replies and the canon

- Each write session puts its lines for `implementation-check.md` in its handoff; T10 joins them into the one file, since three trees
  would each create it, and runs `make impl-check F=518` (FR-005).
- One reply an issue (FR-002): #56 after A and T04, #57 after B and T06, #58 after C and T08, from the handoffs and the landed questions:
  each part and figure with its fragment file, verdict and what is still open, a search still owed among it, and what was found empty.
- Every reply says that the prices are the history's own money beside the laborer's day, for gm-assistant to convert. The reply on #58 says
  that the setting makes prostitution illegal where the issue speaks of licensed quarters.
- The canon is quoted in the replies alone. A contradiction of it goes in the reply and to the GM through `escalation-check`; nothing edits
  the canon.
