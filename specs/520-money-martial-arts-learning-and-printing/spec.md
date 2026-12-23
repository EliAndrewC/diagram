# Feature 520: money research - martial training (diagram#59), arts and learning (diagram#60), writing and printing (diagram#61)

**Feature Branch**: none (main, in a paperwork tree)

**Created**: 2026-12-23

**Status**: Draft

**Affects**: research record

**Approved**: the GM, 2026-12-22, "just kind of do those issues as they come up and as you have research slots for them"

The GM asked this project to "keep an eye out for new GitHub issues being filed that are about more research for you to do" and to do them
as they come (`request.md`, "2026-12-22, about 10:20 AM Eastern"). The three issues were filed that day. The grouping is the session's, not
the GM's: the three oldest that no feature served, one queue each.

**Input**: `request.md` (issues #59, #60 and #61 verbatim) alone. The search passes follow this spec; which sources they try and what they
read are the plan's, and this spec holds no verdict.

## Why

Three requests from gm-assistant's money skill:

- **#59, martial training and sword care** (four questions): entering a school and tuition; licenses; sword care; armor upkeep. The issue: "#30 prices swords and armor new; nothing prices
  learning to use them or keeping them. A samurai campaign meets both constantly."
- **#60, arts and learning** (four questions): lessons; the head schools' licenses; commissions; mounting. The issue: "The ledger has temple-school (terakoya) fees (#28) and nothing
  above them. Courtiers and samurai in the setting study the arts and give art as gifts."
- **#61, writing and printing** (four questions): writing tools; seals; a woodblock edition; copying. The issue: "The GM asked what copying a book costs. #19 asked books bought,
  borrowed and copied, and the clerk's day (wage-clerk-day) is in the ledger; this finishes the writing trade."

The GM's own words of 2026-12-22 (dictated), and where each is met:

| The GM's words | Met by |
|---|---|
| "if we just, like, thought about any given aspect of daily life, then there's probably a lot of questions" | Q1 to Q4 of each issue |
| "new research tasks that we can throw out that really do represent things that we are likely to encounter in our setting and, like, in my game" | Q1 to Q4 of each issue |

The nails, the seamstress and the torn clothing of the same words are diagram#52's (feature 515) and diagram#51's (feature 514), and not
this feature's.

This feature records only the history. No code, map or canon changes.

## User Scenarios & Testing

In its own parts, under the 20,000-byte md-size bar:

- [`spec/01-user-scenarios.md`](spec/01-user-scenarios.md): the three stories, one an issue, each question restated.
- [`spec/02-acceptance-and-edge-cases.md`](spec/02-acceptance-and-edge-cases.md): the acceptance scenarios all share, the canon, the
  neighbors, the searches, and the edge cases.

## Requirements

- **FR-001**: Every part and every figure of each issue gets, in the reply on that issue, its fragment file, its verdict and what is still
  open (`research/money-requests.md`, "An answer returns").
- **FR-002**: One reply an issue, posted on that issue, so each is verified and closed on its own; gm-assistant, the asker, closes it, and
  this project never does (`research/money-requests.md`). An issue whose questions are written is answered without waiting for the others'
  (this spec's choice, as 518's).
- **FR-003**: The findings are written into the record under the citation rules (`research/CLAUDE.md`), in new money questions tagged with
  `subject=money` first and no drawing page, and checked by the record checks the change owes (`research/record-checks.md`; `make
  record-owed` names them). This spec's choice: one new question for each of the issues' twelve questions; one that does not fit under the
  20,000-byte prose cap splits along Japan and China, or along the things its question names, and no finding is trimmed to fit.
  Comparative figures stand in none of the twelve (FR-011).
- **FR-004**: Three queues, one an issue (this spec's choice), each with its search first, then two write sessions of two questions. A
  write session writes at most four questions, a comparative one counted among them, and ten new registry keys (`research/CLAUDE.md`); what
  does not fit goes to a continuation session.
- **FR-005**: The feature closes with `make impl-check F=520`. No code decides any of these figures: each new question has its line in
  `implementation-check.md` (`- NNNN: no code implements it - consumed by gm-assistant's money skill; searched: grep -rnIiE '<the
  question's terms>' l7r pool`), the grep run in the write session.
- **FR-006**: A nearest figure is not an answer: each verdict is one of the four; a figure the record holds only a nearest for is SILENT,
  the nearest and the leads not tried named under "what is still open".
- **FR-007**: Findings state the history as found. No fragment says what a lesson, a polish or a carved leaf costs in Rokugan; no code, map
  or canon file changes.
- **FR-008**: "each figure beside the same place and period's day wages (0250, 0275), so it converts at the laborer-day" (all three
  issues): each sum of money stands beside the same place and period's day wage, the wage's source said (acceptance scenario 2 gives the
  one exception, a wage not found). Two sources that disagree are both given; a figure from one source only says so.
- **FR-009**: What another question of the record already answers is answered BY REFERENCE, its file named with the figure it holds, and is
  neither searched nor written twice. The overlaps are listed in acceptance scenario 5, among them questions that other features have
  written and that have not landed: an answer by reference waits until the file it names exists on the queue's base, and if that file does
  not land, or is silent on the part, this feature searches and answers the part itself.
- **FR-010**: Each question gives "the range, how it varied by place, period and grade" (all three issues): its figures by period AND by
  place, AND by grade, art, material, standing and size as the source grades them, in the question's own "Region order". That order is
  Japan, then China, but for #61 Q4: "China first (copying by the character), then Japan." #59 Q2 to Q4 and #60 Q2 name Japan alone, while
  each issue's opening asks "Ming/Qing China as comparison": for those four, what is found for China stands after Japan, and none found
  there is said and is no gap. The periods: Japan's seventeenth century, eighteenth, and 1800 to the Restoration, and earlier where a
  figure survives; China's Ming and Qing by the source's own date. A period, place, grade or kind for which nothing is found is named as
  empty in the question and in the reply.
- **FR-011**: A figure or custom from another society (Europe, Korea) goes in a question of its own, beside the twelve, tagged
  `subject=comparative,money`, each source carrying the kind `comparative` (`research/CLAUDE.md`, "Comparative money sources"). The issues'
  own words ("other pre-modern cases welcome as labeled comparative") are the asking that rule requires. The issue's own question names the
  comparative question by file, cites none of its sources and holds no comparative block. A comparative figure carries no verdict and lifts
  none. Such figures are "welcome", not owed: none found is no gap in an answer.
- **FR-012**: What training and upkeep cost (#59). The entrance gift, the monthly fee, the gifts at the seasons and the hall's dues are
  apart, "in a city dojo and a domain school". A license is given grade by grade as the school names its grades, with what each sum held
  ("the certificate, the gifts to the master, the banquet"). Polishing is given "by blade quality", and a new mounting by its parts
  ("scabbard, hilt wrapping, guard fitted"). "how often was it needed" is answered by a source that states an interval, or by dated repairs
  of the SAME suit; an interval worked here is this project's arithmetic, both ends shown.
- **FR-013**: What the arts cost (#60). A month's lesson is given for each art the issue names, apart from entry and "the gifts expected at
  the seasons". A head school's license is given by art and grade, with "how much reached the head of the school" as a share a source gives
  or an arithmetic shown. A commission says "the artist's standing" as its source gives it, the size and the format. A mounting is given
  "by size and grade", with whether silk and paper were in it.
- **FR-014**: What writing and printing cost (#61). A tool says its grade; a seal its material, with the stone's price and the carving's
  apart; an edition's carving per leaf, printing and binding per copy, each as the source has it, and the sum "for a book of thirty
  leaves" worked from them where no source gives one. Copying is given "by the thousand characters, or per volume, in a city and at a
  temple", with "how fast did one write" as characters or leaves a day; a rate by the leaf turned into characters shows both ends.

## Success Criteria

- **SC-001** (FR-001, FR-002, FR-006, FR-009 to FR-014): each of #59, #60 and #61 has one reply on it in which every part and figure
  carries a fragment file, a verdict and what is still open, and which says which periods, places, grades and kinds hold a figure and which
  are empty.
- **SC-002** (FR-003, FR-004, FR-005): `make record-owed` shows no unanswered unit for the touched questions at landing, no write session
  writes more than four questions or ten new registry keys (its brief and its reservations), and `make impl-check F=520` reports nothing
  missing.
- **SC-003** (FR-007, FR-008, FR-011): every sum of money in the new questions has its day wage beside it or, where none of
  that place and period was found, says so and has the nearest beside it (acceptance scenario 2's one exception); no fragment prices
  anything in Rokugan; and no question without the tag `comparative` cites a source of that kind, as `make record` and the check rounds
  read them.

## Review history

- 2026-12-23, round 1: CHANGES REQUIRED, 6 items, all in the lists of what the record and the canon hold (the canon's sword, armor and
  equipment upkeep; its scribes and licensed copying; a historical note taken for canon; 0430's scribe fees; two sources unnamed; two
  figures misstated), applied.
- 2026-12-23, round 2: FAITHFUL (153ba5cc16).

## Assumptions

- Which sources the passes try is the plan's choice; a lead still unreadable after one try is named as open.
- The three issues share this one feature, as `request.md` holds them; each issue's reply stands alone (FR-002).
