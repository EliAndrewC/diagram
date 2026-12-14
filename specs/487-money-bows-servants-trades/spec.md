# Feature 487: money research - bows and bowstrings (diagram#26), household servants by rank (diagram#27), the trades by grade (diagram#28)

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-14

**Status**: Draft

**Affects**: research record

**Approved**: the GM, 2026-12-14, "I filed a few more research issues in Github so please take those research tasks now"

The GM asked this session to take the research issues he filed (2026-12-14: "I filed a few more research issues in Github so please
take those research tasks now"); gm-assistant noted on #25 of #27 and #28: "Both are pre-approved, as with the earlier money requests".
A money research request gm-assistant opens for him is approved by his asking (`research/money-requests.md`).

**Input**: `request.md` (issues #26, #27 and #28 verbatim) alone. The search passes (one per issue) are running as this spec is written;
their findings, which sources they try and what they read are the plan's, and this spec holds no finding and no verdict.

## Why

Three requests from gm-assistant's money skill, each asking what its ledger lacks:

- **#26, bows and bowstrings** (one question): what a bow and a bowstring cost at an ordinary and a fine grade, a bowyer's days per bow,
  the bamboo's seasoning and the strings an archer went through. The issue's canon beside it: "none on bows; the ledger's unskilled day
  is 12.5 sen, the skilled day 17-34 sen, and the 2017 working figure for a samurai wakizashi is 1.5 koku." Arrows were answered in 0263.
- **#27, household servants by rank** (four questions), in the GM's dictated words (2026-12-13): *"I'm especially interested in different
  classes of servant. Like some servants do menial labor, some do more skilled labor, some represent the household to guests, etc.
  Presumably there are wage differences."* The issue names 0115 (how household servants were hired) as "the neighbor to read first" and
  0252 (Regency England, scullion to butler) as the only ladder the ledger has.
- **#28, the trades by grade** (four questions), in the GM's dictated words (2026-12-13): *"there's a lot of middle ground between
  unskilled and highly skilled. Do we know what a stable groomsman expects to make? A carpenter? A master carpenter? A tutor? An
  embroiderer? A fletcher? A cartmaker?"* The ledger has one band for every skilled trade, 17-34 sen a day against an unskilled 12.5
  (the issue, citing 0275).

Where each thing the GM named is asked, recorded here so none is dropped. The trade rows follow the issue's own questions; in the servant
rows, which rank is "menial" and which "more skilled" is this spec's reading, not the issue's (only the *wakato* who "received or announced callers" and
the *oku jochu* who "received women callers" are in the issue's words):

| The GM's words | Asked in |
|---|---|
| "menial labor" | #27 Q1 (sandal-bearer, errand men, *chugen*), #27 Q2 (the kitchen and scrubbing maid, *gejo*) |
| "more skilled labor" | #27 Q1 (the groom, *umatori*, *betto*), #27 Q2 (the upper maid who served at table) |
| "represent the household to guests" | #27 Q1 (the *wakato*), #27 Q2 (the *oku jochu*), #27 Q3 (the *yonin*, the chief clerk, the *banto*) |
| "a stable groomsman" | #28 Q2 (a groom for hire, a post station or a merchant; the samurai household's live-in groom is #27 Q1) |
| "A carpenter? A master carpenter?" | #28 Q1 (apprentice, journeyman, master builder) |
| "A tutor?" | #28 Q3 (the *terakoya* teacher and the household tutor) |
| "An embroiderer? A fletcher?" | #28 Q4 |
| "A cartmaker?" | #28 Q2 (the cartwright, *kurumadaiku*) |

This feature records only the history. What a bow, a servant or a carpenter costs in Rokugan stays with the money skill and the GM. No
code, map or canon changes.

## User Scenarios & Testing

In its own part: [`spec/01-user-scenarios.md`](spec/01-user-scenarios.md) (split under the md-size bar, 2026-12-14).

## Requirements

- **FR-001**: Every part and every figure of each issue gets, in the reply on that issue, its fragment file, its verdict and what is still
  open (`research/money-requests.md`, "An answer returns").
- **FR-002**: One reply per issue, posted on that issue, so each is verified and closed on its own; gm-assistant, the asker, closes it, and
  this project never does (`research/money-requests.md`). This spec's choice, for `spec-fidelity` to rule on: an issue whose
  questions are written is answered without waiting for the others.
- **FR-003**: The findings are written into the record under the citation rules (`research/CLAUDE.md`), in new money questions tagged with
  `subject=money` first and no drawing page, and checked by the record checks the change owes (`research/record-checks.md`; `make
  record-owed` names them). This spec's choice: one new question for each of the issues' nine questions; one that does not fit under the
  20,000-byte prose cap splits along Japan and China (as 480 chose).
- **FR-004**: A write session writes at most four questions and ten new registry keys (`research/CLAUDE.md`, "A write session caps at four
  questions and ten new registry keys"); what does not fit goes to a continuation session. Nine questions take at least three write
  sessions; which questions go in which session is the plan's.
- **FR-005**: The feature closes with `make impl-check F=487`. No code decides any of these prices or wages: each new question has its line
  in `implementation-check.md` (`- NNNN: no code implements it - consumed by gm-assistant's money skill; searched: grep -rn '<the
  question's terms>' l7r pool`), the grep run in the write session.
- **FR-006**: A nearest figure is not an answer: each verdict is one of the four; a figure the record holds only a nearest for is SILENT,
  the nearest and the leads not tried named under "what is still open".
- **FR-007**: Findings state the history as found. No fragment says what a bow, a servant or a tradesman costs in Rokugan; no code, map or
  canon file changes.
- **FR-008**: Each price or wage stands beside the same place and period's day wage, the wage's source said (where none is found,
  acceptance scenario 2's exception); two sources that disagree are both given; a figure from one source only says so.
- **FR-009**: For #27, 0115 is read before any other neighbor is read or sorted and before any #27 pass not yet started is briefed,
  the #27 pass already running named as briefed without it, and 0115 is named in the reply on #27 before any #27 question is written;
  0252 answers no Japanese or Chinese figure (acceptance scenario 6).

## Success Criteria

- **SC-001** (FR-001, FR-002, FR-006): each of #26, #27 and #28 has one reply on it in which every part and figure carries a fragment file,
  a verdict and what is still open.
- **SC-002** (FR-003, FR-004, FR-005): `make record-owed` shows no unanswered unit for the touched questions at landing, no write session
  writes more than four questions or ten new registry keys (this spec's test: each session's brief and its reservations), and `make impl-check F=487` reports nothing missing.
- **SC-003** (FR-007, FR-008, FR-009): no fragment states a Rokugani price or wage, every price or wage that has a wage beside it names
  where that wage comes from, and no Japanese or Chinese figure rests on 0252, as the check rounds read them.

## Review history

- 2026-12-14, round 1: CHANGES REQUIRED, 2 items (0115 read first among neighbors; searches carry the issues' terms), applied.
- 2026-12-14, round 2: FAITHFUL.

## Assumptions

- Which sources the passes try is the plan's choice; a lead still unreadable after one try is named as open.
- The three issues share this one feature, as the dispatch and `request.md` hold them; each issue's reply stands alone (FR-002).
