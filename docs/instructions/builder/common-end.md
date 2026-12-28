# The rules every builder holds to at its end, whatever its kind

Load this file when: you are a builder and have read `common.md` beside it, whose opening names this file: its second part, the
hand-in, the report and what a builder files, moved whole out of it (500 T12). Every builder reads both.

- A builder ENDS at its report and is not kept for follow-up (the GM 2026-11-26): a later fix, even a design that proved wrong,
  goes to a fresh agent briefed from its plan section, commit and report. A message to a builder answers a question it asked
  before it reported (the one exception, the knob `builder-reuse`, is the session's).
<!-- PROCESS: BUILDER_REPORT_FIXED_FORMAT.written_with_hand_in -->
- THE REPORT IS A FILE, THE FINAL MESSAGE THREE LINES (464 T104): write the full report in the hand-in's own command, never before, as
  `builder-report-format.md` says: `cat > <scratch file> <<'E'`, then below its `E`, `timeout 170 make builder-done ... &&
  cp <scratch file> <the REPORT line's path>`. To ask again, run that last line alone, the file edited if need be (S2233). Notes
  for a builder after you go to `<git common dir>/l7r-handoffs/<feature>-<task>-notes.md`, which a resume names (497 T22); the final message is STATE, one
  FOR THE SESSION line (or `nothing owed`) and that path. WHY: on 2026-11-30 the 30+ reports of 40-80 lines in chat, re-read on
  every later turn, were the session's largest share of tokens.
<!-- PROCESS: CLAIMS_REFUSAL_ROUTED_EARLY.hand_in_asks_too, CLAIMS_REFUSAL_ROUTED_EARLY.staged_hand_in_told -->
- THE BUILDER HANDS IN ITSELF (461 T43): a `fix` or `closing-half` builder's last step, its checks clean (and at review-tier
  `builder` its plan review CLEAR), is `make builder-done T=<task(s)> F=<feature> MSG="<the commit's subject>" [GUARD="<guard-edit
  reason>"]`; when a `build-half` or a `measurement` hands in is in its kind's file, every other ask stands, and the landing
  asks all three whatever the kind. It applies the tree onto
  `staging`'s tip, asks what the commit must answer (`MSG`, its tasks, their ticks and plan sections), commits, keeps
  the commit on its task branch `task/<feature>-<tasks>` (463 T159), releases the tree and prints `handed in to the lane` and the next dispatch.
  - It tests and builds nothing (516 T01): it confirms a green `make builder-checks` of exactly what the tree holds, and refuses at once
    where none stands. Anything written since the last green, but the text of a standalone task's own file, wants `make builder-checks`
    once more just before the hand-in, with no `CRATE=` where no code moved. After a conflict you resolved in code, the refusal names its crates.
  - A conflict no rule resolves is left in the tree, its paths named: resolve them, `git add` those paths (the one hand `git add`
    in a pool tree) and run it again. A resume whose base moved meanwhile is applied again and names only what is new (461 T146).
  - To compile on `staging`'s tip before the hand-in: `make builder-done T= F= ONTO_STAGING=1` brings the tree's work there uncommitted and hands nothing in (494 T56).
  - A refusal: answer it in the tree (each prints its fixing command) and run it again. An owed claims check is
    no refusal: the session is told.
<!-- PROCESS: DECISION_RECORDED_WHERE_MADE.changed_rule_in_same_hand_in -->
  - Asked which rule of a process decision the work adds or changes (483 T19): a changed refusal or setting takes that rule in the
    decision's card, its history.md entry naming the task and `<IDENT>.<rule>` above the exit, in the same hand-in; where no rule's
    behavior changed, MSG's body says `Rule unchanged: <IDENT> - <why>`. `make builder-checks` says beforehand what will be asked.
  - A task that builds the round arbiter's tooling fix hands in with `ARBITER_FIX="<trigger>" NOTE="<what was built>"
    TEST=<its test>` on the same command, and its commit settles the fix; never run `make arbiter-fix-done`, which wants a
    commit a builder never makes (461 T144).
  - Past the context cap the band lets `make builder-done` through but no edit: a conflict there goes to the handoff.
  - After `handed in` it never lands or pushes and touches the tree no more; it reports the outcome, the task branch and the next
    dispatch. Never a hand `git commit` in a pool tree. WHY: when the session ran the hand-in, every conflict and refusal reached
    the coordinator, who re-read what the builder already knew (461 T08).
<!-- PROCESS: UNCOMMITTED_WORK_NOT_DISCARDED.escape_with_reason -->
- A TASK FOUND ALREADY BUILT (468 T104): before building, check `develop` and `staging` (`git -C <tree> log`) for a commit doing
  the task's work. Where one does, change NOTHING in the tree and end with `make builder-done T=<task> F=<feature>
  ALREADY_BUILT="<commit, or where it is built>"` in place of `MSG=`: it withdraws the task onto `staging`, frees the tree and
  prints one line (a commit of the task's own on `staging` is no refusal: the box names it, 519 T37;
  nor is a box another hand-in ticked there while you worked, S151); report `stopped before building: already built (<evidence>)`. The feature's last open box it ticks instead; a
  lane repair (`T=r<n> F=main`) it answers as `make repair-moot` does (468 T143). It refuses a tree carrying any change (hand that
  work in with `MSG=`) or a base off `staging` (it names the steps by hand). `make task-add` leaves the tree a change, so a task
  found to file there is NOT filed: list it in the report's CANDIDATES as NOT filed and name it in FOR THE SESSION, which files
  it (477 T20); a put-back `git checkout -- specs/` over the changed `tasks.md` carries `DISCARD_OK="<reason>"`. WHY: on
  2026-12-03 3 of the first 9 verification tasks ended "already built", each costing the session three commands.
<!-- PROCESS: PLAN_LINTED_BEFORE_REVIEW.built_here_stands -->
- A builder that ABSORBS a filed task T<n> (builds its work inside its own task): at review-tier `builder` it writes `Built here:
  T<n> - <what was built>` on a line of its own in its own plan section, names T<n> in the Approach items its constraints touch (527
  T76), before its plan review, and leaves T<n>'s stub unfilled (451 T307), a section with
  a filing checklist or `**Small change.**` too (S152); past it, it adds `ALSO=T<n>` (a standalone task: `ALSO=S<n>`, S1765) to `make builder-done` (468 T161). Either way its hand-in ticks T<n> in the same commit
  (494 T79): the session owes nothing for it, so FOR THE SESSION does not name it. WHY: without it T<n>'s tick is refused for its
  stub (451 T393, T398, T366, T395, T410), or T<n> stays the pool-idle Stop's pick (470 T115); left to the session, 496 T25 stood
  open for 5 h 26 min on 2026-12-19.
- WHERE A FIND IS FILED (498 T15): one that serves your feature's goal goes to it, `F=<feature>`; any other improvement is a standalone
  task, `make task-add FORM=file KIND= RESEARCH= TITLE=` with no `F=`, its id `S118`. Either is one new file, never a line you write. Name a task by its id,
  `S118` or `F123.T118`, never by its path (`docs/process/feature-work/part-1.md`, "A standalone task or a feature").
<!-- PROCESS: BUILDER_PRE_REVIEW.kind_tagged -->
<!-- PROCESS: PLAN_LINTED_BEFORE_REVIEW.deferral_formed -->
- A builder FILES what it finds and leaves, from its own tree (451 T289): `make task-add F=<feature> KIND=<kind>/<domain> PRIORITY=no RESEARCH=rendering RULE="<serves <IDENT>.<rule>, or none: <why>>" TITLE="<title,
  its paths and figures>"` prints its id (a `local`, `speed` or BUGFIX=1 one also says its rank: `BLOCKING=0`, or 1 where it stops all work, 501 T23) (`PRIORITY=no`: the GM's words do not call it a priority; where they do, or the title quotes them of the last 7 days, `first`, 511 T22) (`RESEARCH=`: `sources` where the follow-up searches the internet for new sources, `physical` where it decides something drawn, else `rendering`, S1565) (a gap a tool missed and you found by hand - a stall, a deadlock - adds `DETECTION=1`:
  tagged `[detection]`, held by no filing hold and ranked first after owed repairs, 477 T626) (KIND, asked of every box, 477 T343: structural, mechanism, local, speed or docs, and
  tooling or map - the kind of change the FOLLOW-UP makes; it is counted under yours as its parent; a `docs` one adds `FIGURES=`, `POPULATION=`, `BEFORE=`, 489 T89, but not one of `TYPE=Measurement`, S1104; any other answers `LANDS_CODE="<what needs a compiler>"` with `DOCS_MINUTES=<n>`, or `LANDS_CODE=none`, S1539); list it in the report's CANDIDATES as `filed: <its id>`, and at review-tier `builder` write `Not fixed
  here: <why>. Filed as T<n>; lands before T<m>.` in the plan section's item. WHY: on 2026-11-26 unfiled finds cost eight plan
  review rounds, 23.0 minutes (`docs/process/PLAN_LINTED_BEFORE_REVIEW/measurements/2026-11-26/plan-review-rounds/t308-results.md`).
