## 2026-12-24: the card states the local conditions, each a rule (523 T14)

- **Weighed**: the old decision gave three conditions in its text and five in the guard table's row it carried, the paid build's. Either the
  card keeps the five, or the three that 449 T73 left.
- **Taken**: the three, as `feature_complete`, `green_since_edit` and `merged_engine_green`. The engine delta, once a condition, is what
  `route_by_delta` decides. The row's bar on a run after a red gate is `green_since_edit`.
- **Rejected**: keeping the landing cohort's row from the old guard table here: the gated push runs that gate too, but it judges seeds, not
  these conditions. No decision owns it yet: filed as 524 T06.
- **Reopens**: more than 1 in 20 of the last 100 gated pushes (a GUESS) refused by one of these rules, each push taken as a task of its own,
  an upper bound.
- **Measurements**:
  - `results/2026-12-24T18-20-00Z/` - the lane's kept landing logs: 296 gated pushes, 5 refused, each by `conflict_refused_first`.

## 2026-11-22: a comment edit counts for every engine file (449 T247)

- **Weighed**: a Python file was compared without its docstrings, by a Python script, the last one left. Either the script stays for that,
  or a file git says changed has changed.
- **Taken**: the second, in `engine_listed`; a `.rs` file's comment had always counted for the route.
- **Rejected**: keeping the script (`ask:449-T158-codeid`).
- **Reopens**: a gated run spent on comments alone in more than 1 in 20 of the last 100 landed tasks (a GUESS).

## 2026-11-19: three kinds of file join the engine list (449 T218, 449 T223, 449 T231)

- **Weighed**: a hand-drawn sheet's `.svg`, a live map's `.notes.md` and `buildings/types.json` were on no list, so an edit of one landed
  DIRECT though the pool sweep judges the first two and every compound is drawn from the third. Either each joins, or the sweep misses
  those edits.
- **Taken**: all three join `engine_listed`.
- **Rejected**: adding what only the page reads (449 T231), and the frozen maps' notes (449 T223).
- **Reopens**: an edit that changes a drawing or a sweep's verdict and lands DIRECT.

## 2026-11-09: the paid build is deleted and its conditions kept (449 T73)

- **Weighed**: the GM asked that the tooling running tests on AWS be deleted, not ported (449 FR-001a). Either the conditions go with it, or
  those that ask nothing of the remote stay.
- **Taken**: the route, the merge conflict, and the three conditions stay, on the path a push already took with the remote off:
  `conflict_refused_first`, `feature_complete`, `green_since_edit`, `merged_engine_green`, `all_conditions_shown`.
- **Rejected**: the lookup of a verified record, the spend breaker and the remote switch as conditions: each answered a question about the
  remote.
- **Reopens**: tests run on a paid machine again.

## 2026-10-20: only the task being worked holds a landing (405 T32)

- **Weighed**: any open task of the feature held its landing, or the one being worked alone.
- **Taken**: the one being worked, which `feature_complete` reads; the rule is `LANDING_TAKES_FINISHED_WORK`'s.
- **Rejected**: any open task, and the marks that let a landing pass one.
- **Reopens**: with that decision.

## 2026-08-25: a green local run counts for the content it tested (130 research R2)

- **Weighed**: whether a landing whose engine content a local `make done` had passed is run again. The spec had the remote run it, since it
  merges the latest `main`; the GM saw three such builds repeat a gate just passed, `main` having added no engine content.
- **Taken**: the local run counts where the merge carries the same engine content, in `merged_engine_green`.
- **Rejected**: the whole tree as the key: a note or a log edited after a green run threw the run away.
- **Reopens**: a landing red on `main` that this condition had passed.

## 2026-08-24: what a paid run needs first (130 spec)

- **Weighed**: every remote run cost money, so what must hold before one starts, and who picks the route.
- **Taken**: the delta picks (FR-002, FR-007), in `route_by_delta`, by one explicit list (FR-008), in `engine_listed`; a complete, named
  feature (FR-011), in `feature_complete`; a green check since the last edit (FR-012), in `green_since_edit`; and each condition printed
  with its reason (FR-014), in `all_conditions_shown`. The push that lands this refuses a route it cannot tell, `undecided_refused`.
- **Rejected**: letting a gated push declare itself part of no feature, which the GM's fourth request ruled out for the diagram's code.
- **Reopens**: a kind of engine change that needs no feature.
