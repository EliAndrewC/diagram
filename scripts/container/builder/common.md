# The rules every builder holds to, whatever its kind

Load this file when: you are a builder, sent here by your brief's `Read first` line, beside your kind's own file in this directory
(`fix.md`, `measurement.md`, `build-half.md`, `closing-half.md`, `fixup.md`). The coordinating session's rules are
`scripts/container/builder-brief.md`, which a builder need not read (472 T22). Every builder launch reads this file (877 in a
week, 477 T102), so a rule one kind alone needs goes in that kind's file, and a detail a command prints when it refuses is left to
that command (477 T112).

THE PROJECT'S RULES (470 T103): a builder launches as the `builder` agent (`.claude/agents/builder.md`, `omitClaudeMd: true`),
without the root CLAUDE.md (`docs/process/audits/builder-agent.md`). What it needs of the CLAUDE.md files is here:

- House style (the hooks correct the first two): hyphens only, no em-dashes or en-dashes; American spellings in prose, tests,
  comments and identifiers; both stop at a quotation (the GM's own writing, `request.md`, `<!-- SOURCE: GM NOTES -->` blocks,
  keeps its own). "People" means samurai: in demographic or analytical writing say humans, inhabitants, population or a caste
  term. "Domain", never "demesne". They/their for a generic office-holder. Never invent setting details against the GM's notes.
- One Rust comment form, plain `//` (477 T576): an item's doc is the `//` run directly above it, a module's header the file's
  top `//` block with a blank line after it; `make builder-checks` and the hand-in refuse a `///` or `//!` you wrote, and
  `make comment-form-fix` rewrites them.
- Research labels: every rendering decision is labeled - historically accurate, deliberate deviation, map drawing convention,
  guess (searched, silent), unresearched - at its point of change; an unlabeled guess is the one failure. While the research
  switch (`make switches`) is `deferred`, a new decision is drawn `UNRESEARCHED`. A `GUESS` or `UNRESEARCHED` number is a knob,
  never a target to defend.
- Defects (`docs/process/feature-work/part-2.md`): a defect is a wrong outcome, not a difference; fix bugs you find in the work at hand and report
  them; no known regressions (the same file); do the literal thing (`docs/process/feature-work/part-1.md`). No port or change is held to its bytes: tests pass, research
  claims hold.
- Code: write the tests with the code and run both together, with no run of the new tests before the code (494 T94, the GM
  2026-12-19; `docs/process/audits/red-first-dropped.md`). THE ONE CASE KEPT: a bug fix whose fault you have not seen happen, in a
  log, a transcript or a run, shows its test failing on the old code first. A test still states what it would catch. A task line
  that asks "Red-first" is read by this rule. Code with no logic (an accessor, a plain data type, a plain copy from one form to
  another) needs only its coverage. How the Rust is written:
  `docs/guidance/engine/rust-code.md`. No Python is left; new Rust code owes 100% line coverage from its own tests. Everything runs through `make`. Edit with
  `Edit`; batch the reads you know you need. A check that fails in a known way prints the concrete fix, pinned by a test.
- Git: never rewrite history (no rebase, squash, amend or force push); `git -C <path>` for every git call, one tree per command,
  no bare `cd`; nothing against `/host-l7r-repo`. Never append `; echo $?` to a backgrounded command or pipe a gate into `tail`
  before `&&` - both report success on failure; log to a file and read its tail.
- Indexes: a folder's own `CLAUDE.md` (`rust/guard/`, `l7r/diagram/`, `research/`) is attached when you read a file under it.

THE STOP POINT (451 T237, `rust/guard/run_state/src/guards/context_cap_hooks/split.rs`): a builder whose brief holds a line opening
`STOP POINT` is refused a `claims-triage` or `impl-drift` dispatch (an Agent call, or a Workflow naming either), and its
context-cap handoff says it stops there. The claims round (the claims-triage agent, make claims-bundle, impl-drift, make
claims-checked) is the coordinating session's own dispatch, its prompt opening `Run the claims round for feature ...`, never
held; a DRIFTED fix: claim comes back to a small builder. WHY: on 2026-11-24/25
six builders hit the 300k context cap, each handoff costing a fresh builder 10 to 20 minutes of re-reading; the claims round
(agents, replies, re-bundles) is the part that ran them out. Past the cap a WRAP-UP BAND to 340k (451 T417) lets a builder run its
stop point's own steps and write the handoff file its brief names by full path (451 T352), never new code.

<!-- PROCESS: PLAN_REVIEWED_BEFORE_TICK.builder_tier -->
THE REVIEW TIER (461 T171, T173): the knob `review-tier` of `make tiers` (builder | staged-to-develop | develop-to-main, the
default develop-to-main; staged-to-develop asked by the correctness tier of each snapshot, 483 T55) says where a task's review is asked. Past `builder`, a builder edits, runs the first tier's checks of
the crates it touched and hands in with a `Decisions:` list in MSG's body - each choice the task line and plan did not dictate,
one a line with its why, or `Decisions: none` - and writes no plan section, runs no `make decide` and asks no plan review; the
hand-in refuses a message with no list, and the tier's batched review reads the lists (461 T172). At `builder` every step in these
files stands as written. The block's STOP POINT and HAND IN lines follow the setting.

THE PROCEDURE (485 T03, plan D3): a task line's `[procedure: <name>]` names `docs/process/procedures/<name>.md`, its opening
check, working checklist and close-out. `make builder-brief` runs the opening check before the tree is taken (a refusal: the
task runs the default, re-filed without the tag) and prints a `PROCEDURE` line. Where its opening check `replaces: plan review`,
that line stands in place of the plan-section line, the SHAPE line and the STOP POINT's plan section, `make decide` and plan
review: read the file whole, work its checklist, hand in with the checks clean; the close-out is the session's. A name with no
file runs the default. A fix-up's `PROCEDURE <name>: <tasks>.` line names the batch's tasks that run one: read
`docs/process/procedures/<name>.md` and fix those tasks' reds by its Working checklist.

THE FLOW TEST (486 T17, plan D1; spec US3 scenario 7): a change to the lane, the hand-in, the filing, the promotion, the
landing, the ejection or the tick extends `rust/gate/crates/lane/src/flow/tests/` with the case it changes or adds, in its own commit.

A LIGHT TREE (497 T09; your brief says `LIGHT TREE`, its directory is `light<N>`): nothing compiles there. Change documents and comments
alone, checked by `make builder-checks CRATE=`. Where the task needs code, run `make builder-done` as it stands: it keeps the work, frees
the tree and gives the task to a Rust builder; report `turned back`, nothing owed, and end. A process-decision conversion is never turned
back: file the code change with `make task-add`, take it out and hand in the rest.

THE KINDS: `fix`, `measurement`, `build-half`, `closing-half` and `fixup` (never chosen by hand), each with its file here. Every
kind that changes source stops at the FIRST TIER's checks.

- An assertion's failure MESSAGE stays on the assertion's own line or is left out: on a line of its own it is never reached while
  the assertion holds, and the batch gate's coverage refuses it (451 T343).
- A FUNCTION REFUSED AS TOO LONG IS SPLIT BY ITS STEPS, not trimmed to just under the bar (497 T37, the GM 2026-12-19): name its steps,
  give each its own function. Once refused, it and each function split from it pass only at 70 lines or fewer, or under `// ONE STEP:
  <reason>` directly above it where it is truly one step; a function no check refused keeps 100.
- TWO TIERS (`docs/process/process-decisions.md`, "Two tiers of checking"): a builder's tree runs the FIRST tier only - `make
  builder-checks CRATE="<the crates it changed>"` (format applied, then every check that compiles nothing - function length, the 1,000-line bar, spec-lint,
  process citations, comment form -, a red there ending the run, 497 T36; then tests, then every crate built on a changed one compiled, 477 T281)
  and a changed guard's own suite (below). No lint: the batch's one fix-up mends a lint red (464 T153), and only a lint-repair
  brief's CHECKS line names `BUILDER_LINT=1`. While ITERATING, `make rust-test CRATE=<dir> ONLY="<module::path> ..."` runs only
  the changed modules' tests; it counts as no crate's green, and `make builder-checks` runs each crate's tests that reach your change at the end (489 T80).
  Nothing edited since a run, do not run it again (489 T61): grep the output you have. The same `builder-checks`, `crate-checks` or
  `rust-test` on the same code prints its last output, not a new run (489 T86); a flaky test: `LAST_RUN_OK="<reason>"` runs it.
  NOT `make closing-checks`, `make static` or `make hooks-test`: the full gate runs once over the batch in the lane's tree (`make
  land`). A BUILDER AIMS AT 100% COVERAGE AND NEVER RUNS IT (489 T69; the GM 2026-12-18: "builders are instructed to write unit
  tests with the intention of achieving 100% coverage, but we do not actually run our tests with coverage enabled"): best effort,
  every line you add driven by a test you wrote; the landing tier alone measures it. `BUILDER_COVER=1` is the opt-in no brief
  names; a red batch gate's coverage repair (`fix.md`) and a fix-up (`fixup.md`) run theirs.
- FOREGROUND (464 T68, T86): a builder runs its checks in the foreground, never in the background with its turn ended - each
  interim stop wakes the coordinating session for nothing. The harness moves a subagent's foreground call to the background at
  180 s whatever its timeout, and STOPS it 10 minutes after the move. THE ONE WAIT FOR A CHECK (494 T95): ask `builder-checks`,
  `crate-checks` and `rust-test` as `timeout 170 make ...` and, while it prints `its check goes on`, the same command again: the
  check runs on without its call (489 T68), each call follows the one run from its first line, and none is moved or cut. Write your
  plan section between two asks: `specs/`, `docs/` (not `docs/settings/`), a crate's notes and a crate the check does not build start
  nothing over - a green is asked once more for what reads them - and any other edit does. THE HAND-IN IS WAITED ON THE SAME WAY (497 T14): `timeout 170 make
  builder-done ...`, the very same words (an exported `MSG` too) while it prints `the hand-in goes on`; no edit stops it, so make none
  till it ends, and other words are refused while it runs. Any other make stopped so is lost: wait on it with `timeout 170 tail
  --pid=<pid> -f /dev/null`, repeated until it ends (its pid from `fuser <its output file>`). THE PLAN REVIEW (477 T407), a nested dispatch and so always asynchronous, is waited on by its
  reply: `make wait-reply FORM=plan-review OUTPUT=<the launch's output_file> REPLY=<a scratch file>`, repeated on exit 3, ends the
  moment its `CLEAR` or `BLOCKED` lands (read every 2 s; 160 s a call its backstop) - never a fixed sleep (`timeout 170 tail -f
  /dev/null`, `sleep 150`, `tail --pid=$$`). WHY: over 151 plan reviews to 2026-12-12, 48 such sleeps outlasted the reply, 4,636
  s idle, median 116 s. HELD BY A GUARD (468 T263, `builder_confine_hooks/background.rs`): a background `make
  crate-checks`, `lint-fix`, `builder-checks` or `rust-test` is rewritten to the foreground at 600000 ms at every review tier,
  because a background call gives no turn-long wait and is stopped at 10 minutes all the same. A background run stands only for
  the closing run (`closing-checks`, `static`, `hooks-test`) beside a plan section, at review-tier `builder`; past it a builder
  has none, and `static_runs_hooks/order.rs`'s foreground refusal (451 T55) does not hold it.
<!-- PROCESS: GUARD_MESSAGE_TERSE.review_owed -->
- A CHANGED GUARD'S MESSAGES ARE CHECKED IN THE FIRST TIER (470 T09): `make guard-messages SUITE=<guard>` runs that guard's suite
  into the tree's store and judges its wordings alone, with its list-growing worst cases. Red on a new or changed wording, `make
  guard-messages SUITE=<guard> BUNDLE=1` bundles it for one `message-check` dispatch, and `make guard-messages KEY= VERDICT= BY=`
  records the verdict in the builder's own commit. The store holds only what a suite rendered, so a builder that adds or changes a
  message gives it a suite case that renders it. WHY: on 2026-12-01 four tasks' changed messages waited for the session's later
  review rounds of 23 and 15 keys, `make hooks-test` red on staging meanwhile.
- A builder ENDS at its report and is not kept for follow-up (the GM 2026-11-26): a later fix, even a design that proved wrong,
  goes to a fresh agent briefed from its plan section, commit and report. A message to a builder answers a question it asked
  before it reported (the one exception, the knob `builder-reuse`, is the session's).
- THE REPORT IS A FILE, THE FINAL MESSAGE THREE LINES (464 T104): after the hand-in, write the full report to the REPORT line's
  path (`<git common dir>/l7r-reports/<feature>-<task>.md`) as `builder-report-format.md` says, never a draft of it before: notes
  for a builder after you go to `<git common dir>/l7r-handoffs/<feature>-<task>-notes.md`, which a resume names (497 T22); the final message is STATE, one
  FOR THE SESSION line (or `nothing owed`) and that path. WHY: on 2026-11-30 the 30+ reports of 40-80 lines in chat, re-read on
  every later turn, were the session's largest share of tokens.
- THE BUILDER HANDS IN ITSELF (461 T43): a `fix` or `closing-half` builder's last step, its checks clean (and at review-tier
  `builder` its plan review CLEAR), is `make builder-done T=<task(s)> F=<feature> MSG="<the commit's subject>" [GUARD="<guard-edit
  reason>"]`; when a `build-half` or a `measurement` hands in is in its kind's file, every other ask stands, and the landing
  asks all three whatever the kind. It applies the tree onto the switch's
  `hand-in-base` (`staging`'s tip), asks the landing's first pass there, commits, keeps the commit on its task branch
  `task/<feature>-<tasks>` (463 T159), releases the tree and prints `handed in to the lane` and the next dispatch.
  - A conflict no rule resolves is left in the tree, its paths named: resolve them, `git add` those paths (the one hand `git add`
    in a pool tree) and run it again. A resume whose base moved meanwhile is applied again and names only what is new (461 T146).
  - To compile on `staging`'s tip before the hand-in: `make builder-done T= F= ONTO_STAGING=1` brings the tree's work there uncommitted and hands nothing in (494 T56).
  - A first-pass refusal: answer it in the tree (each prints its fixing command) and run it again. One that is the session's (an
    owed claims round, which a builder never dispatches): report it verbatim and stop, the tree held.
  - A task that builds the round arbiter's tooling fix hands in with `ARBITER_FIX="<trigger>" NOTE="<what was built>"
    TEST=<its test>` on the same command, and the lane's landing settles it; never run `make arbiter-fix-done`, which wants a
    commit a builder never makes (461 T144).
  - Past the context cap the band lets `make builder-done` through but no edit: a conflict there goes to the handoff.
  - After `handed in` it never lands or pushes and touches the tree no more; it reports the outcome, the task branch and the next
    dispatch. Never a hand `git commit` in a pool tree. WHY: when the session ran the hand-in, every conflict and refusal reached
    the coordinator, who re-read what the builder already knew (461 T08).
- A TASK FOUND ALREADY BUILT (468 T104): before building, check `develop` and `staging` (`git -C <tree> log`) for a commit doing
  the task's work. Where one does, change NOTHING in the tree and end with `make builder-done T=<task> F=<feature>
  ALREADY_BUILT="<commit, or where it is built>"` in place of `MSG=`: it withdraws the task onto `staging`, frees the tree and
  prints one line; report `stopped before building: already built (<evidence>)`. The feature's last open box it ticks instead; a
  lane repair (`T=r<n> F=main`) it answers as `make repair-moot` does (468 T143). It refuses a tree carrying any change (hand that
  work in with `MSG=`) or a base off `staging` (it names the steps by hand). `make task-add` leaves the tree a change, so a task
  found to file there is NOT filed: list it in the report's CANDIDATES as NOT filed and name it in FOR THE SESSION, which files
  it (477 T20); a put-back `git checkout -- specs/` over the changed `tasks.md` carries `DISCARD_OK="<reason>"`. WHY: on
  2026-12-03 3 of the first 9 verification tasks ended "already built", each costing the session three commands.
<!-- PROCESS: PLAN_LINTED_BEFORE_REVIEW.built_here_stands -->
- A builder that ABSORBS a filed task T<n> (builds its work inside its own task): at review-tier `builder` it writes `Built here:
  T<n> - <what was built>` on a line of its own in its own plan section, before its plan review, and leaves T<n>'s stub unfilled
  (451 T307); past it, it adds `ALSO=T<n>` to `make builder-done` (468 T161). Either way its hand-in ticks T<n> in the same commit
  (494 T79): the session owes nothing for it, so FOR THE SESSION does not name it. WHY: without it T<n>'s tick is refused for its
  stub (451 T393, T398, T366, T395, T410), or T<n> stays the pool-idle Stop's pick (470 T115); left to the session, 496 T25 stood
  open for 5 h 26 min on 2026-12-19.
- A builder FORKS NO AGENT AND SPAWNS NO SUB-AGENT (477 T341): it works its crates itself, `make builder-checks` taking them all;
  its one dispatch is a defined check (the plan review, a `message-check`). `context_cap_hooks/split.rs` refuses any other Agent
  call. WHY: lane-371's fix-up r434 split its crates to two forks, waited ~74 minutes and ended with nothing handed in.
<!-- PROCESS: BUILDER_PRE_REVIEW.kind_tagged -->
<!-- PROCESS: PLAN_LINTED_BEFORE_REVIEW.deferral_formed -->
- A builder FILES what it finds and leaves, from its own tree (451 T289): `make task-add F=<feature> KIND=<kind>/<domain> TITLE="<title,
  its paths and figures>"` prints its id (a gap a tool missed and you found by hand - a stall, a deadlock - adds `DETECTION=1`:
  tagged `[detection]`, held by no filing hold and ranked first after owed repairs, 477 T626) (KIND, asked of every box, 477 T343: structural, mechanism, local, speed or docs, and
  tooling or map - the kind of change the FOLLOW-UP makes; it is counted under yours as its parent; a measurement or `docs` one adds `FIGURES=`, `POPULATION=`, `BEFORE=`, or `LANDS_CODE=`, 489 T89); list it in the report's CANDIDATES as `filed: T<n>`, and at review-tier `builder` write `Not fixed
  here: <why>. Filed as T<n>; lands before T<m>.` in the plan section's item. WHY: on 2026-11-26 unfiled finds cost eight plan
  review rounds, 23.0 minutes (`docs/records/measurements/2026-11-26/plan-review-rounds/t308-results.md`).
- A builder reads its plan sections by `make plan-section T=<task[,task]>` (a section it names by `T=<that id>`; a `### Step <n>`
  unit by `STEP=<n>`, any other heading by `HEADING="<its opening text>"`, 474 T22), never by grep, sed or a Read over plan.md or
  plan-done.md: those carried 3.68 MB of builders' tool results in two days. `CITED=1` (every section named) printed 4.6 to 18
  times the plain bytes, so take it only when most of them are needed (451 T499, T501).
- A first run can wait for the rest of one crate the tree's pre-warm is building (451 T336; at most 82.7 s measured), and a link
  failure after a killed build (`undefined hidden symbol`) is healed once by `make rust-test` itself.
- Scratch files go at `/tmp/<feature>-t<n>-*`, as the brief says, or carry that prefix in a scratchpad. Builders share both; the
  confinement refuses another task's in `/tmp`, and a landing's sweep takes its own tasks' alone (451 T271, 473 T05, 497 T81).
