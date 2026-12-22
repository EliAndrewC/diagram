# Feature 507: money research - what commoners paid the government (diagram#36), repairs and upkeep on a city estate (diagram#37), services in a town (diagram#38)

**Feature Branch**: none (main, by a paperwork tree)

**Created**: 2026-12-22

**Status**: Draft

**Affects**: research record

**Approved**: the GM, 2026-12-22, "just kind of do those issues as they come up and as you have research slots for them"

The GM asked this session to "keep an eye out for new GitHub issues being filed that are about more research for you to do" and to do them
as they come (`request.md`, "2026-12-22, about 10:20 AM Eastern"). The three issues were filed that day. The grouping and the order are
the coordinating session's, not the GM's. Feature 504 (#32, #33, #39) and feature 506 (#34, #35) go before.

**Input**: `request.md` (issues #36, #37 and #38 verbatim) alone. The search passes are running as this spec is written; their findings,
which sources they try and what they read are the plan's, and this spec holds no finding and no verdict.

## Why

Three requests from gm-assistant's money skill, each asking what its ledger lacks:

- **#36, what commoners paid the government** (four questions): travel passes and barriers; going to law; licenses, guild shares and trade
  dues; fines, commuted service and other levies. The issue: "The skill has the land tax and the rice tax share; nothing on the other
  things a subject paid the authorities for."
- **#37, repairs and upkeep on a city estate** (four questions): carpentry repairs; gardens and ponds; walls, plaster, roofs and paint; the
  yearly upkeep of a house. The issue: "The skill prices new shrine buildings (0255-0258, 0268-0271) and rents (0265); repairs, gardens and
  upkeep are unasked."
- **#38, services in a town** (four questions): physicians and medicine; barbers, hairdressers and bathhouses; masseurs, letter-writers and
  other small trades; borrowing. The issue: "The skill prices goods, lodging and hire; the everyday services a townsman paid for are
  unasked."

The GM's own words, quoted by the issues, and where each is met:

| The GM's words | Asked in | Met by |
|---|---|---|
| 2026-12-22 (dictated): "a lot of examples of this that were grounded in real historical research so that we understood the range of such things and what these things cost in different time periods" | #36, #37, #38 | FR-011 |
| 2026-12-22 (dictated): "I probably don't want to just automatically apply those things to the fictional setting of Rokugan, but I would love it if our research did have those numbers" | #36, #37, #38 | FR-007 |
| The ISSUE's report of the GM, not a quotation: "The GM's example: a city estate hires a carpenter to repair its gazebo or pagoda, has its ornamental pond redone and its courtyard walls redone." | #37 | FR-012 |

This feature records only the history. What a travel pass, a mended pavilion or a physician's visit costs in Rokugan stays with the money
skill and the GM. No code, map or canon changes.

## User Scenarios & Testing

In its own parts, under the 20,000-byte md-size bar:

- [`spec/01-user-scenarios.md`](spec/01-user-scenarios.md): the three stories, one an issue, each question restated.
- [`spec/02-acceptance-and-edge-cases.md`](spec/02-acceptance-and-edge-cases.md): the acceptance scenarios all three share, the
  neighbors, the searches, and the edge cases.

## Requirements

- **FR-001**: Every part and every figure of each issue gets, in the reply on that issue, its fragment file, its verdict and what is still
  open (`research/money-requests.md`, "An answer returns").
- **FR-002**: One reply an issue, posted on that issue, so each is verified and closed on its own; gm-assistant, the asker, closes it, and
  this project never does (`research/money-requests.md`). An issue whose questions are written is answered without waiting for the others
  (this spec's choice, as 504's).
- **FR-003**: The findings are written into the record under the citation rules (`research/CLAUDE.md`), in new money questions tagged with
  `subject=money` first and no drawing page, and checked by the record checks the change owes (`research/record-checks.md`; `make
  record-owed` names them). This spec's choice: one new question for each of the issues' twelve questions (#36 Q1-Q4, #37 Q1-Q4, #38
  Q1-Q4); one that does not fit under the 20,000-byte prose cap splits along Japan and China, or along the parts its question names, and
  no finding is trimmed to fit.
- **FR-004**: One queue an issue. A write session writes at most four questions and ten new registry keys (`research/CLAUDE.md`); what
  does not fit goes to a continuation session.
- **FR-005**: The feature closes with `make impl-check F=507`. No code decides any of these prices: each new question has its line in
  `implementation-check.md` (`- NNNN: no code implements it - consumed by gm-assistant's money skill; searched: grep -rn '<the
  question's terms>' l7r pool`), the grep run in the write session.
- **FR-006**: A nearest figure is not an answer: each verdict is one of the four; a figure the record holds only a nearest for is SILENT,
  the nearest and the leads not tried named under "what is still open". A SILENT or a NOT ATTESTED that rests on a search not yet run is
  provisional: the reply says so and names the search.
- **FR-007**: Findings state the history as found. No fragment says what a fee, a fine, a repair, a service or a loan costs in Rokugan; no
  code, map or canon file changes.
- **FR-008**: Each price, fee, fine or due stands beside the same place and period's day wage, the wage's source said, so that it "reads in
  laborer-days" (where none is found, acceptance scenario 2's exception); two sources that disagree are both given; a figure from one
  source only says so.
- **FR-009**: A figure another question of the record already holds is answered BY REFERENCE, its file named with the figure, and is neither
  searched nor written twice. Only a figure held is answered so: where the other question found nothing, or only a nearest figure, this
  feature searches and answers that part itself, and names the earlier silence as a lead. An answer by reference waits until the file it
  names exists; if the question of 504 or 506 it waits for does not land, or leaves the part silent, this feature answers that part itself.
  The overlaps are listed in acceptance scenario 5, and what other open requests ask in scenario 6.
- **FR-010**: Every worker's day price and every job's price says whether the worker's food and the materials came with it, as its source
  says; where the source does not say, that is recorded.
- **FR-011**: Each question gives the RANGE, "cheapest to dearest, by class of customer", and how the figure "moved OVER TIME": early Edo
  (the seventeenth century), middle (the eighteenth), late (1800 to the Restoration), "and Muromachi or Sengoku where a figure survives",
  each figure beside the same place and period's day wage. A period or a class for which nothing is found is named as empty in the
  question and in the reply.
- **FR-012**: Each of the three jobs of the GM's example - a gazebo or pagoda repaired, an ornamental pond redone, courtyard walls redone -
  gets its own verdict in the reply on #37, a job with no figure of its own named so with its nearest.
- **FR-013**: #38 Q4 is answered whole, in a question of its own: diagram#50 (debt), a later request, asks of the two that they be "read
  together and answer each once", and this spec's choice is that the rates #38 Q4 asks are answered here and cited there. Nothing #50
  alone asks is searched or written here (acceptance scenario 6).

## Success Criteria

- **SC-001** (FR-001, FR-002, FR-006, FR-009, FR-011, FR-012, FR-013): each of #36, #37 and #38 has one reply on it in which every part and
  figure carries a fragment file, a verdict and what is still open, and which says, for each question, which periods and classes hold a
  figure and which are empty; the reply on #37 gives a verdict for each of the three jobs of the GM's example.
- **SC-002** (FR-003, FR-004, FR-005): `make record-owed` shows no unanswered unit for the touched questions at landing, no write session
  writes more than four questions or ten new registry keys (its brief and its reservations), and `make impl-check F=507` reports nothing
  missing.
- **SC-003** (FR-007, FR-008, FR-010): no fragment states a Rokugani price, every price that has a day wage beside it names where that wage
  comes from, and every worker's day price and job's price says how food and materials stood, as the check rounds read them.

## Review history

- 2026-12-22, round 1: FAITHFUL.

## Assumptions

- Which sources the passes try is the plan's choice; a lead still unreadable after one try is named as open.
- The three issues share this one feature, as `request.md` holds them; each issue's reply stands alone (FR-002).
