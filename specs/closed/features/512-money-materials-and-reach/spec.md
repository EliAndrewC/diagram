# Feature 512: money research - what building materials cost (diagram#46), how far each kind of good was traded (diagram#47)

**Feature Branch**: none (main, in a paperwork tree)

**Created**: 2026-12-23

**Status**: Draft

**Affects**: research record

**Approved**: the GM, 2026-12-22, "just kind of do those issues as they come up and as you have research slots for them"

The GM asked this project to "keep an eye out for new GitHub issues being filed that are about more research for you to do" and to do them
as they come (`request.md`, "2026-12-22, about 10:20 AM Eastern"). Both issues were filed that day. The grouping is the session's, not the
GM's: how far stone was carried bears on both what it cost delivered and where a trade in it stopped.

**Input**: `request.md` (issues #46 and #47 verbatim) alone. The search passes are running as this spec is written; their findings, which
sources they try and what they read are the plan's, and this spec holds no finding and no verdict.

## Why

Two requests from gm-assistant's money skill, each asking what its ledger lacks:

- **#46, building materials** (four questions): stone; bricks and roof tiles; lime, plaster and clay; timber. The issue: the skill knows
  "what carrying stone cost (0278) and finished shrine stonework (0257, 0269 ...), and timber only as shrine lines; no material priced on
  its own at the quarry, kiln or yard."
- **#47, how far each kind of good was traded** (four questions): goods that spoil; goods too heavy for their value; goods light for their
  value; a rule of reach. The issue: "The skill's `carry` adds freight by weight and distance and always returns a price; it has no point
  where a good stops being traded."

The GM's own words of 2026-12-22 (dictated), and where each is met:

| The GM's words | Met by |
|---|---|
| "do we know the price of stone? Like, if you wanted to get stone cut at a quarry, then move, do we know what that costs?" | #46 Q1; the moving, 0278 by reference and #47 Q2 |
| "Do we know the price of ... flagstones? ... used for, uh, like paving roads that are like cut to specification ... versus like the prices of stones that get used to build stone walls" | #46 Q1, the two kinds kept apart |
| "do we know the price of bricks?" | #46 Q2 |
| "hopefully we are tracking things like what is the variation place to place" | FR-010 |
| "you kind of just can't get fresh saltwater fish once you reach a certain distance from the ocean, like for any price" | #47 Q1 |
| "the same thing probably applies to stone, where like realistically there's just places where you just don't build things out of stone" | #47 Q2 |
| "that distinguishes things from stuff like incense ... incense is very easy to transport, and so while it would be more expensive in some places, there is still a robust trade" | #47 Q3 |
| "that feels like something that should be represented in our price sheets somehow ... and that should be driven by our research" | #47 Q4 gives any stated rule; the price sheets are gm-assistant's |

This feature records only the history. No code, map or canon changes, and nothing here sets a price or a reach for Rokugan.

## User Scenarios & Testing

In its own parts, under the 20,000-byte md-size bar:

- [`spec/01-user-scenarios.md`](spec/01-user-scenarios.md): the two stories, one an issue, each question restated.
- [`spec/02-acceptance-and-edge-cases.md`](spec/02-acceptance-and-edge-cases.md): the acceptance scenarios both share, the neighbors, the
  searches, and the edge cases.

## Requirements

- **FR-001**: Every part and every figure of each issue gets, in the reply on that issue, its fragment file, its verdict and what is still
  open (`research/money-requests.md`, "An answer returns").
- **FR-002**: One reply an issue, posted on that issue, so each is verified and closed on its own; gm-assistant, the asker, closes it, and
  this project never does (`research/money-requests.md`). An issue whose questions are written is answered without waiting for the other's
  (this spec's choice, as 510's).
- **FR-003**: The findings are written into the record under the citation rules (`research/CLAUDE.md`), in new money questions tagged with
  `subject=money` first and no drawing page, and checked by the record checks the change owes (`research/record-checks.md`; `make
  record-owed` names them). This spec's choice: one new question for each of the issues' eight questions (#46 Q1-Q4, #47 Q1-Q4); one that
  does not fit under the 20,000-byte prose cap splits along Japan and China, or along the kinds of material or good its question names, and
  no finding is trimmed to fit. Comparative figures stand in none of the eight (FR-011).
- **FR-004**: Three queues, of two, three and three questions (this spec's choice: smaller than one an issue, since a queue of four ran
  long). A write session writes at most four questions, a comparative one counted among them, and ten new registry keys
  (`research/CLAUDE.md`); what does not fit goes to a continuation session.
- **FR-005**: The feature closes with `make impl-check F=512`. No code decides any of these figures: each new question has its line in
  `implementation-check.md` (`- NNNN: no code implements it - consumed by gm-assistant's money skill; searched: grep -rn '<the
  question's terms>' l7r pool`), the grep run in the write session.
- **FR-006**: A nearest figure is not an answer: each verdict is one of the four; a figure the record holds only a nearest for is SILENT,
  the nearest and the leads not tried named under "what is still open".
- **FR-007**: Findings state the history as found. No fragment says what a material costs in Rokugan or where a trade there stops; no code,
  map or canon file changes. A finding that would shape a map or a building plan is written as history in the question it bears on, and
  draws nothing.
- **FR-008**: Each money figure (a price, a wage, a freight, a delivered cost, a kiln's or quarry's takings, or other sum of money) stands
  beside the same place and period's day wages (0250, 0275), the wage's source said (where none is found, acceptance scenario 2's
  exception). #46 asks it of "each figure"; for #47, whose issue names no wage, it is this spec's choice. Two sources that disagree are
  both given; a figure from one source only says so.
- **FR-009**: What another question of the record already answers is answered BY REFERENCE, its file named with the figure it holds, and is
  neither searched nor written twice. The overlaps are listed in acceptance scenario 5, among them questions features 507, 508 and 510
  have written or are to write and that have not landed: an answer by reference waits until the file it names exists on the queue's base,
  and if that file does not land, or is silent on the part, this feature searches and answers the part itself.
- **FR-010**: Each question gives "the range, how it varied from place to place (near a quarry or kiln against far from one) and over the
  period" (#46's words; for #47 this spec's choice): its figures by period AND by place, in the region order the issue gives it (Japan first, then China; #46 Q2 China first for
  bricks, Japan first for tiles), by the kinds and sizes the question names. The periods (this spec's choice, as 510's; the issues name
  none): Japan's seventeenth century, eighteenth, and 1800 to the Restoration, and earlier where a figure survives; China's Ming and Qing
  by the source's own date, and earlier where a figure survives. A period or a kind for which nothing is found is named as empty in the
  question and in the reply.
- **FR-011**: A figure or rule from another society (Europe, Korea) goes in a question or questions of its own, beside the eight, tagged
  `subject=comparative,money`, each source carrying the kind `comparative` (`research/CLAUDE.md`, "Comparative money sources"). The issues'
  own words ("other pre-modern cases welcome as labeled comparative") are the asking that rule requires. The issue's own question names the
  comparative question by file, cites none of its sources and holds no comparative block. A comparative figure carries no verdict and lifts
  none. #47 Q4 names "Von Thunen's rings and the economic historians' "value-to-weight" reckonings" as comparative: they are searched
  for, and the reply on #47 names the comparative question that holds them, or says nothing was found. Elsewhere such figures are
  "welcome", not owed: none found is no gap in an answer.

## Success Criteria

- **SC-001** (FR-001, FR-002, FR-006, FR-009, FR-010, FR-011): each of #46 and #47 has one reply on it in which every part and figure
  carries a fragment file, a verdict and what is still open, and which says, for each question, which periods, places and kinds hold a
  figure and which are empty, and names any comparative question by file, marked as comparative.
- **SC-002** (FR-003, FR-004, FR-005): `make record-owed` shows no unanswered unit for the touched questions at landing, no write session
  writes more than four questions or ten new registry keys (its brief and its reservations), and `make impl-check F=512` reports nothing
  missing.
- **SC-003** (FR-007, FR-008, FR-011): no fragment states a Rokugani price or reach, every money figure has a day wage beside it, its source
  named, or the nearest one under acceptance scenario 2's exception, and none of the eight questions cites a source of the kind
  `comparative`, as `make record` and the check rounds read them.

## Review history

- 2026-12-23, round 1: CHANGES REQUIRED, 2 items (the setting's own lines left out; the bar on subtracting prices), applied, with its two
  asides.
- 2026-12-23, round 2: CHANGES REQUIRED, 1 item (setting lines still missing, one half quoted), applied, with its two optional lines.
- 2026-12-23, round 3: FAITHFUL.

## Assumptions

- Which sources the passes try is the plan's choice; a lead still unreadable after one try is named as open.
- The two issues share this one feature, as `request.md` holds them; each issue's reply stands alone (FR-002).
