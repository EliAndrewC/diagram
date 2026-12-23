# Feature 518: money research - pilgrimage (diagram#56), medicines (diagram#57), gambling and the pleasure quarters (diagram#58)

**Feature Branch**: none (main, in a paperwork tree)

**Created**: 2026-12-23

**Status**: Draft

**Affects**: research record

**Approved**: the GM, 2026-12-22, "just kind of do those issues as they come up and as you have research slots for them"

The GM asked this project to "keep an eye out for new GitHub issues being filed that are about more research for you to do" and to do them
as they come (`request.md`, "2026-12-22, about 10:20 AM Eastern"). The three issues were filed that day. The grouping is the session's, not
the GM's: the three oldest that no feature served, one queue each.

**Input**: `request.md` (issues #56, #57 and #58 verbatim) alone. The search passes follow this spec; which sources they try and what they
read are the plan's, and this spec holds no verdict.

## Why

Three requests from gm-assistant's money skill:

- **#56, pilgrimage and travel budgets** (four questions): a day on the road; a whole pilgrimage; at the shrine; pilgrimage clubs. The
  issue: "The ledger prices the parts of travel (inns, post horses, porters, #33's carriers); no figure gives a whole trip."
- **#57, medicines and remedies** (four questions): patent and household medicines; ginseng and imported drugs; moxa, acupuncture and
  massage; a course of a physician's medicine. The issue: "#38 asks the physician's and midwife's fees; it does not ask the drugs. Medicine
  is a frequent purchase in play (wounds, sickness, poison)."
- **#58, gambling and the pleasure quarters** (four questions): gambling; courtesans' fees by rank; buying out a contract; indenture. The
  issue: "The setting's towns have gambling dens and licensed quarters, and both turn up in play (debts, rescues, informants); no figure
  prices them. Asked as economic history."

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
  (this spec's choice, as 517's).
- **FR-003**: The findings are written into the record under the citation rules (`research/CLAUDE.md`), in new money questions tagged with
  `subject=money` first and no drawing page, and checked by the record checks the change owes (`research/record-checks.md`; `make
  record-owed` names them). This spec's choice: one new question for each of the issues' twelve questions; one that does not fit under the
  20,000-byte prose cap splits along Japan and China, or along the things its question names, and no finding is trimmed to fit.
  Comparative figures stand in none of the twelve (FR-011).
- **FR-004**: Three queues, one an issue (this spec's choice), each with its search first, then two write sessions of two questions. A
  write session writes at most four questions, a comparative one counted among them, and ten new registry keys (`research/CLAUDE.md`); what
  does not fit goes to a continuation session.
- **FR-005**: The feature closes with `make impl-check F=518`. No code decides any of these figures: each new question has its line in
  `implementation-check.md` (`- NNNN: no code implements it - consumed by gm-assistant's money skill; searched: grep -rnIiE '<the
  question's terms>' l7r pool`), the grep run in the write session.
- **FR-006**: A nearest figure is not an answer: each verdict is one of the four; a figure the record holds only a nearest for is SILENT,
  the nearest and the leads not tried named under "what is still open".
- **FR-007**: Findings state the history as found. No fragment says what a pilgrimage, a packet of medicine or an evening costs in Rokugan;
  no code, map or canon file changes.
- **FR-008**: "each figure beside the same place and period's day wages (0250, 0275), so it converts at the laborer-day" (all three
  issues): each sum of money stands beside the same place and period's day wage, the wage's source said (acceptance scenario 2 gives the
  one exception, a wage not found). Two sources that disagree are both given; a figure from one source only says so.
- **FR-009**: What another question of the record already answers is answered BY REFERENCE, its file named with the figure it holds, and is
  neither searched nor written twice. The overlaps are listed in acceptance scenario 5, among them questions that other features have
  written and that have not landed: an answer by reference waits until the file it names exists on the queue's base, and if that file does
  not land, or is silent on the part, this feature searches and answers the part itself.
- **FR-010**: Each question gives "the range, how it varied by place, period and grade" (all three issues): its figures by period AND by
  place, AND by grade, rank, class and kind as the source grades them, in the question's own "Region order": Japan first, then China. China in #56
  Q1 is "pilgrimages to Mount Tai and Putuo". #56 Q3 and Q4 name Japan alone, while each issue's opening asks "Ming/Qing China as
  comparison": for those two, what is found for China stands after Japan, and none found there is said and is no gap. The periods: Japan's seventeenth century, eighteenth, and 1800 to the Restoration, and earlier where a
  figure survives; China's Ming and Qing by the source's own date. A period, place, grade, rank or kind for which nothing is found is named
  as empty in the question and in the reply.
- **FR-011**: A figure or custom from another society (Europe, Korea) goes in a question of its own, beside the twelve, tagged
  `subject=comparative,money`, each source carrying the kind `comparative` (`research/CLAUDE.md`, "Comparative money sources"). The issues'
  own words ("other pre-modern cases welcome as labeled comparative") are the asking that rule requires. The issue's own question names the
  comparative question by file, cites none of its sources and holds no comparative block. A comparative figure carries no verdict and lifts
  none. Such figures are "welcome", not owed: none found is no gap in an answer.
- **FR-012**: The whole trip (#56). "itemized where the sources allow": a day's spending names what it holds (lodging, meals, sandals,
  ferries, tolls, tips) or that the source gives a lump. A trip's total stands with the days it took, its route and its detours, as the
  source has them; a day's average worked from a total, or a total worked from a daily rate, is this project's arithmetic, both ends shown,
  and speaks for that traveler alone. "how did people pay for it" is answered with who paid (savings, parting gifts, a club, a loan, alms).
- **FR-013**: What a medicine's price holds (#57). A packet, a dose, a day's doses and a course are apart; each price says how many days it
  served, or that the source does not say. "sen per household per year" is answered by an account book or a customer ledger that gives a
  year's sum, the household named. A drug by weight says the weight unit, the grade and the metal it was priced in ("against silver"). A
  course "separate from the visit" is a medicine's price alone; one that holds the visit says so and does not answer it.
- **FR-014**: The economics of the quarters (#58). An evening is "itemized": the woman's fee, the house's, the teahouse's, food and drink,
  attendants and tips, each as the source has it, or a lump named as one. A buy-out names what it paid off where a source says. An
  indenture gives the sum, the years and the debts added in service ("how did debt keep the term from ending"). These are written as
  economic history, as the issue asks ("Asked as economic history"): sums, terms, law and debt, and no description of the trade's acts (this
  spec's choice).

## Success Criteria

- **SC-001** (FR-001, FR-002, FR-006, FR-009 to FR-014): each of #56, #57 and #58 has one reply on it in which every part and figure
  carries a fragment file, a verdict and what is still open, and which says which periods, places, grades, ranks and kinds hold a figure and
  which are empty.
- **SC-002** (FR-003, FR-004, FR-005): `make record-owed` shows no unanswered unit for the touched questions at landing, no write session
  writes more than four questions or ten new registry keys (its brief and its reservations), and `make impl-check F=518` reports nothing
  missing.
- **SC-003** (FR-007, FR-008, FR-011): every sum of money in the new questions has its day wage beside it or, where none of
  that place and period was found, says so and has the nearest beside it (acceptance scenario 2's one exception); no fragment prices
  anything in Rokugan; and no question without the tag `comparative` cites a source of that kind, as `make record` and the check rounds
  read them.

## Review history

- 2026-12-23, round 1: CHANGES REQUIRED, 5 items, all in the lists of what the record and the canon hold (0394 and 0511 on clubs; 0495's
  needles and packet prices; 0511 on a gambler's daughter; the canon's lodgings, relics, gamblers and geisha houses; 0470 as a false hit),
  applied.
- 2026-12-23, round 2: FAITHFUL.

## Assumptions

- Which sources the passes try is the plan's choice; a lead still unreadable after one try is named as open.
- The three issues share this one feature, as `request.md` holds them; each issue's reply stands alone (FR-002).
