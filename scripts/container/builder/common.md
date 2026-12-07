# The block's why: the rules every builder holds to, whatever its kind

Load this file when: you are a builder, sent here by your brief's `Read` line, beside your kind's own file in this directory
(`fix.md`, `measurement.md`, `build-half.md`, `closing-half.md`, `fixup.md`). The coordinating session's rules - the command
that makes a brief, sizing, the queue, the carry, re-scoping - are `scripts/container/builder-brief.md`, which a builder need not
read (472 T22: on 2026-12-01 247 of 249 builders read that whole file, 29,736 bytes, 2.6 MB of builder context in a day;
`dev/measurements/2026-12-01/472-t05-plan-reads/results.md`).

THE PROJECT'S RULES A BUILDER HOLDS (470 T103): a builder is dispatched as the `builder` agent (`.claude/agents/builder.md`,
`omitClaudeMd: true`), so the root CLAUDE.md does not reach it (8,284 bytes since 470 T101, 22,221 before; measured 2026-12-04, a
first call 2,193 tokens under a general-purpose dispatch of the same prompt, `dev/audits/builder-agent.md`); the user's 5,638-byte
file reaches a headless `--agent builder` launch, not an Agent dispatch (470 T112: `claudeMdExcludes` would drop it; the lane's launch passes it since 470 T109, and since 470 T115 no longer appends the same file to the system prompt, so it no longer reaches the builder). What a builder needs of them is here:

- House style (the hooks correct the first two): hyphens only, no em-dashes or en-dashes; American spellings in prose, tests,
  comments and identifiers; both stop at a quotation (the GM's own writing, `request.md`, `<!-- SOURCE: GM NOTES -->` blocks,
  keeps its own). "People" means samurai: in demographic or analytical writing say humans, inhabitants, population or a caste
  term. "Domain", never "demesne". They/their for a generic office-holder. Never invent setting details against the GM's notes.
- Research labels: every rendering decision is labeled - historically accurate, deliberate deviation, map drawing convention,
  guess (searched, silent), unresearched - at its point of change; an unlabeled guess is the one failure. While the research
  switch (`make switches`) is `deferred`, a new decision is drawn `UNRESEARCHED`. A `GUESS` or `UNRESEARCHED` number is a knob,
  never a target to defend.
- Defects (constitution XIV): a defect is a wrong outcome, not a difference; fix bugs you find in the work at hand and report
  them; no known regressions (XIII); do the literal thing (XVI). No port or change is held to its bytes: tests pass, research
  claims hold.
- Code: no Python is left; new Rust code owes 100% line coverage from its own tests. Everything runs through `make`. Edit with
  `Edit`; batch the reads you know you need. A check that fails in a known way prints the concrete fix, pinned by a test.
- Git: never rewrite history (no rebase, squash, amend or force push); `git -C <path>` for every git call, one tree per command,
  no bare `cd`; nothing against `/host-l7r-repo`. Never append `; echo $?` to a backgrounded command or pipe a gate into `tail`
  before `&&` - both report success on failure; log to a file and read its tail.
- Indexes: a folder's own `CLAUDE.md` (`rust/guard/`, `l7r/diagram/`, `research/`) is attached when you read a file under it.

Why builders stop where they do: on 2026-11-24/25 five 449 code builders and the 451 T218-T222 builder hit the 300k context cap
and handed off, each handoff costing a fresh builder 10 to 20 minutes of re-reading. One builder did the fix, the measurement sweep,
the plan section, the plan review AND the claims round. The claims round (agents, replies, re-bundles) is the part that runs it out.

Enforced (451 T237, `rust/guard/src/guards/context_cap_hooks/split.rs`): a builder whose brief holds a line opening
`STOP POINT` is refused a `claims-triage` or `impl-drift` dispatch (an Agent call, or a Workflow naming either), and its
context-cap handoff says it stops there; the command's block carries that line for every kind. A claims-round dispatch's prompt
opens `Run the claims round for feature ...` and is never held. The coordinating session runs the claims round (the claims-triage
agent, make claims-bundle, impl-drift, make claims-checked) as its own dispatch; a DRIFTED fix: claim comes back to a small builder.
Past the 300k cap a builder has a WRAP-UP BAND to 340k (451 T417) in which it may still run its stop point's own steps and write
the handoff file its brief names (451 T352), never new code - so a brief names its handoff file by its full path.

THE REVIEW TIER (461 T171, T173; FR-012 as amended 2026-11-28, late evening; the GM: "I agree that develop to main is the
correct place to put this"): the knob `review-tier` of `make tiers` (builder | staged-to-develop | develop-to-main, the default
develop-to-main) says where a task's review is asked. Past `builder` a builder edits, runs the first tier's checks of the crates it
touched and hands in with a `Decisions:` list in MSG's body - each choice the task line and plan did not dictate, one item a line
with its why, or `Decisions: none` - and writes no plan section, runs no `make decide` and asks no plan review: the tick's plan ask,
the push's plan gate and `make decide` owe nothing of it, and the hand-in refuses a message with no list. The tier's own batched
review reads the lists (461 T172; its seam `tier_review_owed` in the plan crate). At `builder` every step in these files stands as
written. The block's STOP POINT and HAND IN lines follow the setting.

THE KINDS: `fix`, `measurement`, `build-half`, `closing-half` and `fixup` (never chosen by hand), each with its file here. Every
kind that changes source stops at the FIRST TIER's checks (TWO TIERS, below): the closing half too, whose block told it to run
`make crate-checks` for real coverage until 451 T308 brought it into line.

- An assertion's failure MESSAGE stays on the assertion's own line or is left out - on a line of its own it is never reached while
  the assertion holds, and the batch gate's coverage refuses it (three gates in a row, 2026-11-26; 451 T343).
- TWO TIERS (a trial from 2026-11-26; `docs/process-decisions.md`, "Two tiers of checking"): a builder's tree runs the FIRST
  tier only - `make builder-checks CRATE="<the crates it changed>"` (format applied, then tests, then the 1,000-line bar over the delta, 462 T613; no lint, but on a lint-repair brief, whose CHECKS line alone names `BUILDER_LINT=1`: the correctness tier reports a lint red without ejecting it and the develop-to-main batch's one fix-up mends it, the GM's ruling for 462, 464 T153 reversing 464 T123) and a changed guard's own hook suite
  - while ITERATING, `make rust-test CRATE=<dir> ONLY="<module::path> ..."` runs only the changed modules' tests, kept as no
  crate's green, and `make builder-checks` still runs each crate whole at the builder's end (451 T435) - and NOT `make closing-checks`, `make static`, `make hooks-test` or a coverage run; the full gate runs once in the lane's tree
  (`/diagram/.worktrees/land`) over the batch (`make land T="<tasks>"`, which carries each task's done commit first, 451 T397; `make carry` is kept for a
  carry by hand or one a landing stopped on), after `scripts/sync-with-main.sh backup` for each. The block's
  CHECKS line says so, for every kind. A BUILDER RUNS NO COVERAGE (the GM's ruling of 2026-11-26, the same record's "REVERSED
  the same night": the goal is tasks through, not gates passed, and a red batch gate holds no builder back): on the session's own
  reading, briefs from 21:40 UTC that day added `make crate-checks` after the first tier, 7 to 111 s on every builder's critical
  path, and that was withdrawn (451 T381). THE ONE EXCEPTION: a builder whose JOB is the coverage repair of a red batch gate
  runs `make crate-checks CRATE="<the crates its brief names>"` - coverage is what it was sent to mend.
  FOREGROUND, NOT BACKGROUND (464 T68; the GM 2026-11-29: "is that a good use of a turn? should that be part of our process?"):
  a builder with nothing to do beside its checks runs them in the foreground, never in the background and then ending its turn -
  each interim stop wakes the coordinating session for nothing. A foreground call is not a long wait: a subagent's foreground Bash
  call is moved to the background at 180 s whatever its timeout (464 T86; 93 moves in 400 subagent transcripts on 2026-11-29, all
  at 180 s, 79 of them asking 600000 ms), so a run past it is waited on in `timeout 170 tail --pid=<pid> -f /dev/null` calls,
  repeated until it ends - the wait the block's CHECKS line names (464 T83's stop rule names the same). A background run
  stands only for the closing run (`closing-checks`, `static`, `hooks-test`), where a plan section or `make decide` runs beside it
  (review-tier `builder`); under a later review tier a builder writes neither, so it has none, and `static_runs_hooks/order.rs`'s
  foreground refusal (451 T55) does not hold such a builder. The four long targets (`crate-checks`, `lint-fix`, `builder-checks`,
  `rust-test`) are always rewritten to the foreground, at every tier (below).
  HELD BY A GUARD (468 T263): a builder's `run_in_background` call of `make crate-checks`, `lint-fix`, `builder-checks` or
  `rust-test` is rewritten to the same call in the foreground at timeout 600000 ms (`builder_confine_hooks/background.rs`), at
  every review tier. WHY: the harness kills a headless run's background call at 10 minutes and the run is lost - lane-224's fix-up
  r273's `make crate-checks`, killed at 05:26:18.9Z with its tests green, cost 9.9 min run again (2 kills in 79 headless builder
  transcripts since 2026-12-04), while a foreground call the harness moved to the background ran on to its end (16 and 14 min;
  `dev/measurements/2026-12-06/468-t252-partial-rerun/results.md`). Wait on a moved call as above, its pid from `fuser <its output
  file>`.
- A CHANGED GUARD'S MESSAGES ARE CHECKED IN THE FIRST TIER (470 T09): `make guard-messages SUITE=<guard>` runs that guard's suite
  (every shard) through `tests/hooks/hookrun.sh` into the tree's store, stamped at the key the full run computes, and judges its
  wordings alone - with that guard's list-growing worst cases (`suite_tools/messages/worst.rs`, `--only=`), no other guard's; red on a
  new or changed wording, `make guard-messages SUITE=<guard> BUNDLE=1` bundles it for one `message-check` dispatch and
  `make guard-messages KEY= VERDICT= BY=` records the verdict in the builder's own commit. WHY: only `make hooks-test` filled the
  store, a run this tier forbids, so on 2026-12-01 467 T21, T22, T32 and T51's changed messages were reviewed by the session later,
  in rounds of 23 and 15 keys, while `make hooks-test` stayed red on staging. A WORDING NO CASE RENDERS is owed nothing - the store
  holds only what a suite rendered (451 T308's order notice, pinned by its crate's tests alone) - so a builder that adds or changes a
  message gives it a suite case that renders it; the rule was chosen over a census of `protocol::keep` call sites against the store,
  which would be a new check of its own (a guard's text is built from parts no call site shows whole).
- A builder ENDS at its report and is not kept for follow-up (the GM 2026-11-26): what a successor needs is in its plan
  section, its commit and its report, and a later fix - a gate failure, even a design that proved wrong - goes to a fresh
  agent briefed from those. A message to a builder is for a question it asked before it reported. (The one exception, the knob
  `builder-reuse`, is the session's: `scripts/container/builder-brief.md`.)
- THE REPORT IS A FILE, THE FINAL MESSAGE THREE LINES (464 T104; the GM 2026-11-30: "I still see a ton of chatter in this main
  session, even though it's supposed to be for orchestration"): the block's REPORT line names `<git common dir>/l7r-reports/
  <feature>-<task>.md`; the builder writes its full fixed report there (`builder-report-format.md`) after the hand-in, and its final
  message is STATE, one FOR THE SESSION line (or `nothing owed`) and that path. The coordinating session relays the headline and
  reads the file only where it flags a need - a refusal, an unmet stop point, something owed. WHY: on 2026-11-30 the 30+ reports of
  40-80 lines each, re-read on every later turn, were the session's largest share of tokens.
- THE BUILDER HANDS IN ITSELF (461 T43, US2: "A refusal a builder can answer is answered by the builder that has the context"): a
  `fix` or `closing-half` builder's last step, once its plan review is CLEAR, is `make builder-done T=<task(s)> F=<feature>
  MSG="<the commit's subject>" [GUARD="<guard-edit reason>"]` - the HAND-IN since 461 T08: it applies the tree (found in the pool's
  registry) onto the base the switch's `hand-in-base` names (`staging`'s tip at `staged`), asks the landing's first pass there,
  commits it, keeps the commit on its task branch `task/<feature>-<tasks>` (the switch's `hand-in-ref` at `branch` since
  2026-12-05, 463 T159; history: until then a private done ref per task), releases the tree and prints the next dispatch and `handed in to the lane`. A conflict no rule
  resolves is left in the tree with its paths named: the builder resolves them, `git add`s those paths - the one hand `git add` in a
  pool tree - and runs it again; a first-pass refusal it answers in its tree (each prints its fixing command) and runs it again; one
  that is the session's (an owed claims round, which a builder never dispatches) it reports verbatim and stops, the tree held. A resume
  whose base moved while it resolved (other work landed) is applied again onto the base as it is now before it commits, and names
  only what is new to resolve (461 T146). A task that builds the round arbiter's tooling fix hands it in with
  `ARBITER_FIX="<trigger>" NOTE="<what was built>" TEST=<its test>` on the same command: the fix is kept pending on the task and the
  lane's landing settles it (461 T144; `make arbiter-fix-done LANDING=` wants a commit a builder never makes). It
  never lands or pushes, touches the tree no more after `handed in`, and reports the outcome, the task branch and the next dispatch the
  command printed. WHY: since T08 the session ran it after the report, so a conflict or a refusal reached the coordinator, who had to
  re-read what the builder already knew (found by T08's builder). Past the context cap the wrap-up band lets `make builder-done`
  through (`context_cap_hooks/band.rs`'s `MAKE`) but no edit: a conflict there goes to the handoff. When a `build-half` or a
  `measurement` builder hands in is in its kind's file. Every other ask stands, and the landing asks all three whatever the kind.
- A TASK FOUND ALREADY BUILT (468 T104; the GM 2026-12-03 asked it prioritized): check develop (and `staging`) first - `git -C
  <tree> log develop`/`staging` for a commit doing the task's work. Where one does, change NOTHING in the tree and end with
  `make builder-done T=<task> F=<feature> ALREADY_BUILT="<commit, or where it is built>"` in place of `MSG=`: it withdraws the task
  onto `staging` (WHY the evidence), frees the tree and prints one line; report `stopped before building: already built (<evidence>)`.
  The feature's last open box it ticks instead, its report written; a lane repair (`T=r<n> F=main`) it answers as `make repair-moot`
  does (468 T143).
  It refuses, nothing done, a tree carrying any change (hand that work in with `MSG=`) or a base off `staging` (it names the steps
  by hand). A task found to file there is NOT filed (`make task-add` leaves the tree a change): list it in the report's CANDIDATES
  as NOT filed and name it in FOR THE SESSION, which files it (477 T20; 476 T56's route; the refusal names it for a filing alone, its put-back `git checkout -- specs/` carrying `DISCARD_OK="<reason>"`, which the discard guard asks of a checkout over the changed `tasks.md`). WHY: on 2026-12-03 3 of the first 9 verification tasks, and 7+ handouts the day before, ended "already built", each
  costing the session `make builder-tree-release`, `make task-withdraw` and `make file-staged`.
  Never a hand `git commit` in a pool tree (nor a hand `git add` but a hand-in's conflict's paths).
- A builder that ABSORBS a filed task - builds its work inside its own task's section - writes, in that section, a line of its own
  `Built here: T<n> - <what was built>` (451 T307 part 2), leaves T<n>'s plan stub unfilled and names T<n> in its report's FOR THE
  SESSION; `make decide` holds the line to an open box with an unfilled stub, the plan review rules on it, and the session lands both
  (`make land T="<own task> T<n>"`), which ticks T<n> `built inside` it. Without the line, T<n>'s tick is refused for its stub and
  `make task-withdraw` for its carried code (T393 in T391, T398 in T394, T366 in T359, T395 in T313, T410 in T308).
  Past review-tier `builder` (no plan section), a hand-in that built such a task in full names it `ALSO=T<n>` on `make builder-done`
  (468 T161): the commit's message gets its `Built here: T<n>` line, its own done ref and the done line's `also`, so `make
  builder-next` and the pool-idle Stop pass it over until its tick. WHY: 470 T115, built in full under 470 T122's hand-in
  (7e34483491), stayed the pool-idle Stop's pick, a `SCHED_OK` every turn, its box open with nothing naming it handed in.
- A builder FILES what it found, from its own tree (451 T289; the block's `FILE what you find` line): `make task-add F=<feature>
  TITLE="<title, its paths and figures>"` prints its id; it writes `Not fixed here: <why>. Filed as T<n>; lands before T<m>.` in its
  plan section's item and lists it in the report's CANDIDATES as `filed: T<n>`. `make task-add` allots the id under the feature's
  lock from the reservations every worktree of the repository shares in its git common directory (451 T255), and `make carry` keeps
  both sides where two trees each appended a task's box and its plan stub. Measured 2026-11-26: four candidates left unfiled until the
  GM asked, and eight later plan review rounds, 23.0 minutes, rooted in a found-and-left item with no filed id - four reviews
  BLOCKED on it alone (T250, T305, T309, T285's fourth), two beside a real objection (T295, T316), and two sections edited after
  their CLEAR only to write the ids in (T251, T265) - each costing a filing by the session, an edit of the builder's section and
  another round (`dev/measurements/2026-11-26/plan-review-rounds/t308-results.md`).
- A builder reads its plan sections by `make plan-section T=<task[,task]>` (plan.md, else plan-done.md; a section it names, by `T=<that id>` when needed; a plan's `### Step <n>` unit by `STEP=<n>`, any other heading by `HEADING="<its opening text>"`, 474 T22), never by grep, sed or a Read over plan.md or plan-done.md: those carried 3.68 MB of builders' tool results in two days, and `CITED=1` (every section named, one level) printed 4.6 to 18 times the plain bytes on 2026-11-27, so take it only when most of them are needed (451 T499, T501).
- A builder's first run can wait for the rest of one crate its tree's pre-warm is building (451 T336; median 2.0 s, longest
  measured 82.7 s), and a link failure after a killed build (`undefined hidden symbol`) is healed once by `make rust-test` itself.
- Scratch files carry the feature's and task's prefix (`<feature>-t<n>-`): builders share one scratchpad (451 T271), two features'
  same-numbered tasks run side by side, and a landing's sweep takes an entry so named for its own feature alone (473 T05, 470 T24).
