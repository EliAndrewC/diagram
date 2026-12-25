# Feature 515: money research - small metal goods (diagram#52), light and heat (diagram#53)

**Feature Branch**: none (main, in a paperwork tree)

**Created**: 2026-12-23

**Status**: Draft

**Affects**: research record

**Approved**: the GM, 2026-12-22, "just kind of do those issues as they come up and as you have research slots for them"

The GM asked this project to "keep an eye out for new GitHub issues being filed that are about more research for you to do" and to do them
as they come (`request.md`, "2026-12-22, about 10:20 AM Eastern"). Both issues were filed that day. The grouping is the session's, not the
GM's: the two make two queues, one an issue.

**Input**: `request.md` (issues #52 and #53 verbatim) alone. The search passes follow this spec; which sources they try and what they read
are the plan's, and this spec holds no finding and no verdict.

## Why

Two requests from gm-assistant's money skill:

- **#52, small metal goods** (four questions): nails; hinges, locks and keys; needles, scissors and small iron; pots, kettles and the
  tinker. The issue: "The ledger prices knives (#8) and a smith's inputs (#19) but no hardware. The GM asked first what nails cost."
- **#53, light and heat** (four questions): lamp oil and the hours of light it gave; candles; lanterns; braziers and fire-making. The
  issue: "The ledger prices charcoal (#11) but no light. Light after dark was a real cost that shaped when people worked and slept."

The GM's own words of 2026-12-22 (dictated), and where each is met:

| The GM's words | Met by |
|---|---|
| "if we just, like, thought about any given aspect of daily life, then there's probably a lot of questions about, like, what do nails cost?" | #52 Q1 first; #52 Q2 to Q4 and #53 Q1 to Q4 for daily life |
| "new research tasks that we can throw out that really do represent things that we are likely to encounter in our setting and, like, in my game" | #52 Q1 to Q4, #53 Q1 to Q4 |

The seamstress and the torn clothing of the same words are diagram#51's (feature 514), and not this feature's.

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
  (this spec's choice, as 514's).
- **FR-003**: The findings are written into the record under the citation rules (`research/CLAUDE.md`), in new money questions tagged with
  `subject=money` first and no drawing page, and checked by the record checks the change owes (`research/record-checks.md`; `make
  record-owed` names them). This spec's choice: one new question for each of the issues' eight questions; one that does not fit under the
  20,000-byte prose cap splits along Japan and China, or along the things its question names, and no finding is trimmed to fit.
  Comparative figures stand in none of the eight (FR-011).
- **FR-004**: Two queues of four questions, one an issue, each in two write sessions of two questions (this spec's choice, as 514's queue
  C). A write session writes at most four questions, a comparative one counted among them, and ten new registry keys
  (`research/CLAUDE.md`); what does not fit goes to a continuation session.
- **FR-005**: The feature closes with `make impl-check F=515`. No code decides any of these figures: each new question has its line in
  `implementation-check.md` (`- NNNN: no code implements it - consumed by gm-assistant's money skill; searched: grep -rn '<the
  question's terms>' l7r pool`), the grep run in the write session.
- **FR-006**: A nearest figure is not an answer: each verdict is one of the four; a figure the record holds only a nearest for is SILENT,
  the nearest and the leads not tried named under "what is still open".
- **FR-007**: Findings state the history as found. No fragment says what a nail or a sho of oil costs in Rokugan; no code, map or canon
  file changes.
- **FR-008**: "each figure beside the same place and period's day wages (0250, 0275), so it converts at the laborer-day" (both issues):
  each sum of money stands beside the same place and period's day wage, the wage's source said (acceptance scenario 2 gives the
  one exception, a wage not found). Two sources that disagree are both given; a figure from one source only says so.
- **FR-009**: What another question of the record already answers is answered BY REFERENCE, its file named with the figure it holds, and is
  neither searched nor written twice. The overlaps are listed in acceptance scenario 5, among them questions that other features are to
  write and that have not landed: an answer by reference waits until the file it names exists on the queue's base, and if that file does
  not land, or is silent on the part, this feature searches and answers the part itself.
- **FR-010**: Each question gives "the range, how it varied by place, period and grade" (both issues): its figures by period AND by place,
  AND by size, kind and grade as the source grades them; Japan first, then China (#52 Q3 and #53 Q3 and Q4 ask Japan alone in their
  "Region order", while each issue's opening asks "Ming/Qing China as comparison": what is found for China stands after Japan, and none
  found in those three is said and is no gap). The periods: Japan's seventeenth century, eighteenth, and 1800 to the Restoration, and
  earlier where a figure survives; China's Ming and Qing by the source's own date. A period, place, size, kind or grade for which nothing
  is found is named as empty in the question and in the reply.
- **FR-011**: A figure or custom from another society (Europe, Korea) goes in a question of its own, beside the eight, tagged
  `subject=comparative,money`, each source carrying the kind `comparative` (`research/CLAUDE.md`, "Comparative money sources"). The issues'
  own words ("other pre-modern cases welcome as labeled comparative") are the asking that rule requires. The issue's own question names the
  comparative question by file, cites none of its sources and holds no comparative block. A comparative figure carries no verdict and lifts
  none. Such figures are "welcome", not owed: none found is no gap in an answer.
- **FR-012**: The hours of light (#53 Q1 and Q2). "how many hours of light did a measure give in an ordinary dish lamp (*andon*)" and
  "burning hours" are answered from a source that states or measures them, with the wick or the candle's size, and the maker of the
  measurement and its date. A period text, a modern measurement of a period lamp or candle, and a figure worked here from an oil's weight
  and a rate of burning are three things, each labeled; a modern measurement may stand, dated, as a fact of the thing burned (this spec's
  reading: how fast an oil or a wax burns is no custom of its time). "how did they compare with oil for an hour's light" is answered first by
  a source that itself says how the two compared, with its place and date. This project's arithmetic, on a price and an hour count of the
  nearest place and decade, both ends shown, stands beside it, or in its place where no source compares them. The part is SILENT only
  where neither can be had.

## Success Criteria

- **SC-001** (FR-001, FR-002, FR-006, FR-009 to FR-012): each of #52 and #53 has one reply on it in which every part and figure carries a
  fragment file, a verdict and what is still open, and which says which periods, places, sizes, kinds and grades hold a figure and which
  are empty.
- **SC-002** (FR-003, FR-004, FR-005): `make record-owed` shows no unanswered unit for the touched questions at landing, no write session
  writes more than four questions or ten new registry keys (its brief and its reservations), and `make impl-check F=515` reports nothing
  missing.
- **SC-003** (FR-007, FR-008, FR-011): every sum of money in the new questions has its day wage beside it or, where none of
  that place and period was found, says so and has the nearest beside it (acceptance scenario 2's one exception); no fragment prices anything in Rokugan; and no question without the tag
  `comparative` cites a source of that kind, as `make record` and the check rounds read them.

## Review history

- 2026-12-23, round 1: CHANGES REQUIRED, 4 items (the exception for a building's or fleet's nails struck, so every sum has its day wage;
  lantern hire not made to wait on 507, whose passes hold only a re-papering; 0387, 0391, 0394 and 0416 described as they are; FR-012 takes
  a source's own comparison of candles with oil first), applied.
- 2026-12-23, round 2: FAITHFUL.

## Assumptions

- Which sources the passes try is the plan's choice; a lead still unreadable after one try is named as open.
- The two issues share this one feature, as `request.md` holds them; each issue's reply stands alone (FR-002).
