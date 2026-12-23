# Feature 521: money research - diviners, go-betweens and brokers (diagram#62), rewards, bounties and the watch (diagram#63), farm inputs (diagram#64), animals besides horses (diagram#65)

**Feature Branch**: none (main, in a paperwork tree)

**Created**: 2026-12-23

**Status**: Draft

**Affects**: research record

**Approved**: the GM, 2026-12-22, "just kind of do those issues as they come up and as you have research slots for them"

The GM asked this project to "keep an eye out for new GitHub issues being filed that are about more research for you to do" and to do them
as they come (`request.md`, "2026-12-22, about 10:20 AM Eastern"). The four issues were filed that day. The grouping is the session's, not
the GM's.

**Input**: `request.md` (issues #62 to #65 verbatim) alone. The search passes follow this spec; which sources they try and what they read are
the plan's, and this spec holds no verdict.

## Why

Four requests from gm-assistant's money skill:

- **#62, diviners, go-betweens and brokers** (four questions). The issue: "These professions run through the setting (the `/fortune` skill's
  soothsayers, weddings in #35, servants in #27 and #32), and none is priced."
- **#63, rewards, bounties and the watch** (four questions). The issue: "The `/bounty` skill and the law skill set prices on capture and
  information without a historical anchor."
- **#64, farm inputs** (four questions). The issue: "the ledger has his tools (#5) and land (#1) but not what went into the field each year.
  Purchased fertilizer was famously one of the largest."
- **#65, animals besides horses** (four questions). The issue: "Other animals are bought, kept and eaten in the setting, and falconry is a
  noble pastime."

The GM's own words of 2026-12-22 (dictated), quoted in each issue, and where each is met:

| The GM's words | Met by |
|---|---|
| "if we just, like, thought about any given aspect of daily life, then there's probably a lot of questions" | Q1 to Q4 of each issue |
| "new research tasks that we can throw out that really do represent things that we are likely to encounter in our setting and, like, in my game" | Q1 to Q4 of each issue |

The nails, the seamstress and the torn clothing of the same words are diagram#52's (feature 515) and diagram#51's (feature 514), and not
this feature's.

This feature records only the history. No code, map or canon changes.

## User Scenarios & Testing

In its own parts, under the 20,000-byte md-size bar:

- [`spec/01-user-scenarios.md`](spec/01-user-scenarios.md): the four stories, one an issue, each question restated, and the edge cases.
- [`spec/02-acceptance-and-neighbors.md`](spec/02-acceptance-and-neighbors.md): the acceptance scenarios all share, the canon and the
  neighbors.
- [`spec/03-searches.md`](spec/03-searches.md): the searches those lists rest on, their terms and every hit.

## Requirements

- **FR-001**: Every part and every figure of each issue gets, in the reply on that issue, its fragment file, its verdict and what is still
  open (`research/money-requests.md`, "An answer returns").
- **FR-002**: One reply an issue, posted on that issue, so each is verified and closed on its own; gm-assistant, the asker, closes it, and
  this project never does (`research/money-requests.md`). An issue whose questions are written is answered without waiting for the others'
  (this spec's choice, as 517's).
- **FR-003**: The findings are written into the record under the citation rules (`research/CLAUDE.md`), in new money questions tagged with
  `subject=money` first and no drawing page, and checked by the record checks the change owes (`research/record-checks.md`; `make
  record-owed` names them). This spec's choice: fourteen new questions for the issues' sixteen. #62 Q1 and Q2 share one (a reading, a day
  chosen and a site chosen, each a diviner's service), and so do #65 Q1 and #64 Q4 (one ox: its price, its keep
  and its hire); each issue question keeps its own parts, figures and verdicts in it. One that does not fit under the 20,000-byte prose cap
  splits along the things its question names, or along Japan and China, and no finding is trimmed to fit. Comparative figures stand in none
  of the fourteen (FR-011).
- **FR-004**: Three queues (this spec's choice): A for #62, B for #63, C for #64 and then #65, whose ox questions are one. Each has its search
  first, then its write sessions, then its checks; C has two such rounds. A write session writes at most four questions, a comparative one
  counted among them, and ten new registry keys (`research/CLAUDE.md`); what does not fit goes to a continuation session.
- **FR-005**: The feature closes with `make impl-check F=521`. No code decides any of these figures: each new question has its line in
  `implementation-check.md` (`- NNNN: no code implements it - consumed by gm-assistant's money skill; searched: grep -rnIiE '<the
  question's terms>' l7r pool`), the grep run in the write session.
- **FR-006**: A nearest figure is not an answer: each verdict is one of the four; a figure the record holds only a nearest for is SILENT,
  the nearest and the leads not tried named under "what is still open".
- **FR-007**: Findings state the history as found. No fragment says what a reading, a reward, a tan's fertilizer or a hawk costs in Rokugan;
  no code, map or canon file changes.
- **FR-008**: "each figure beside the same place and period's day wages (0250, 0275), so it converts at the laborer-day" (all four
  issues): each sum of money stands beside the same place and period's day wage, the wage's source said (acceptance scenario 2 gives the
  one exception, a wage not found). Two sources that disagree are both given; a figure from one source only says so.
- **FR-009**: What another question of the record already answers is answered BY REFERENCE, its file named with the figure it holds, and is
  neither searched nor written twice. The overlaps are listed in acceptance scenario 5, among them questions that other features have
  written and that have not landed: an answer by reference waits until the file it names exists on the queue's base, and if that file does
  not land, or is silent on the part, this feature searches and answers the part itself.
- **FR-010**: Each question gives "the range, how it varied by place, period and grade" (all four issues): its figures by period AND by
  place, AND by grade, class, crime and kind as the source grades them, in the issue question's own "Region order": Japan first, then China,
  but China first in #62 Q2 and #63 Q2. China in #62 Q1 is "fortune-tellers and geomancers", in #63 Q3 "the night watch", in #64 Q1 "bean
  cake" and in #64 Q4 "water buffalo". #63 Q4 and #64 Q3 name Japan alone, while each issue's opening asks "Ming/Qing China as comparison":
  for those two, what is found for China stands after Japan, and none found there is said and is no gap. The periods: Japan's seventeenth
  century, eighteenth, and 1800 to the Restoration, and earlier where a figure survives; China's Ming and Qing by the source's own date. A
  period, place, grade, crime or kind for which nothing is found is named as empty in the question and in the reply.
- **FR-011**: A figure or custom from another society (Europe, Korea) goes in a question of its own, beside the fourteen, tagged
  `subject=comparative,money`, each source carrying the kind `comparative` (`research/CLAUDE.md`, "Comparative money sources"). The issues'
  own words ("other pre-modern cases welcome as labeled comparative") are the asking that rule requires. The issue's own question names the
  comparative question by file, cites none of its sources and holds no comparative block. A comparative figure carries no verdict and lifts
  none. Such figures are "welcome", not owed: none found is no gap in an answer.
- **FR-012**: Fees (#62). A reading, a day chosen and a site chosen are three services, each with its own figure ("sen per reading or
  consultation"). A go-between's gift is given "as a sum or a share of the dowry", by class, with who gave it. A broker's take is given by
  "which side" paid it and as a share of the first year's wage where that wage is known.
- **FR-013**: Rewards, ransoms and the watch (#63). A reward stands "by crime", information and capture apart, a promise and a payment
  apart. A ransom stands "by victim's class", asked and paid apart. The watchman's pay is by the month; the ward's cost of its watch box and
  fire watch is a year's, and "per household" only as the source counts households or as this project's arithmetic with both ends shown. An
  informal helper's pay says "by whom".
- **FR-014**: What went into a field (#64). Fertilizer is given by the bale and by the tan a year "by crop"; night soil per household and per
  load, in money or in kind, with "who collected the money"; seed by the tan; a hire by the day, with the driver, or by the tan or season
  where the source has only that, said so.
- **FR-015**: Animals (#65). An ox, a hen, an egg, a dog "by kind" (guard, hunting, lapdog) and a hawk each have a price, and the ox and the
  hawk a year's keep, the hawk's keeper's wage and its feed apart. "who ate eggs" and "who was allowed to hunt with one" are answered from
  sources of the time or named historians.

## Success Criteria

- **SC-001** (FR-001, FR-002, FR-006, FR-009 to FR-015): each of #62, #63, #64 and #65 has one reply on it in which every part and figure
  carries a fragment file, a verdict and what is still open, and which says which periods, places, grades, crimes and kinds hold a figure and
  which are empty.
- **SC-002** (FR-003, FR-004, FR-005): `make record-owed` shows no unanswered unit for the touched questions at landing, no write session
  writes more than four questions or ten new registry keys (its brief and its reservations), and `make impl-check F=521` reports nothing
  missing.
- **SC-003** (FR-007, FR-008, FR-011): every sum of money in the new questions has its day wage beside it or, where none of
  that place and period was found, says so and has the nearest beside it (acceptance scenario 2's one exception); no fragment prices
  anything in Rokugan; and no question without the tag `comparative` cites a source of that kind, as `make record` and the check rounds
  read them.

## Review history

- 2026-12-23, round 1: CHANGES REQUIRED, 7 items, all in the lists of what the record and the canon hold (0048's hire of cattle; 0382's
  brokers outside Edo; 0391's gifts; 0364 and its search terms; 0174 and 0101 on night soil; 0529 struck and 0394 put right; the setting's
  rates of bounty), applied there and in the briefs that copy them.
- 2026-12-23, round 2: FAITHFUL.

## Assumptions

- Which sources the passes try is the plan's choice; a lead still unreadable after one try is named as open.
- The four issues share this one feature, as `request.md` holds them; each issue's reply stands alone (FR-002).
