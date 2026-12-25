# Feature 513: money research - European money through baskets and wages (diagram#48), The Complete Servant, a second pass (diagram#49)

**Feature Branch**: none (main, in a paperwork tree)

**Created**: 2026-12-23

**Status**: Draft

**Affects**: research record

**Approved**: the GM, 2026-12-22, "just kind of do those issues as they come up and as you have research slots for them"

The GM asked this project to "keep an eye out for new GitHub issues being filed that are about more research for you to do" and to do them
as they come (`request.md`, "2026-12-22, about 10:20 AM Eastern"). Both issues were filed that day. The grouping is the session's, not the
GM's: #49 says "The pound converts through the London 1820s era once diagram#48 gives one."

**Input**: `request.md` (issues #48 and #49 verbatim) alone. The search passes are running as this spec is written; their findings, which
sources they try and what they read are the plan's, and this spec holds no finding and no verdict.

## Why

Two requests from gm-assistant's money skill, both on European money, a yardstick beside the setting and never its price:

- **#48, European money through baskets and wages** (four questions): London and southern England in the 1820s; medieval Tuscany and
  Provence; the other European cities; where the method holds, and where a modern index takes over. The issue: "European money has no era:
  every English comparative row ... uses one flat rate, 145 sen a pound, from an old spreadsheet", and "Medieval Lucca and Marseille rows
  ... use "1 florin ~ 8 zeni" with no derivation."
- **#49, The Complete Servant (1825), a second pass** (four questions): fares and tariffs; pay beyond the wage, and the law of service;
  household quantities; an estate's accounts and the trades. The issue: "Please check each figure below against the archived book, quote
  it, and record it as COMPARATIVE (England 1825)."

The GM's own words of 2026-12-22 (dictated), and where each is met:

| The GM's words | Met by |
|---|---|
| "when it comes to prices in something like 'The Complete Servant,' which is gonna be in, like, shillings ... do we have similar things in place to make sure that we're doing our price conversions with the same level of rigor?" | #48 Q1 |
| "doing an apples for apples comparison instead of just using ... a blind inflation adjuster calculation" | #48 Q1 to Q4 |
| "I would have the same question about francs or lira or whatever currency was in use, pound sterling, uh from other pre-modern sources" | #48 Q2 and Q3 |
| "if we're looking at, like, a 20th-century source, then we can probably just mostly do a modern ... inflation-adjusted number" | #48 Q4 |
| "Do we feel like we have mined it as thoroughly as we can for data?" and "figure out what stuff in it we want to extract that isn't already in our notes" | #49 Q1 to Q4 |
| "it is, as you say, pre-industrial. So, that makes it extremely useful and reasonably applicable to our setting" | recorded as comparative, as the issue asks and `research/CLAUDE.md`, "Comparative money sources", requires (FR-007) |

This feature records only the history. No code, map or canon changes; the era files and the ledger's rows are gm-assistant's.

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
- **FR-003**: The findings are written into the record under the citation rules (`research/CLAUDE.md`), in new questions with no drawing
  page, and checked by the record checks the change owes (`research/record-checks.md`; `make record-owed` names them). This spec's choice:
  one new question for each of the issues' eight questions (#48 Q1-Q4, #49 Q1-Q4); one that does not fit under the 20,000-byte prose cap
  splits along the topics its question names, and no finding is trimmed to fit.
- **FR-004**: Three queues, of two, two and four questions, the last in two write sessions of two each (this spec's choice: a write session
  of four ran long). A write session writes at most four questions and ten new registry keys (`research/CLAUDE.md`); what does not fit goes
  to a continuation session.
- **FR-005**: The feature closes with `make impl-check F=513`. No code decides any of these figures: each new question has its line in
  `implementation-check.md` (`- NNNN: no code implements it - consumed by gm-assistant's money skill; searched: grep -rn '<the
  question's terms>' l7r pool`), the grep run in the write session.
- **FR-006**: A nearest figure is not an answer: each verdict is one of the four, given for the place and date the question names; a figure
  the record holds only a nearest for is SILENT, the nearest and the leads not tried named under "what is still open".
- **FR-007**: Every new question is tagged `subject=comparative,money` and every European source it cites carries the kind `comparative`
  (`research/CLAUDE.md`, "Comparative money sources"). The two issues, which the GM asked for by name, are the asking that rule requires. A
  verdict here speaks of Europe alone and never of the setting. No fragment converts a pound, a florin or any European sum into sen, zeni
  or koku, or says what a thing costs or a servant earns in Rokugan: that conversion is gm-assistant's, through the era the answer lets
  it build, and the reply hands it the parts (basket, laborer's day, coin content, rent). No code, map or canon file changes.
- **FR-008**: Each figure of #48 gives the money it is in, its date or span of years, its place, what it counts (a wage with or without
  food, by the day or the year; a basket and what is in it), and whether it is a source's record or a historian's reckoning. Where a sum
  is given in silver or gold, the content used is said. Two sources that disagree are both given; a figure from one source only says so.
- **FR-009**: What another question of the record already answers is answered BY REFERENCE, its file named with the figure it holds, and is
  neither searched nor written twice: 0252 to 0254 hold the first pass over the book, 0249, 0286, 0288, 0297 and 0298 the baskets and
  the method. The overlaps are listed in acceptance scenario 5.
- **FR-010**: #48's answers show the range: Q1 for London and for the southern countryside, apart; Q2 by city and by dated year; Q3 by city
  and by date, at 1500, 1650, 1750 and 1820. A city, date or cell for which nothing is found is named as empty in the question and in the
  reply.
- **FR-011**: #49 is checked "against the archived book": every figure is quoted from the book's own text, never from the leads file, whose
  quotes "were altered by a spelling hook". The issue lists the figures by line; each is recorded, or named in the reply as left out for
  one of two reasons only: already held (its file named), or misread by the lead (what the book says given). A listed passage that states
  a term, a rule or a duty without a number is recorded as that term; where a figure was asked and the book gives none, the verdict is
  SILENT (FR-006). The still-room's figures, which the issue marks "lower priority", are taken last, after the rest of #49, and each is
  recorded as the others are: sugar and fruit per batch of wine or preserve, rose water per pound of roses, months before a wine is
  drinkable. What does not fit goes to a split question or a continuation session (FR-003, FR-004), and any figure not reached is named in
  the reply as still open.

## Success Criteria

- **SC-001** (FR-001, FR-002, FR-006, FR-009 to FR-011): each of #48 and #49 has one reply on it in which every part and figure carries a
  fragment file, a verdict and what is still open, and which says which cities, dates, posts and kinds hold a figure and which are empty.
- **SC-002** (FR-003, FR-004, FR-005): `make record-owed` shows no unanswered unit for the touched questions at landing, no write session
  writes more than four questions or ten new registry keys (its brief and its reservations), and `make impl-check F=513` reports nothing
  missing.
- **SC-003** (FR-007, FR-008): every new question is tagged `subject=comparative,money`, no fragment gives a European sum in sen, zeni or
  koku, and no question without that tag cites a source of the kind `comparative` that this feature adds, as `make record` and the check
  rounds read them.

## Review history

- 2026-12-23, round 1: CHANGES REQUIRED, 2 items (the still-room's figures taken last and recorded in full, not by representative rows;
  "no figure there" struck as a reason to leave an item out, a term without a number recorded and a missing figure SILENT), applied, with
  its two asides.
- 2026-12-23, round 2: FAITHFUL.

## Assumptions

- Which sources the passes try is the plan's choice; a lead still unreadable after one try is named as open.
- The two issues share this one feature, as `request.md` holds them; each issue's reply stands alone (FR-002).
