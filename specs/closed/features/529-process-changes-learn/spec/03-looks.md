# 529 - What is expected, the looks afterwards, and what strictness is worth

Part of [`../spec.md`](../spec.md), split out under the 20,000-byte md-size bar. Its requirements are numbered with the others.

## What is expected, and the looks

- **FR-011** (US3): Before it is built, a process change writes down three things, each with the command that reads it and the line it must
  stay on the right side of: the figure that shows it works; the figure that shows it broke nothing else; and the count that shows it was used
  at all, judged when FR-013 says. Each has its value from before the change, where one can be taken. A figure no command can give is said to
  be so, with who reads it and how. Of the first figure it answers besides: could this look good while what was complained of goes on? If it
  could, another is taken, or what it cannot see is counted too. Each figure says whether a miss would be ongoing damage (FR-013). A change
  that owes an audit entry (`MECHANISM_ARRIVES_WITH_AUDIT`) writes its figures once, and the other place points to them.
- **FR-012** (US3): There are three looks, each due when both its count of tasks landed on `develop` and its time have passed since the change
  reached `develop`, and at the latest at three times its time, however few tasks have landed. All are knobs, each a GUESS taken from his
  orders of magnitude ("that's just approximate"):

  | look | tasks landed | time | at the latest |
  |---|---|---|---|
  | first | 10 | 1 hour | 3 hours |
  | second | 100 | 1 day | 3 days |
  | third | 1,000 | 1 week | 3 weeks |

  Count and time do not keep step. On 2026-12-24, 290 tasks were handed in, and on the four days before 145, 155, 111 and 221 (observed
  2026-12-25, method: the distinct tasks of the `done` lines with `handed_in` true in the pool's log, by UTC day). At 290 a day
  1,000 tasks take 3.4 days, so the time decides; at 111 they take 9 days, and the count does.
- **FR-013** (US3): The looks are a new kind of trigger in `ident.json`, built from the `figure` trigger's fields and the landings count, and
  listed by `make process-owed` with the rest. A tool that runs anyway takes the looks as they come due, so that nobody has to remember them,
  and records each figure with its command under the decision's measurements, in a way that does not restart a `landings` trigger's count.
  - Every figure on the right side: the line is recorded, nobody is woken, and no agent runs but those of FR-010 and FR-014.
  - A figure past its line, the use count apart: one task is filed, naming the rule, the look and the figures. It is a process change and a
    further attempt, so it answers FR-007. The change is not undone. "The priority of the task should depend on how big of a deal it is" (the
    third words): ongoing damage goes to the front of the queue and wakes the session; any other miss takes an ordinary place and wakes
    nobody. A miss is ongoing damage where its figure was marked beforehand as counting work lost, work stopped, or tokens or time wasted
    for as long as it goes on, and it stands at twice its line or worse: at half of it or less where it must stay above, and at any miss
    where the line is none at all (GUESSES, knobs).
  - The use count is judged at the third look, or at an earlier one where the change said it would be used by then. Short of its line there,
    it is a miss like any other; before that, "not used" is said and files nothing.
  - Another process change to the same figure within the span is named beside it, and neither is credited.
  - After the third look the trigger is done and is taken out of `ident.json`. The decision's other triggers stand as they were.
- **FR-014** (US3): At every look, one agent asks what nobody thought to measure. It is one run a day at most, over every change with any look
  come due since the last run, given their rules, expectations and figures. It names at most one thing a change, with the command that would
  show it, or nothing. It takes no measurement itself, and what it names is filed only where that command shows a fault. No other agent has a
  part in a look, but for FR-010's judging of hand fixes.

## What the strictness is worth

- **FR-018** (US2): The reviewer's strictness is measured both ways, since the GM wants it wrong in neither direction: "how much the
  strictness actually helps, and then also how many tokens it costs and how much time it costs" (the third words). The figures: blocks borne
  out, where the answer accepted later holds what the block asked for; blocks that were wrong, withdrawn or ruled against; repeats let
  through, which a later look or task shows; and the tokens and minutes of the reviews and of the rounds they caused. They are read after the
  first twenty process changes and again after the first hundred (GUESSES), and go to the GM each time with a recommendation to loosen, to
  tighten or to leave it.
