# Feature 514: money research - debt (diagram#50), the care of clothes (diagram#51)

**Feature Branch**: none (main, in a paperwork tree)

**Created**: 2026-12-23

**Status**: Draft

**Affects**: research record

**Approved**: the GM, 2026-12-22, "just kind of do those issues as they come up and as you have research slots for them"

The GM asked this project to "keep an eye out for new GitHub issues being filed that are about more research for you to do" and to do them
as they come (`request.md`, "2026-12-22, about 10:20 AM Eastern"). Both issues were filed that day. The grouping is the session's, not the
GM's: together they make three queues.

**Input**: `request.md` (issues #50 and #51 verbatim) alone. The search passes follow this spec; which sources they try and what they read
are the plan's, and this spec holds no finding and no verdict.

## Why

Two requests from gm-assistant's money skill:

- **#50, debt** (four questions): interest by lender, borrower and period; collecting a debt; default, bankruptcy and cancellation; who was
  in debt, and how deep. The issue: "The money skill's only interest figure is a canon rule from the GM's 2013 notes: 15-20% a year in
  cities, ~25% in the countryside including fees."
- **#51, clothing care** (four questions): sewing from the customer's cloth; mending; washing and re-dyeing; the secondhand clothes trade.
  The issue: "nothing prices the work done on clothes a household already owns, or what an old garment fetched."

The GM's own words of 2026-12-22 (dictated), and where each is met:

| The GM's words | Met by |
|---|---|
| "Do we have much in the way of research on debt and debt collection?" | #50 Q1 to Q4 |
| "I think we may have even indicated that, like, 20% is, like, a standard debt, uh, kind of interest rate, like 20% annually" | #50 Q1 |
| "if you wanted to bring some clothing into a seamstress to have it hemmed or to have a torn item of clothing repaired, what does that probably cost?" | #51 Q1 and Q2 |
| "new research tasks that we can throw out that really do represent things that we are likely to encounter in our setting and, like, in my game" | #51 Q1 to Q4 |

"what do nails cost?" stands in the same words of #51 and in none of its questions: it is not this feature's.

This feature records only the history. No code, map or canon changes.

## User Scenarios & Testing

In its own parts, under the 20,000-byte md-size bar:

- [`spec/01-user-scenarios.md`](spec/01-user-scenarios.md): the two stories, one an issue, each question restated.
- [`spec/02-acceptance-and-edge-cases.md`](spec/02-acceptance-and-edge-cases.md): the acceptance scenarios both share, the canon, the
  neighbors, the searches, and the edge cases.

## Requirements

- **FR-001**: Every part and every figure of each issue gets, in the reply on that issue, its fragment file, its verdict and what is still
  open (`research/money-requests.md`, "An answer returns").
- **FR-002**: One reply an issue, posted on that issue, so each is verified and closed on its own; gm-assistant, the asker, closes it, and
  this project never does (`research/money-requests.md`). An issue whose questions are written is answered without waiting for the other's
  (this spec's choice, as 513's).
- **FR-003**: The findings are written into the record under the citation rules (`research/CLAUDE.md`), in new money questions tagged with
  `subject=money` first and no drawing page, and checked by the record checks the change owes (`research/record-checks.md`; `make
  record-owed` names them). This spec's choice: one new question for each of the issues' eight questions (#50 Q1-Q4, #51 Q1-Q4); one that
  does not fit under the 20,000-byte prose cap splits along Japan and China, or along the topics its question names, and no finding is
  trimmed to fit. Comparative figures stand in none of the eight (FR-011).
- **FR-004**: Three queues, of two, two and four questions, the last in two write sessions of two each (this spec's choice, as 513's). A
  write session writes at most four questions, a comparative one counted among them, and ten new registry keys (`research/CLAUDE.md`);
  what does not fit goes to a continuation session.
- **FR-005**: The feature closes with `make impl-check F=514`. No code decides any of these figures: each new question has its line in
  `implementation-check.md` (`- NNNN: no code implements it - consumed by gm-assistant's money skill; searched: grep -rn '<the
  question's terms>' l7r pool`), the grep run in the write session.
- **FR-006**: A nearest figure is not an answer: each verdict is one of the four; a figure the record holds only a nearest for is SILENT,
  the nearest and the leads not tried named under "what is still open".
- **FR-007**: Findings state the history as found. No fragment says what a loan or a mended garment costs in Rokugan; no code, map or canon
  file changes.
- **FR-008**: Each sum of money (a price, a wage, a sewing or washing charge, a debt, a debt service sum) stands beside the same place and
  period's day wages (0250, 0275), the wage's source said (acceptance scenario 2 gives the exceptions). #51 asks it of "each figure"; for
  #50, whose issue names no wage, it is this spec's choice. Two sources that disagree are both given; a figure from one source only says
  so.
- **FR-009**: What another question of the record already answers is answered BY REFERENCE, its file named with the figure it holds, and is
  neither searched nor written twice. The overlaps are listed in acceptance scenario 5, among them questions that other features have
  written or are to write and that have not landed: an answer by reference waits until the file it names exists on the queue's base, and
  if that file does not land, or is silent on the part, this feature searches and answers the part itself.
- **FR-010**: Each question gives "the range, how it varied by place, period and grade" (#51's words; for #50, "each period where it differs
  (early, middle, late Edo; Ming and Qing)"): its figures by period AND by place, Japan first, then China (#51 Q3 asks Japan alone: what is
  found for China stands after it, and none found is no gap). The periods: Japan's seventeenth century, eighteenth, and 1800 to the
  Restoration, and earlier where a figure survives; China's Ming and Qing by the source's own date. #50 also by lender and borrower, #51 by
  garment, job, condition and grade (of the cloth, the garment or the work, as the source grades it: this spec's reading). A period, place,
  lender, borrower, grade or kind for which nothing is found is named as empty in the question and in the reply.
- **FR-011**: A figure or custom from another society (Europe, Korea) goes in a question of its own, beside the eight, tagged
  `subject=comparative,money`, each source carrying the kind `comparative` (`research/CLAUDE.md`, "Comparative money sources"). The issues'
  own words ("European cases welcome as labeled comparative"; "other pre-modern cases welcome as labeled comparative") are the asking that
  rule requires. The issue's own question names the comparative question by file, cites none of its sources and holds no comparative block.
  A comparative figure carries no verdict and lifts none. Such figures are "welcome", not owed: none found is no gap in an answer.
- **FR-012**: "Check Goldsmith's `12-20%` against its sources" (#50 Q1). Its sources first: the passes try to learn which works Goldsmith's
  early-Tokugawa chapter cites for the figures below, from the book or from a work that names them, and read those that can be read; the
  question says which were identified, which were read and which were not found. Beside this, and not in its place, each figure the issue
  takes from that chapter (city moneylenders and bankers `12-20%`, higher with charges; Osaka banking houses `12-15%`; daimyo borrowing at
  `12-15%` against future rice crops; "ten large houses over some 150 smaller ones by 1675") is set beside what the other sources found say
  for the same lender and time, and is said to be borne out, contradicted or not checkable, with why. The summary in gm-assistant's file
  is a lead and is never cited. The book is on the download list already (`research/to-download/part-024.md`, entry 311: "a print book the
  GM owns; no public full text found"): while it is unread the question says so, and the reply names it under what is still open.

## Success Criteria

- **SC-001** (FR-001, FR-002, FR-006, FR-009 to FR-012): each of #50 and #51 has one reply on it in which every part and figure carries a
  fragment file, a verdict and what is still open, and which says which periods, places, lenders, borrowers, garments, jobs,
  conditions and grades hold a figure and which are empty; the reply on #50 says which of Goldsmith's own sources were identified, read or
  not found.
- **SC-002** (FR-003, FR-004, FR-005): `make record-owed` shows no unanswered unit for the touched questions at landing, no write session
  writes more than four questions or ten new registry keys (its brief and its reservations), and `make impl-check F=514` reports nothing
  missing.
- **SC-003** (FR-007, FR-008, FR-011): every sum of money in the new questions has its day wage beside it, says that none was found, or
  stands under one of acceptance scenario 2's exceptions; no fragment prices anything in Rokugan; and no question without the tag
  `comparative` cites a source of that kind, as `make record` and the check rounds read them.

## Review history

- 2026-12-23, round 1: CHANGES REQUIRED, 5 items (FR-012 asks for Goldsmith's own sources; the rates by period left to 507's question, the
  country pawnbroker added; 0424 struck as a samurai house's income, which no question holds; the setting search's terms and the lines it
  missed; SC-003 squared with scenario 2's exceptions), applied, with its two asides.
- 2026-12-23, round 2: FAITHFUL.

## Assumptions

- Which sources the passes try is the plan's choice; a lead still unreadable after one try is named as open.
- The two issues share this one feature, as `request.md` holds them; each issue's reply stands alone (FR-002).
