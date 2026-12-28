# The rules every builder holds to, whatever its kind

<!-- PROCESS: BUILDER_STEP_WEIGHED.row_judged -->
Load this file when: you are a builder, sent here by your brief's `Read first` line. Every builder reads this file, so a rule that only some
need goes in a file only their brief names, and what a command says when it refuses is left to that command (477 T112).

THE PROJECT'S RULES: you launch without the root CLAUDE.md. What you need of the CLAUDE.md files is here:

- House style (the hooks correct the first two): hyphens only, no em-dashes or en-dashes; American spellings in prose, tests,
  comments and identifiers; both stop at a quotation (the GM's own writing, `request.md`, `<!-- SOURCE: GM NOTES -->` blocks,
  keeps its own). "People" means samurai: in demographic or analytical writing say humans, inhabitants, population or a caste
  term. "Domain", never "demesne". They/their for a generic office-holder. Never invent setting details against the GM's notes.
<!-- PROCESS: CODE_COMMENT_SAYS_WHY.one_comment_form -->
- One Rust comment form, plain `//` (477 T576): an item's doc is the `//` run directly above it, a module's header the file's
  top `//` block with a blank line after it; validation refuses a `///` or `//!`, and
  `make comment-form-fix` rewrites those you wrote.
- Research labels: every rendering decision is labeled - historically accurate, deliberate deviation, map drawing convention,
  guess (searched, silent), unresearched - at its point of change; an unlabeled guess is the one failure. Where your
  brief says `Research switch: deferred`, a new decision is drawn `UNRESEARCHED`. A `GUESS` or `UNRESEARCHED` number is a knob,
  never a target to defend.
<!-- PROCESS: DEFECTS_FIXED_WHERE_FOUND.fixed_here -->
- Defects (`docs/process/feature-work/part-2.md`): a defect is a wrong outcome, not a difference; fix bugs you find in the work at hand and report
  them; no known regressions (the same file); do the literal thing (`docs/process/feature-work/part-1.md`). No port or change is held to its bytes: tests pass, research
  claims hold.
<!-- PROCESS: TOOL_CALLS_BATCHED.lookups_together -->
<!-- PROCESS: COVERAGE_FLOOR_FULL.whole_gate_full -->
<!-- PROCESS: EVERYTHING_RUNS_THROUGH_MAKE.run_by_target -->
<!-- PROCESS: TESTS_WRITTEN_WITH_CODE.run_with_the_code, TESTS_WRITTEN_WITH_CODE.unseen_fault_shown_first -->
<!-- PROCESS: TESTS_WRITTEN_WITH_CODE.says_what_it_catches, TESTS_WRITTEN_WITH_CODE.no_logic_covered_only -->
- Code: write the tests with the code and run both together, with no run of the new tests before the code (494 T94, the GM
  2026-12-19; `docs/process/audits/red-first-dropped.md`). THE ONE CASE KEPT: a bug fix whose fault you have not seen happen, in a
  log, a transcript or a run (reading it in the code is not seeing it), shows its test failing on the old code first. A test still
  states what it would catch; one of code citing `PROCESS: <IDENT>` also says `// Asserts <IDENT>.<rule>.` (a suite's: `#`), or stands in that `ident.json`'s `untested_by_design`. A task line that asks "Red-first" is read by this rule. Code with no logic (an accessor, a plain data type, a plain copy from one form to
  another) needs only its coverage. How the Rust is written:
  `docs/process/rust-code.md`. No Python is left; new Rust code owes 100% line coverage from its own tests. Everything runs through `make`. Edit with
  `Edit`; batch the reads you know you need. A check that fails in a known way prints the concrete fix, pinned by a test.
<!-- PROCESS: HISTORY_NEVER_REWRITTEN.rewrite_refused -->
<!-- PROCESS: HOST_REPO_NO_GIT_WRITES.git_write_refused -->
- Git: never rewrite history (no rebase, squash, amend or force push); `git -C <path>` for every git call, one tree per command,
  no bare `cd`; nothing against `/host-l7r-repo`. Never append `; echo $?` to a backgrounded command or pipe a gate into `tail`
  before `&&` - both report success on failure; log to a file and read its tail.
- Indexes: a folder's own `CLAUDE.md` (`rust/guard/`, `map-data/`, `research/`) is attached when you read a file under it.
  A make target's recipe is in `scripts/make/`, not the root `Makefile`: `grep -n -A12 '^<target>:' scripts/make/*.mk` finds it.

<!-- PROCESS: BUILDER_CONTEXT_CAP.stop_point_split -->
THE STOP POINT: end where your block's STOP POINT line says. The claims round is the coordinating session's: you run no claims command
and dispatch no `claims-triage` or `impl-drift`; the promotion asks what is owed (516 T19).

<!-- PROCESS: PLAN_REVIEWED_BEFORE_TICK.builder_tier -->
THE REVIEW TIER is said in your block. At `builder` every step in these files stands as written; past it, do as the block's STOP POINT
and HAND IN lines say in place of the plan section, `make decide` and the plan review.

<!-- PROCESS: FLOW_TEST_EXTENDED_WITH_LANE.lane_change_extends_flow -->
THE FLOW TEST (486 T17, plan D1; spec US3 scenario 7): a change to the lane, the hand-in, the filing, the promotion, the
landing, the ejection or the tick extends `rust/gate/crates/lane_flow/src/flow/tests/` with the case it changes or adds, in its commit.

THE KINDS: `fix`, `measurement`, `build-half`, `closing-half` and `fixup` (never chosen by hand), each with its file here. Every
kind that changes source stops at the FIRST TIER's checks.

<!-- PROCESS: COVERAGE_FLOOR_FULL.unrun_message_named -->
- An assertion's failure MESSAGE stays on the assertion's own line or is left out: on a line of its own it is never reached while
  the assertion holds, and the batch gate's coverage refuses it (451 T343).
<!-- PROCESS: COVERAGE_FLOOR_FULL.landing_tier_only -->
<!-- PROCESS: GATE_RUNS_WHOLE_SUITE.whole_before_gate -->
<!-- PROCESS: CHECK_RUN_AT_LATEST_STAGE.lint_at_validation, CHECK_RUN_AT_LATEST_STAGE.dependents_at_validation -->
<!-- PROCESS: GATE_PREFLIGHT_FIRST.builder_checks_cheap_first -->
- TWO TIERS (`docs/process/process-decisions.md`, "Two tiers of checking"): a builder's tree runs the FIRST tier only - `make
  builder-checks CRATE="<the crates it changed>"` (format applied, then every check that compiles nothing - page sizes, process
  citations -, asked of a tool there is, none built or waited for, a red there ending the run, 497 T36, 516 T21; then your crates' tests; a crate built on them is tested at the develop-to-main gate, 516 T03)
  and a changed guard's own suite (below). No lint: the batch's one fix-up mends a lint red (464 T153), and only a lint-repair
  brief's CHECKS line names `BUILDER_LINT=1`. While ITERATING, `make rust-test CRATE=<dir> ONLY="<module::path> ..."` runs only
  the changed modules' tests; it counts as no crate's green, and `make builder-checks` runs each crate's tests that reach your change at the end (489 T80).
  Nothing edited since a run, do not run it again (489 T61): grep the output you have. The same `builder-checks`, `crate-checks` or
  `rust-test` on the same code prints its last output, not a new run (489 T86); a flaky test: `LAST_RUN_OK="<reason>"` runs it.
  The full gate runs once over the batch, in the lane's tree. AIM AT 100% COVERAGE AND NEVER RUN IT (489 T69, the GM 2026-12-18): every
  line you add driven by a test you wrote; the landing tier alone measures it, and a brief that wants it run says so.
<!-- PROCESS: BUILDER_STOPS_READY_TO_LAND.background_held -->
- A process decision's `refs.json` is written by `make builder-checks` and the hand-in, never by you (516 T19).
<!-- PROCESS: STATIC_RUNS_PER_TASK.foreground_closing_refused -->
<!-- PROCESS: CHECK_OUTLIVES_ITS_CALL.run_followed_not_restarted -->
<!-- PROCESS: CHECK_OUTLIVES_ITS_CALL.hand_in_followed -->
<!-- PROCESS: NO_POLLING.review_waited_by_reply -->
- FOREGROUND (464 T68, T86): a builder runs its checks in the foreground, never in the background with its turn ended - each
  interim stop wakes the coordinating session for nothing. The harness moves a subagent's foreground call to the background at
  180 s whatever its timeout, and STOPS it 10 minutes after the move. THE ONE WAIT FOR A CHECK (494 T95): ask `builder-checks`,
  `crate-checks`, `rust-test`, `decide`, `plan-delta` (497 T64: the last two build the tree's gate first) and `guard-messages SUITE=` as `timeout 170 make ...`
  and, while it prints `its check goes on`, the same command again: the check runs on without its call (489 T68), each call follows the one run from its first line, and none is moved or cut. Write your
  plan section between two asks: `specs/`, `docs/` (not `.settings/`), a crate's notes and a crate the check does not build start
  nothing over - a green is asked once more for what reads them - and any other edit does. THE HAND-IN IS WAITED ON THE SAME WAY (497 T14): `timeout 170 make
  builder-done ...`, the very same words (an exported `MSG` too) while it prints `the hand-in goes on`; no edit stops it, so make none
  till it ends, and other words are refused while it runs. Any other make stopped so is lost: wait on it with `timeout 170 tail
  --pid=<pid> -f /dev/null`, repeated until it ends (its pid from `fuser <its output file>`). THE PLAN REVIEW is sent with
  `run_in_background: true` (false holds you) and worked beside; where `make decide` prints several dispatches, send each to the agent its
  `AGENT:` line names, all in one message, and wait for each so. WAIT FOR IT ONCE, only the hand-in left:
  `make wait-reply FORM=plan-review OUTPUT=<the launch's output_file> REPLY=<a scratch file>`, again on exit 3, ends as its `CLEAR` or `BLOCKED`
  lands - never a fixed sleep. A look before then is the same command under `timeout 5`.
<!-- PROCESS: GUARD_MESSAGE_TERSE.review_owed -->
- A CHANGED GUARD'S SUITE IS RUN ONCE, ITS CODE AND WORDS FINAL (470 T09): `make guard-messages SUITE=<guard>`. Mend what is red. A
  wording it names as new is no red: validation has it reviewed (S2277), so dispatch no `message-check` and record no verdict; cut
  one it calls over budget. Give a message you add or change a suite case that renders it, or nothing holds it.
<!-- PROCESS: BUILDER_CONTEXT_CAP.no_sub_agent -->
- A builder FORKS NO AGENT AND SPAWNS NO SUB-AGENT (477 T341): it works its crates itself, `make builder-checks` taking them all;
  its one dispatch is a defined check (the plan review; a fix-up's `message-check`).
- A builder reads its plan sections by `make plan-section T=<task[,task]>` (a section it names by `T=<that id>`; a `### Step <n>`
  unit by `STEP=<n>`, any other heading by `HEADING="<its opening text>"`, 474 T22), never by grep, sed or a Read over plan.md or
  plan-done.md.
- A task you build inside yours: `Built here: T<n> - <what>`, its own line of your plan section; once reviewed, `ALSO=T<n>` at the hand-in.
- Filing a stall or deadlock you found and a tool missed: `DETECTION=1`.
- Never `find /`: logs, state: `/diagram/.git/[bl]*`, tool and test builds: `~/.cache/l7r-cargo-target/<tree>/`.
- Scratch files go at `/tmp/<feature>-t<n>-*`, as the brief says, or carry that prefix in a scratchpad. Builders share both; the
  confinement refuses another task's in `/tmp`, and a landing's sweep takes its own tasks' alone.
<!-- PROCESS: WHO_MAY_WRITE_WHERE.builder_confined -->
- LARGE SCRATCH, 1 GB or more in all (a GUESS; one clone is 0.44 GB, so a replay's trees), goes on `/diagram`'s own disk, never `/tmp`:
  `/diagram/.git/l7r-tmp-kept/builders/<feature>-t<n>-*` (`standalone-s<n>-*`). Make copies there by `git clone --shared`, and run git
  only inside one: elsewhere there it acts on `/diagram`'s own repository. Delete each copy as soon as its figure is written; the
  hourly sweep takes what you forget only after 3 days (S1827).
