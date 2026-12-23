# Feature 510: money research - a fisherman's living (diagram#42), fishing villages and their rights (diagram#43), how fishermen were taxed (diagram#44)

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-22

**Status**: Draft

**Affects**: research record

**Approved**: the GM, 2026-12-22, "just kind of do those issues as they come up and as you have research slots for them"

The GM asked this session to "keep an eye out for new GitHub issues being filed that are about more research for you to do" and to do them
as they come (`request.md`, "2026-12-22, about 10:20 AM Eastern"). All three issues were filed that day. The grouping is the session's,
not the GM's: these three rest on the same records, those of fishing villages. #40 (boats), #41 (boatmen) and #45 (fisheries as
businesses), the day's other requests on boats and fishing, are feature 508's; this one does not answer them.

**Input**: `request.md` (issues #42, #43 and #44 verbatim) alone. The search passes are running as this spec is written; their findings,
which sources they try and what they read are the plan's, and this spec holds no finding and no verdict.

## Why

Three requests from gm-assistant's money skill, each asking what its ledger lacks:

- **#42, a fisherman's living** (four questions): income against a farmer's; the fishing year; good years, bad years and the sea; women
  and the shore. The issue: "The skill has a farm family's take-home after rent and tax and the farming year in detail (0311-0317), but
  nothing on fishermen."
- **#43, fishing villages** (four questions): how big, and how many; the right to fish; overfishing; quarrels over the grounds. The issue:
  "The project's maps have no fishing village yet ... These questions are asked for the money ledger, but answers that would shape a map
  are welcome too."
- **#44, how fishermen were taxed** (four questions): Japan; China; the wholesaler's cut and the indirect tax; evasion and payment in kind.
  The issue: "The skill has the land tax and the farmer's share; nothing on fishing."

The GM's own words of 2026-12-22 (dictated), the first five rows quoted alike by all three issues, the last two by #44 alone, and where
each is met:

| The GM's words | Met by |
|---|---|
| "How much does a fishing boat cost? How much does, like, a rowboat cost? How much does a river barge cost ... And then what are some of the wages?" | feature 508 (#40, #41, #45); what touches them here is named in acceptance scenario 5 |
| "we've worked out a lot of the economics of farmers, but not so much of fishermen ... how good is it to be a fisherman, and how seasonal is your work" | #42 Q1 to Q4 |
| "I'm also honestly not sure how the taxation works for fishermen" | #44 Q1 to Q4 |
| "I know this varied across time and in different places, and so we kind of want our research to span a lot of stuff ... especially with a focus on Imperial China and Imperial Japan" | FR-010 |
| "other research is welcome as well, ... mark[ed] as being maybe less applicable to us, but still worthwhile" | FR-011 |
| "I think the answer is probably that you get taxed on fish that you sell at market or something, but ... there's, like, a million ways to get around that ... if you sold fish to, like, a fishing wholesaler and then they get taxed on their business, then that's kind of taxes being collected on you indirectly" | #44 Q3 and Q4 |
| "But it might not even be a situation where you are being taxed directly." | #44 Q1 and Q2 |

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
  (this spec's choice, as 508's).
- **FR-003**: The findings are written into the record under the citation rules (`research/CLAUDE.md`), in new money questions tagged with
  `subject=money` first and no drawing page, and checked by the record checks the change owes (`research/record-checks.md`; `make
  record-owed` names them). This spec's choice: one new question for each of the issues' twelve questions (#42 Q1-Q4, #43 Q1-Q4, #44
  Q1-Q4); one that does not fit under the 20,000-byte prose cap splits along Japan and China, or along the kinds of household, village,
  right, water, due or dealer its question names, and no finding is trimmed to fit. Comparative figures stand in none of the twelve
  (FR-011).
- **FR-004**: One queue an issue. A write session writes at most four questions, a comparative one counted among them, and ten new registry
  keys (`research/CLAUDE.md`); what does not fit goes to a continuation session.
- **FR-005**: The feature closes with `make impl-check F=510`. No code decides any of these figures: each new question has its line in
  `implementation-check.md` (`- NNNN: no code implements it - consumed by gm-assistant's money skill; searched: grep -rn '<the
  question's terms>' l7r pool`), the grep run in the write session.
- **FR-006**: A nearest figure is not an answer: each verdict is one of the four; a figure the record holds only a nearest for is SILENT,
  the nearest and the leads not tried named under "what is still open".
- **FR-007**: Findings state the history as found. No fragment says what a fisherman earns, owes or may do in Rokugan; no code, map or
  canon file changes. A finding that would shape a map (#43: "answers that would shape a map are welcome too") is written as history in
  the question it bears on, and draws nothing.
- **FR-008**: Each money figure (an income, wage, price, tax, due, license or share price, commission, advance, debt, relief payment, cost
  of a suit, takings or other sum of money) stands "beside the same place and period's day wages (0250, 0275)", the wage's source said
  (where none is found, acceptance scenario 2's exception); two sources that disagree are both given; a figure from one source only says
  so.
- **FR-009**: What another question of the record already answers is answered BY REFERENCE, its file named with the figure it holds, and is
  neither searched nor written twice. The overlaps are listed in acceptance scenario 5, among them questions features 504, 507 and 508
  have written or are to write and that have not landed: an answer by reference waits until the file it names exists on the queue's base,
  and if that file does not land, or is silent on the part, this feature searches and answers the part itself.
- **FR-010**: Each question gives "the range, and how it changed over time and from place to place": its figures by period AND by place,
  Japan first, then China, by the kinds and sizes the question names. The periods (this spec's choice, as 508's; the issues name none):
  Japan's seventeenth century, eighteenth, and 1800 to the Restoration, and Muromachi, Sengoku or earlier where a figure survives; China's
  Ming and Qing by the source's own date, and earlier where a figure survives. A period or a kind for which nothing is found is named as
  empty in the question and in the reply. #44 Q1 names Japan alone and owes nothing on China; #44 Q2 names China alone and owes nothing on
  Japan.
- **FR-011**: A figure from another society (Korea, Europe, the Mediterranean) goes in a question or questions of its own, beside the
  twelve, tagged `subject=comparative,money`, each source carrying the kind `comparative` (`research/CLAUDE.md`, "Comparative money
  sources"). The GM's words above ("other research is welcome as well") are the asking that rule requires, and the tag is the mark he asks
  for. The issue's own question names the comparative question by file, cites none of its sources and holds no comparative block. A
  comparative figure carries no verdict and lifts none. #43 Q3 asks for European overfishing ("the herring, the Baltic") and #44 Q4 for
  European fish tithes by name: each is searched for, and the reply on that issue names the comparative question that holds it, or says
  nothing was found. Elsewhere such figures are "welcome", not owed: none found is no gap in an answer.

## Success Criteria

- **SC-001** (FR-001, FR-002, FR-006, FR-009, FR-010, FR-011): each of #42, #43 and #44 has one reply on it in which every part and figure
  carries a fragment file, a verdict and what is still open, and which says, for each question, which periods, places and kinds hold a
  figure and which are empty, and names any comparative question by file, marked as comparative.
- **SC-002** (FR-003, FR-004, FR-005): `make record-owed` shows no unanswered unit for the touched questions at landing, no write session
  writes more than four questions or ten new registry keys (its brief and its reservations), and `make impl-check F=510` reports nothing
  missing.
- **SC-003** (FR-007, FR-008, FR-011): no fragment states a Rokugani income, price or due, every money figure has a day wage beside it, its
  source named, or the nearest one under acceptance scenario 2's exception, and none of the twelve questions cites a source of the kind
  `comparative`, as `make record` and the check rounds read them.

## Review history

- 2026-12-22, round 1: CHANGES REQUIRED, 2 items (the setting's own lines on #44; a quotation given to the wrong file), applied, with its two
  asides.
- 2026-12-22, round 2: FAITHFUL.

## Assumptions

- Which sources the passes try is the plan's choice; a lead still unreadable after one try is named as open.
- The three issues share this one feature, as `request.md` holds them; each issue's reply stands alone (FR-002).
