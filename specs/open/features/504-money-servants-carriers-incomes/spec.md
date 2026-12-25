# Feature 504: money research - servants live-in and live-out (diagram#32), hired carriers (diagram#33), what a year brought in (diagram#39)

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-22

**Status**: Draft

**Affects**: research record

**Approved**: the GM, 2026-12-22, "just kind of do those issues as they come up and as you have research slots for them"

The GM asked this session to "keep an eye out for new GitHub issues being filed that are about more research for you to do" and to do them
as they come (`request.md`, "2026-12-22, about 10:20 AM Eastern"). #33 and #39 were filed that day; #32 was filed on 2026-12-15 and held,
and is taken up now that the GM has resumed research. The grouping is the session's, not the GM's: these three rest on the same wage and
labor sources; #34 to #38, the day's other requests, go in later features.

**Input**: `request.md` (issues #32, #33 and #39 verbatim) alone. The search passes (one an issue) are running as this spec is written;
their findings, which sources they try and what they read are the plan's, and this spec holds no finding and no verdict.

## Why

Three requests from gm-assistant's money skill, each asking what its ledger lacks:

- **#32, servants** (three questions): how many lived in, what a live-out servant was paid, and servants hired by the day or the season
  through a broker. The issue: "Every servant wage the skill now holds (0307, 0361-0364) is a live-in wage with board on top; every day
  wage (0250, 0275) is a live-out one. The share of servants on each footing, and what a servant not fed or housed by the house was paid,
  were never asked."
- **#33, hired carriers** (four questions): porters hired privately, palanquins, letters and couriers, ferries and river crossings. The
  issue: the skill has post-station official fares, freight by porter and pack animal and a hired horse and driver; "no palanquin, courier
  or ferry, and no carrier's yearly income."
- **#39, what a year brought in** (four questions): peddlers and small shopkeepers; fishermen and sailors; miners, woodcutters and charcoal
  burners; women's work for pay. The issue: "These are the self-employed and the other common livelihoods."

The GM's own words, quoted by the issues, and where each is met:

| The GM's words (dictated) | Asked in | Met by |
|---|---|---|
| 2026-12-14: "it's important to distinguish between when room and board are included or when they're not ... Both in terms of how common each of those situations was and ... what percentage of servants were live-in or not, etc?" | #32 | FR-010; Q1 and Q2 |
| 2026-12-22: "a lot of examples of this that were grounded in real historical research so that we understood the range of such things and what these things cost in different time periods" | #33, #39 | FR-011 |
| 2026-12-22: "I probably don't want to just automatically apply those things to the fictional setting of Rokugan, but I would love it if our research did have those numbers" | #33, #39 | FR-007 |

This feature records only the history. What a servant, a palanquin or a letter costs in Rokugan stays with the money skill and the GM.
No code, map or canon changes.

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
  (this spec's choice, as 488's).
- **FR-003**: The findings are written into the record under the citation rules (`research/CLAUDE.md`), in new money questions tagged with
  `subject=money` first and no drawing page, and checked by the record checks the change owes (`research/record-checks.md`; `make
  record-owed` names them). This spec's choice: one new question for each of the issues' eleven questions (#32 Q1-Q3, #33 Q1-Q4, #39
  Q1-Q4); one that does not fit under the 20,000-byte prose cap splits along Japan and China, or along the trades its question names,
  and no finding is trimmed to fit.
- **FR-004**: One queue an issue. A write session writes at most four questions and ten new registry keys (`research/CLAUDE.md`); what
  does not fit goes to a continuation session.
- **FR-005**: The feature closes with `make impl-check F=504`. No code decides any of these prices: each new question has its line in
  `implementation-check.md` (`- NNNN: no code implements it - consumed by gm-assistant's money skill; searched: grep -rn '<the
  question's terms>' l7r pool`), the grep run in the write session.
- **FR-006**: A nearest figure is not an answer: each verdict is one of the four; a figure the record holds only a nearest for is SILENT,
  the nearest and the leads not tried named under "what is still open".
- **FR-007**: Findings state the history as found. No fragment says what a servant, a carrier or a year's living costs or earns in
  Rokugan; no code, map or canon file changes.
- **FR-008**: Each price or wage stands beside the same place and period's day wage, the wage's source said, so that it "reads in
  laborer-days" (where none is found, acceptance scenario 2's exception); two sources that disagree are both given; a figure from one
  source only says so.
- **FR-009**: What another question of the record already answers is answered BY REFERENCE, its file named with the figure it holds, and is
  neither searched nor written twice. The overlaps are listed in acceptance scenario 5, among them the stall keepers' and peddlers'
  takings that feature 488's third queue is to write for diagram#31 Q2; an answer by reference waits until the file it names exists.
- **FR-010**: Every servant's wage says whether board and lodging came with it, as its source says; where the source does not say, that is
  recorded. (#32, the GM's words above.)
- **FR-011**: Each question of #33 and #39 gives the RANGE, "cheapest to dearest, by class of customer", and how the figure "moved OVER
  TIME": early Edo (the seventeenth century), middle (the eighteenth), late (1800 to the Restoration), "and Muromachi or Sengoku where a
  figure survives", each figure beside the same place and period's day wage. A period or a class for which nothing is found is named as empty in the question and in the reply. #32
  carries neither sentence; its questions are given by period and by employer in the same way where the sources allow (this spec's
  choice, from the session's dispatch: the GM's reason for asking, "what these things cost in different time periods", is a general one),
  and an empty period there is no gap in the answer.

## Success Criteria

- **SC-001** (FR-001, FR-002, FR-006, FR-009, FR-011): each of #32, #33 and #39 has one reply on it in which every part and figure carries
  a fragment file, a verdict and what is still open; the replies on #33 and #39 also say, for each question, which periods and classes
  hold a figure and which are empty.
- **SC-002** (FR-003, FR-004, FR-005): `make record-owed` shows no unanswered unit for the touched questions at landing, no write session
  writes more than four questions or ten new registry keys (its brief and its reservations), and `make impl-check F=504` reports nothing
  missing.
- **SC-003** (FR-007, FR-008, FR-010): no fragment states a Rokugani price or wage, every price or wage that has a day wage beside it names
  where that wage comes from, and every servant's wage says how board stood, as the check rounds read them.

## Review history

- 2026-12-22, round 1: CHANGES REQUIRED, 4 items (registers and residence; the Chinese window of #32; 488's question not yet written; when
  #32 was filed), applied.
- 2026-12-22, round 2: FAITHFUL.
- 2026-12-22, round 3: FAITHFUL (the periods reworded, 7486b8a4c9).

## Assumptions

- Which sources the passes try is the plan's choice; a lead still unreadable after one try is named as open.
- The three issues share this one feature, as `request.md` holds them; each issue's reply stands alone (FR-002).
