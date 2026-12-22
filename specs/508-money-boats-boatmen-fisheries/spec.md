# Feature 508: money research - what boats and gear cost (diagram#40), boatmen and river passage (diagram#41), fisheries as businesses (diagram#45)

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-22

**Status**: Draft

**Affects**: research record

**Approved**: the GM, 2026-12-22, "just kind of do those issues as they come up and as you have research slots for them"

The GM asked this session to "keep an eye out for new GitHub issues being filed that are about more research for you to do" and to do them
as they come (`request.md`, "2026-12-22, about 10:20 AM Eastern"). All three issues were filed that day. The grouping is the session's,
not the GM's: these three rest on the same sources, boats, nets and those who built, owned and worked them. #42 (a fisherman's living),
#43 (fishing villages) and #44 (how fishermen were taxed), the day's other requests on fishing, go in the next feature; this one does not
answer them.

**Input**: `request.md` (issues #40, #41 and #45 verbatim) alone. The search passes are running as this spec is written; their findings,
which sources they try and what they read are the plan's, and this spec holds no finding and no verdict.

## Why

Three requests from gm-assistant's money skill, each asking what its ledger lacks:

- **#40, boats and gear** (four questions): small boats and fishing boats; river boats; sails, nets, oars and rigging; shipwrights and
  boatyards. The issue: "The skill has only the big coastal trading ship (0357, 0358: building a 1,000-koku ship, its crew and working
  life); nothing smaller, no sail or net on its own, and no shipwright's wage."
- **#41, boatmen and river passage** (four questions): boatmen's pay; fares; how the river trade was organized; dues on boats. The issue:
  "diagram#33 Q4 asks for ferry crossings and a boat hired for a day; this asks for the river passage trade itself."
- **#45, fisheries as businesses** (four questions): the great nets; whaling; processing and the fertilizer trade; what fish cost. The
  issue: the skill has fish ponds and fish markets at a landing as places, "but no fishery's capital, crew or returns and no price for a
  fish."

The GM's own words of 2026-12-22 (dictated), quoted alike by all three issues, and where each is met:

| The GM's words | Met by |
|---|---|
| "How much does a fishing boat cost? How much does, like, a rowboat cost? How much does a river barge cost" | #40 Q1 and Q2 |
| "And then what are some of the wages?" | #40 Q4, #41 Q1, #45 Q1's crew |
| "how good is it to be a fisherman, and how seasonal is your work"; "how the taxation works for fishermen" | the next feature (#42 to #44); what touches them here is named in acceptance scenario 5 |
| "I know this varied across time and in different places, and so we kind of want our research to span a lot of stuff ... especially with a focus on Imperial China and Imperial Japan" | FR-010 |
| "other research is welcome as well, ... mark[ed] as being maybe less applicable to us, but still worthwhile" | FR-011 |

This feature records only the history: the issues say "the GM decides separately what applies to Rokugan." No code, map or canon changes.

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
  record-owed` names them). This spec's choice: one new question for each of the issues' twelve questions (#40 Q1-Q4, #41 Q1-Q4, #45
  Q1-Q4); one that does not fit under the 20,000-byte prose cap splits along Japan and China, or along the kinds of boat, gear, fishery
  or fish its question names, and no finding is trimmed to fit. Comparative figures stand in none of the twelve (FR-011).
- **FR-004**: One queue an issue. A write session writes at most four questions, a comparative one counted among them, and ten new registry
  keys (`research/CLAUDE.md`); what does not fit goes to a continuation session.
- **FR-005**: The feature closes with `make impl-check F=508`. No code decides any of these prices: each new question has its line in
  `implementation-check.md` (`- NNNN: no code implements it - consumed by gm-assistant's money skill; searched: grep -rn '<the
  question's terms>' l7r pool`), the grep run in the write session.
- **FR-006**: A nearest figure is not an answer: each verdict is one of the four; a figure the record holds only a nearest for is SILENT,
  the nearest and the leads not tried named under "what is still open".
- **FR-007**: Findings state the history as found. No fragment says what a boat, a fare, a net or a fish costs or earns in Rokugan; no
  code, map or canon file changes.
- **FR-008**: Each money figure (a price, wage, fare, due, toll, license or share price, upkeep, capital, takings or other sum of money)
  stands "beside the same place and period's day wages (0250, 0275)", the wage's source said (where none is found, acceptance scenario 2's
  exception); two sources that disagree are both given; a figure from one source only says so.
- **FR-009**: What another question of the record already answers is answered BY REFERENCE, its file named with the figure it holds, and is
  neither searched nor written twice. The overlaps are listed in acceptance scenario 5, among them two questions feature 504 is to write,
  for diagram#33 Q4 and diagram#39 Q2: an answer by reference waits until the file it names exists, and if that file does not land, or is
  silent on the part, this feature searches and answers the part itself.
- **FR-010**: Each question gives "the range, and how it changed over time and from place to place": its figures by period AND by place,
  Japan first, then China, by the kinds and sizes the question names. The periods (this spec's choice, as 504's; the issues name none):
  Japan's seventeenth century, eighteenth, and 1800 to the Restoration, and Muromachi, Sengoku or earlier where a figure survives; China's
  Ming and Qing by the source's own date, and earlier where a figure survives. A period or a kind for which nothing is found is named as
  empty in the question and in the reply. #45 Q2 (whaling) names Japan alone, and owes nothing on China.
- **FR-011**: A figure from another society (Korea, Europe, the Mediterranean, European and American whaling) goes in a question or questions
  of its own, beside the twelve, tagged `subject=comparative,money`, each source carrying the kind `comparative` (`research/CLAUDE.md`,
  "Comparative money sources"). The GM's words above ("other research is welcome as well") are the asking that rule requires, and the tag is
  the mark he asks for. The issue's own question names the comparative question by file, cites none of its sources and holds no comparative
  block. A comparative figure carries no verdict and lifts none. #45 Q2 asks for European and American whaling by name; the reply on #45
  names the comparative question that holds it, or says nothing was found. Elsewhere such figures are "welcome", not owed: none found is no
  gap in an answer.

## Success Criteria

- **SC-001** (FR-001, FR-002, FR-006, FR-009, FR-010, FR-011): each of #40, #41 and #45 has one reply on it in which every part and figure
  carries a fragment file, a verdict and what is still open, and which says, for each question, which periods, places and kinds hold a
  figure and which are empty, and names any comparative question by file, marked as comparative.
- **SC-002** (FR-003, FR-004, FR-005): `make record-owed` shows no unanswered unit for the touched questions at landing, no write session
  writes more than four questions or ten new registry keys (its brief and its reservations), and `make impl-check F=508` reports nothing
  missing.
- **SC-003** (FR-007, FR-008, FR-011): no fragment states a Rokugani price or wage, every money figure has a day wage beside it, its source
  named, or the nearest one under acceptance scenario 2's exception, and none of the twelve questions cites a
  source of the kind `comparative`, as `make record` and the check rounds read them.

## Review history

- 2026-12-22, round 1: CHANGES REQUIRED, 2 items (every money figure beside a wage; the record's standing fish prices), applied.
- 2026-12-22, round 2: FAITHFUL.

## Assumptions

- Which sources the passes try is the plan's choice; a lead still unreadable after one try is named as open.
- The three issues share this one feature, as `request.md` holds them; each issue's reply stands alone (FR-002).
