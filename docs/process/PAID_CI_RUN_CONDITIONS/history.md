## 2026-12-25: a standalone task is asked its plan section's review, not a spec (527 T12)

- **Weighed**: `feature_complete` asked every push for a FAITHFUL spec. A standalone task has none by design, so its
  gated push could never pass, found by 498 T28 in the code. Either the question is dropped for it, or the task's own review stands there.
- **Taken**: its own review: each standalone task the push ticks has its plan section reviewed, by the plan gate's judgment of a feature's push.
- **Rejected**: asking nothing in the spec's place: engine code would then land by this route with no review asked at the push.
- **Reopens**: a gated push of a standalone task refused by this rule although its tick found the section reviewed.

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

## 2026-11-28: an expedite is excused the two green conditions (461 T170)

- **Weighed**: neither green condition had an escape, so 461 T130, landed by hand under `GATE_STAMP_OK`, still ran a full `make done` of
  652 s. Either that stays, or the two conditions take an escape.
- **Taken**: `EXPEDITE_OK="<reason>"` excuses `green_since_edit` and `merged_engine_green` (commit bc922d6730), which the GM approved:
  `specs/461-landing-lane/request.md`, "The GM, 2026-11-28 (evening): the true expedite bypass, approved". Why those two is in
  `why.md`. When it may be used, and what is owed after it, are `EXPEDITE_BYPASSES_FULL_GATE`'s.
- **Rejected**: excusing `feature_complete` or `conflict_refused_first` too: they ask other things, whether the feature is done and
  whether the merge can be made at all.
- **Reopens**: with that decision.

## 2026-11-22: a comment edit counts for every engine file (449 T247)

- **Weighed**: a Python file was compared without its docstrings, by a Python script, the last one left. Either the script stays for that,
  or a file git says changed has changed.
- **Taken**: the second, in `engine_listed`; a `.rs` file's comment had always counted for the route. The content key that
  `green_since_edit` and `merged_engine_green` read changed with it: a Python file is keyed by its bytes, no longer by its code without
  docstrings, and a `.rs` file still by its code without comments.
- **Rejected**: keeping the script: no Python is to be left tracked outside `specs/` (449 SC-005). `ask:449-T158-codeid` settled the
  order alone, deferring the deletion to T247.
- **Reopens**: a gated run spent on comments alone in more than 1 in 20 of the last 100 landed tasks (a GUESS).

## 2026-11-19: three kinds of file join the engine list (449 T218, 449 T223, 449 T231)

- **Weighed**: a hand-drawn sheet's `.svg`, a live map's `.notes.md` and `buildings/types.json` were on no list, so an edit of one landed
  DIRECT though the pool sweep judges the first two; for the third, 449 T231's line records the choice and no reason. Either each joins,
  or those edits land DIRECT.
- **Taken**: all three join `engine_listed`.
- **Rejected**: leaving them off the list: the sweep misses an edit of the first two.
- **Reopens**: an edit that changes a drawing or a sweep's verdict and lands DIRECT.

## 2026-11-09: the paid build is deleted and its conditions kept (449 T73)

- **Weighed**: the GM asked that the tooling running tests on AWS be deleted, not ported (449 FR-001a). Either the conditions go with it, or
  those that ask nothing of the remote stay.
- **Taken**: the route, the merge conflict, and the three conditions stay, on the path a push already took with the remote off:
  `conflict_refused_first`, `feature_complete`, `green_since_edit`, `merged_engine_green`, `all_conditions_shown`.
- **Rejected**: the lookup of a verified record, the spend breaker and the remote switch as conditions: each answered a question about the
  remote.
- **Reopens**: tests run on a paid machine again.

## 2026-11-07: a comment edit in a `.rs` file turns no green stale (444 T17, 444 T36)

- **Weighed**: the key `green_since_edit` compares had read a `.rs` file by its code without comments since 2026-10-30 (444 T17, commit
  5f8660a695), while the engine key `merged_engine_green` compares still read its bytes. Either the engine key stays on bytes, or it
  takes the same rule.
- **Taken**: the same rule (444 T36, commit 091e73b73e), so both `green_since_edit` and `merged_engine_green` ignore a comment's edit.
- **Rejected**: the file's bytes: a comment's edit moved the key, and `make done` re-ran a gate already green on the same code.
- **Reopens**: a comment's edit in a `.rs` file that changes what the gate would have found, landed on a green run from before it. The
  sources give no condition; this one is set now (2026-12-24).

## 2026-10-20: only the task being worked holds a landing (405 T32)

- **Weighed**: any open task of the feature held its landing, or the one being worked alone.
- **Taken**: the one being worked, which `feature_complete` reads; the rule is `LANDING_TAKES_FINISHED_WORK`'s.
- **Rejected**: any open task, and the marks that let a landing pass one; the reason stands in `LANDING_TAKES_FINISHED_WORK`'s history.
- **Reopens**: with that decision.

## 2026-08-25: a green local run counts for the content it tested (130 research R2)

- **Weighed**: whether a landing whose engine content a local `make done` had passed is run again. The GM saw a $0.64 build
  re-run the gate on engine content it had already passed. R2 speaks of the record a build writes, not of a local run.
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

## Where the code and the text disagreed at the close-out (523 T14, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `The stop-work procedure and render-sync` in `part-2.md` (524 T05): the GATED bullet of step 2 still has "a CodeBuild build started and parked", the build itself pushing to main, "no verified record", "the breaker up" and `done FULL=1` on CodeBuild. `The tree rules in full` in `part-3.md` (524 T05): line 42 still says the GATED route is "five conditions checked locally, then a CodeBuild build merges the LATEST main into the work", that a build runs when main moved on engine paths. `compute_delta` in `delta.rs` (524 T12): `git diff --name-only <base> HEAD` has no `--no-renames`, and git's default rename detection then lists a moved file by its new path alone, so an engine file moved out of `ENGINE_DIRS` is not in `engine`, unless the git helper, which the drift run did not see, turns renames off.
- **Taken**: the text stands, decided before the conversion ("that remote path was deleted, not ported (feature 449 FR-001a), and the same conditions now hold the local gated route"; "A push whose delta holds engine code takes the gated route"), and the code is to follow, filed as 524 T05, 524 T12.
- **Rejected**: the text brought to the code: it would accept what the faults do: a session at `hand-in-base` `origin` expects a remote build to merge, test and push its work, and none runs; a session whose main moved on engine paths waits for a build instead of merging main and running `make done` again; a wrong write passes, by a delta whose only engine change is moving a file such as `rust/.../x.rs` to `docs/` or `specs/` being routed DIRECT and landing with no gate.
- **Reopens**: a gated push made after feature 449 is found to have been parked, built and pushed to main by a CodeBuild run (524 T05); with main moved on engine paths, a push whose local green is stale is seen to dispatch a remote build rather than be refused (524 T05); moves of engine files out of the listed directories are landed DIRECT and the full gate, run on each resulting main, never finds one that broke a build or a map (524 T12).
