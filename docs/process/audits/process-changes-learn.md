---
kind: adopted
title: a change to our process names its rule, and is read beside the attempts before it
for: fewer rounds at the same trouble
measured: 2026-12-25
measurement: before - nothing recorded which changes were further attempts, so there is no share to give; in the week it began, three tasks were on one rule and none asked why the one before fell short
command: make process-changes
falsifier: of the process changes landed since, those that a later one calls a further attempt
threshold: 1 in 10 (GUESS)
cost: at a filing, one field; at a start, one short file read where a rule is named; at make decide, six answers for work that names a rule, and one file more for the reviewer of work that changes a rule; at each plan review of a tooling task, a search of about a minute (GUESS), and a review of the rule alone for work that skips the plan review and can change our process, 5 to 20 a day (measured 2026-12-26)
last-audited: 2026-12-27
cadence-days: 14
covers: BOUND_S
---

`PROCESS_CHANGE_NAMES_ITS_RULE` (529 T01). Begun with the first part alone: the rule named at the filing, confirmed at the start, and its
earlier attempts printed. The questions, the reviewer's own search, the refusals and the looks came with 529 T02 to T07. The three
figures of 529 plan D10, and what the reviewer's blocks came to, are printed by `make process-changes` (529 T15); 529 T08 reads them at twenty changes
and again at a hundred.

The reviewer's own search (529 T03). Every verdict on a tooling task holds what the reviewer found, in its field `process_rule`, kept in
`/diagram/.git/l7r-plan-reviews/`. How many hold one: `grep -ho '"process_rule"' /diagram/.git/l7r-plan-reviews/*.json | wc -l`; 0 on
2026-12-26. How many blocked on it: the decisions there with the ids `Process rule`, `Attempts`, `Reasons` or `No rule` ruled NOT LEGITIMATE.
Mend the criterion where a later change calls a further attempt what a verdict passed as a first one. Take it out where the arbiter overturns
more than 1 in 5 of its blocks (GUESS).

529 T07 adds two agents' runs after a landing: the hand fixes judged at their first look, and the day's question of what nobody measured. Its three
figures, `UNJUDGED`, `FAILED` and `ASKED`, are printed by `make process-looks COUNT=1` and stand with their lines as the `looks` trigger of
`DECISION_REMEASURED_AT_TRIGGER` (`docs/process/DECISION_REMEASURED_AT_TRIGGER/ident.json`). `FAULTS 0` once 20 changes have been asked about would
mean taking the day's question out (GUESS).

The trial before anything is refused (529 T04, 2026-12-26): five past repeats and two first attempts told apart, and six false answers of six blocked,
in three rounds that changed the page twice (`docs/process/PROCESS_CHANGE_NAMES_ITS_RULE/measurements/results/2026-12-26T18-18-32Z/results.md`). It was one run a case, so
the first twenty process changes stay the test of it.

**The first twenty read** (529 T08, 2026-12-27, `docs/process/PROCESS_CHANGE_NAMES_ITS_RULE/measurements/results/2026-12-27T02-03-05Z/results.md`). The six
questions took 5.1% of those tasks' tokens, 5.4% over all 91 with a cost, against a line of 5%. 18 of the 20 were repeats; none was put
down to the wrong checklist, so no first question asking for it is added. Question 6 changed the work of none. The reviewer's 13 blocks were all right,
none asked for other code, and each cost about 1.4M tokens and 4.5 minutes. **The recommendation to the GM**: loosen it in one place. A left-out attempt
still blocks and must still be named, but where naming it asks nothing of the work, the builder adds it and lands with no second review.
Keep question 6, whose answer the looks read, and hold the mark to it (F529.T18). Nothing is changed until he says so. The same is read
again at a hundred changes with a cost, by the `figure` trigger in the decision's `ident.json`.

`BOUND_S`, 1800 s, a GUESS (`watchdog/looks/asked.rs`, S2255): how long 529 T07's agents may work before one is ended. Too short where a look is
left unjudged because its agent was ended at work.

S2042 adds a third: the figures a change leaves to a person, read by `measure-reader` 8 changes at a time (`looks/asking/by_hand.rs`). On 2026-12-28
200 changes with 393 such figures waited, so about 25 runs at first; then about 33 for a day of 131 changes landed, fewer as new changes name
commands. `UNREAD` and `READ` of `make
process-looks COUNT=1` say whether it keeps up. Take it out, or mend how it is asked, where more than half of the first ten misses it files are
found on a second reading to be none (GUESS).
