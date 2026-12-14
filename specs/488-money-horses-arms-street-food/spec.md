# Feature 488: money research - horses (diagram#29), swords and armor (diagram#30), street food and fruit sellers (diagram#31)

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-14

**Status**: Draft

**Affects**: research record

**Approved**: the GM, 2026-12-14, "More research tasks will be coming in, so please handle them as they arrive through Github issues."

The GM asked this session to take the research issues he filed (2026-12-14: "I filed a few more research issues in Github so please
take those research tasks now"); gm-assistant noted on #27, 2026-12-14, in its words, not the GM's: "Three more money requests
filed at the GM's request (2026-12-13), pre-approved like the others". A money research request is worked as a `research record`
feature, which the GM approves as any other (`research/money-requests.md`); his approval is the line above.

**Input**: `request.md` (issues #29, #30 and #31 verbatim) alone. The search passes (one per issue) are running as this spec is written;
their findings, which sources they try and what they read are the plan's, and this spec holds no finding and no verdict.

## Why

Three requests from gm-assistant's money skill, each asking what its ledger lacks:

- **#29, horses** (four questions): what a farm horse, a packhorse and a warhorse cost, what a horse cost to keep a year, and how long it
  worked and what it sold for old. The issue: "The skill has no Japanese or Chinese horse price: only comparative rows that disagree
  tenfold (medieval Lucca and Marseille 0.33-2 koku; a Regency carriage horse 14.5 koku) and its own estimated feed (`horse-feed-day`)
  and stabling." Hiring a horse (0260) and pack-horse freight (0280, 0281) are its neighbors.
- **#30, swords and armor** (four questions): plain and fine swords, the work and the trades in a sword, armor from munitions to fine,
  and second-hand and pawned arms. The issue: "The skill's only sword figure is the 2017 working figure of 1.5 koku for a samurai's
  wakizashi (`setting/weapons.txt`, the GM's notes); the katana and armor are open." Smiths (0205, 0306) and the 1727 Qing arms rulings
  that priced arrows (0263) are its neighbors.
- **#31, street food and fruit sellers** (three questions): prepared food from stalls and peddlers, the stall keeper's trade, and fruit
  from carts, peddlers and greengrocers. The skill has "a bowl of rice as a meal (estimated, an old note), sushi and omelette pieces
  from 0315, and apples from a cart (estimated: no Japanese apple price survives)".

The GM's own words stand in #31 alone; #29 and #30 carry none of his beyond the asking. Where they are asked, recorded here so they are
not dropped:

| The GM's words (dictated, 2026-12-13) | Asked in |
|---|---|
| "please include fruit vendors on the street food" | #31 Q3 (fruit, its sellers and its prices) |
| "though those might be for grocers instead of actual fruit carts or whatever street food" | #31 Q3 (who sold fruit: peddlers with baskets or carts, greengrocers, *yaoya*, market stalls) |

This feature records only the history. What a horse, a sword, a suit of armor, a bowl of noodles or a persimmon costs in Rokugan stays
with the money skill and the GM. No code, map or canon changes.

## User Scenarios & Testing

In its own parts, split under the 20,000-byte md-size bar from the start (2026-12-14):

- [`spec/01-user-scenarios.md`](spec/01-user-scenarios.md): the three stories, one per issue, each question restated.
- [`spec/02-acceptance-and-edge-cases.md`](spec/02-acceptance-and-edge-cases.md): the acceptance scenarios all three share, the searches,
  and the edge cases.

## Requirements

- **FR-001**: Every part and every figure of each issue gets, in the reply on that issue, its fragment file, its verdict and what is still
  open (`research/money-requests.md`, "An answer returns").
- **FR-002**: One reply per issue, posted on that issue, so each is verified and closed on its own; gm-assistant, the asker, closes it, and
  this project never does (`research/money-requests.md`). This spec's choice, for `spec-fidelity` to rule on: an issue whose
  questions are written is answered without waiting for the others.
- **FR-003**: The findings are written into the record under the citation rules (`research/CLAUDE.md`), in new money questions tagged with
  `subject=money` first and no drawing page, and checked by the record checks the change owes (`research/record-checks.md`; `make
  record-owed` names them). This spec's choice, for `spec-fidelity` to rule on: one new question for each of the issues' eleven questions
  (#29 Q1-Q4, #30 Q1-Q4, #31 Q1-Q3), except that whether #31 Q3 is a new question or is written into 0272 ("What did fruit cost?",
  already in the money section beside it, unread here) is the plan's; one that does not fit under the 20,000-byte prose cap splits
  along Japan and China (as 480 chose).
- **FR-004**: A write session writes at most four questions and ten new registry keys (`research/CLAUDE.md`, "A write session caps at four
  questions and ten new registry keys"); what does not fit goes to a continuation session. Eleven questions (ten new ones, if #31 Q3 is written
  into 0272) take at least three write sessions; which questions go in which session is the plan's.
- **FR-005**: The feature closes with `make impl-check F=488`. No code decides any of these prices: each new question has its line in
  `implementation-check.md` (`- NNNN: no code implements it - consumed by gm-assistant's money skill; searched: grep -rn '<the
  question's terms>' l7r pool`), the grep run in the write session.
- **FR-006**: A nearest figure is not an answer: each verdict is one of the four; a figure the record holds only a nearest for is SILENT,
  the nearest and the leads not tried named under "what is still open".
- **FR-007**: Findings state the history as found. No fragment says what a horse, a sword, armor, street food or fruit costs in Rokugan;
  no code, map or canon file changes.
- **FR-008**: Each price or wage stands beside the same place and period's day wage, the wage's source said (where none is found,
  acceptance scenario 2's exception); two sources that disagree are both given; a figure from one source only says so.
- **FR-009**: The comparative rows the issues name (medieval Lucca and Marseille horses, the Regency carriage horse) are comparative
  sources (`research/CLAUDE.md`, "Comparative money sources"): quoted as such where the canon is quoted, and never the answer to a
  Japanese or Chinese figure (acceptance scenario 6).

## Success Criteria

- **SC-001** (FR-001, FR-002, FR-006): each of #29, #30 and #31 has one reply on it in which every part and figure carries a fragment
  file, a verdict and what is still open.
- **SC-002** (FR-003, FR-004, FR-005): `make record-owed` shows no unanswered unit for the touched questions at landing, no write session
  writes more than four questions or ten new registry keys (this spec's test: each session's brief and its reservations), and `make
  impl-check F=488` reports nothing missing.
- **SC-003** (FR-007, FR-008, FR-009): no fragment states a Rokugani price, every price or wage that has a wage beside it names where that
  wage comes from, and no Japanese or Chinese figure rests on a comparative row, as the check rounds read them.

## Review history

- 2026-12-14, round 1: CHANGES REQUIRED, 1 item (approval sentence matches money-requests.md), applied.
- 2026-12-14, round 2: FAITHFUL.

## Assumptions

- Which sources the passes try is the plan's choice; a lead still unreadable after one try is named as open.
- The three issues share this one feature, as the dispatch and `request.md` hold them; each issue's reply stands alone (FR-002).
