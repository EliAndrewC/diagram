# Feature 506: money research - funerals, graves and memorial rites (diagram#34), weddings and the rites of a life (diagram#35)

**Feature Branch**: none (main, by a paperwork tree)

**Created**: 2026-12-22

**Status**: Draft

**Affects**: research record

**Approved**: the GM, 2026-12-22, "just kind of do those issues as they come up and as you have research slots for them"

The GM asked this session to "keep an eye out for new GitHub issues being filed that are about more research for you to do" and to do them
as they come (`request.md`, "2026-12-22, about 10:20 AM Eastern"). Both issues were filed that day. The grouping is the coordinating
session's, not the GM's: these two are the rites of a death and of a life, and rest on much the same sources. Feature 504 (#32, #33, #39)
goes before; #36, #37 and #38 go in a later feature.

**Input**: `request.md` (issues #34 and #35 verbatim) alone. The search passes (one an issue) are running as this spec is written; their
findings, which sources they try and what they read are the plan's, and this spec holds no finding and no verdict.

## Why

Two requests from gm-assistant's money skill, each asking what its ledger lacks:

- **#34, a death** (four questions): the funeral, the grave, posthumous names and memorial services, a household's yearly dues to its
  temple. The issue: "The skill has nothing on religious fees but the shrine builder's rites (0258: a parent shrine's installation fee);
  its setting has temples that lend money and take gifts".
- **#35, a life** (four questions): a wedding; the trousseau and dowry; birth, coming-of-age and the sixtieth birthday; prayers, amulets,
  exorcism and divination. The issue: "The skill has no religious or life-rite costs; its setting has the Temple of Benten lending for
  weddings and dowries".

The GM's own words, quoted by both issues, and where each is met:

| The GM's words (dictated, 2026-12-22) | Met by |
|---|---|
| "a lot of examples of this that were grounded in real historical research so that we understood the range of such things and what these things cost in different time periods" | FR-010 |
| "I probably don't want to just automatically apply those things to the fictional setting of Rokugan, but I would love it if our research did have those numbers" | FR-007 |

This feature records only the history. What a funeral, a wedding or an amulet costs in Rokugan stays with the money skill and the GM. No
code, map or canon changes.

## User Scenarios & Testing

In its own parts, under the 20,000-byte md-size bar:

- [`spec/01-user-scenarios.md`](spec/01-user-scenarios.md): the two stories, one an issue, each question restated.
- [`spec/02-acceptance-and-edge-cases.md`](spec/02-acceptance-and-edge-cases.md): the acceptance scenarios both share, the neighbors, the
  searches, and the edge cases.

## Requirements

- **FR-001**: Every part and every figure of each issue gets, in the reply on that issue, its fragment file, its verdict and what is still
  open (`research/money-requests.md`, "An answer returns").
- **FR-002**: One reply an issue, posted on that issue, so each is verified and closed on its own; gm-assistant, the asker, closes it, and
  this project never does (`research/money-requests.md`). An issue whose questions are written is answered without waiting for the other
  (this spec's choice, as 504's).
- **FR-003**: The findings are written into the record under the citation rules (`research/CLAUDE.md`), in new money questions tagged with
  `subject=money` first and no drawing page, and checked by the record checks the change owes (`research/record-checks.md`; `make
  record-owed` names them). This spec's choice: one new question for each of the issues' eight questions (#34 Q1-Q4, #35 Q1-Q4); one that
  does not fit under the 20,000-byte prose cap splits along Japan and China, or along the rites its question names, and no finding is
  trimmed to fit.
- **FR-004**: One queue an issue. A write session writes at most four questions and ten new registry keys (`research/CLAUDE.md`); what
  does not fit goes to a continuation session.
- **FR-005**: The feature closes with `make impl-check F=506`. No code decides any of these prices: each new question has its line in
  `implementation-check.md` (`- NNNN: no code implements it - consumed by gm-assistant's money skill; searched: grep -rn '<the
  question's terms>' l7r pool`), the grep run in the write session.
- **FR-006**: A nearest figure is not an answer: each verdict is one of the four; a figure the record holds only a nearest for is SILENT,
  the nearest and the leads not tried named under "what is still open".
- **FR-007**: Findings state the history as found. No fragment says what a rite, a grave or a dowry costs in Rokugan; no code, map or
  canon file changes.
- **FR-008**: Each price, fee, gift or payment stands beside the same place and period's day wage, the wage's source said, so that it
  "reads in laborer-days" (where none is found, acceptance scenario 2's exception); two sources that disagree are both given; a figure
  from one source only says so.
- **FR-009**: A figure another question of the record already holds is answered BY REFERENCE, its file named with the figure, and is neither
  searched nor written twice. Only a figure held is answered so: where the other question found nothing, or only a nearest figure, this
  feature searches and answers that part itself, and names the earlier silence as a lead. The overlaps are listed in acceptance scenario 5.
  What another open request asks stays with it: a midwife's fee is diagram#38 Q1's, and the reply on #35 Q3 names it as answered there; the
  interest on a loan for a wedding or a dowry, and a temple's lending, are diagram#38 Q4's and diagram#50's; a travel pass from a temple is
  diagram#36's; the repair of a temple's buildings is diagram#37's (a levy on parishioners for rebuilding is #34 Q4's).
- **FR-010**: Each question gives the RANGE, "cheapest to dearest, by class of customer", and how the figure "moved OVER TIME": early Edo
  (the seventeenth century), middle (the eighteenth), late (1800 to the Restoration), "and Muromachi or Sengoku where a figure survives",
  each figure beside the same place and period's day wage. A period or a class for which nothing is found is named as empty in the
  question and in the reply.

## Success Criteria

- **SC-001** (FR-001, FR-002, FR-006, FR-009, FR-010): each of #34 and #35 has one reply on it in which every part and figure carries a
  fragment file, a verdict and what is still open, and which says, for each question, which periods and classes hold a figure and which
  are empty.
- **SC-002** (FR-003, FR-004, FR-005): `make record-owed` shows no unanswered unit for the touched questions at landing, no write session
  writes more than four questions or ten new registry keys (its brief and its reservations), and `make impl-check F=506` reports nothing
  missing.
- **SC-003** (FR-007, FR-008): no fragment states a Rokugani price, and every price that has a day wage beside it names where that wage
  comes from, as the check rounds read them.

## Review history

- 2026-12-22, round 1: CHANGES REQUIRED, 3 items (a recorded silence no answer; the canon list's missed lines and search; the midwife's
  fee), applied.
- 2026-12-22, round 2: FAITHFUL.

## Assumptions

- Which sources the passes try is the plan's choice; a lead still unreadable after one try is named as open.
- The two issues share this one feature, as `request.md` holds them; each issue's reply stands alone (FR-002).
