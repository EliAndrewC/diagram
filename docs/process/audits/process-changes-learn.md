---
kind: adopted
title: a change to our process names its rule, and is read beside the attempts before it
for: fewer rounds at the same trouble
measured: 2026-12-25
measurement: before - nothing recorded which changes were further attempts, so there is no share to give; in the week it began, three tasks were on one rule and none asked why the one before fell short
command: make rule-history RULE=COORDINATOR_KEPT_AWAKE.woken_only_to_act
falsifier: of the process changes landed since, those that a later one calls a further attempt
threshold: 1 in 10 (GUESS)
cost: at a filing, one field and a line told; at a start, one short file read where a rule is named; at make decide, a line told where none is, and one file more for the reviewer of work that changes a rule; at each plan review of a tooling task, a search of about a minute (GUESS), and a review of the rule alone for work that skips the plan review and can change our process, 5 to 20 a day (measured 2026-12-26)
last-audited: 2026-12-26
cadence-days: 14
---

`PROCESS_CHANGE_NAMES_ITS_RULE` (529 T01). Begun with the first part alone: the rule named at the filing, confirmed at the start, and its
earlier attempts printed. The questions, the reviewer's own search, the refusals and the looks come with 529 T02 to T07, and T05's command
takes the three figures of 529 plan D10, so until then a look can read only how many tasks name a rule:
`git grep -lE '^rule: (serves|changes|adds|none)' -- specs/`. Few of them among the new tooling tasks means that being told is not enough,
and T05's refusal should not wait.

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
