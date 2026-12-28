# The Rust crates' tests, lint, format and compile checks, and what a crate's split would save.

counters-inert: ## [performance] the work counters change no map: every Rust test passes in the counting build as in the default one, its counters compiled out (features 443, 444; the GM 2026-11-07: "We should probably run with counters compiled out by default")   [FRESH=1 REASON="..."]
	$(FRESH_ESCAPE)
	"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" rust test-counters

crate-split-build:  ## [project] what splitting a crate buys in compile memory and time: the tree at REV checked out into WORK/src, then built pass by pass - warm (-j 3), two clean passes of CRATES (their incremental directories removed, library roots touched) and two passes after one body edit of each EDITS file, at -j 1 - each workspace rustc's peak memory and wall logged by GNU time as cargo's workspace wrapper, each pass's cargo under a build slot and the machine's compiler tokens (499 T52; a -j 1 pass at cargo's own -j 1 on one token); then the table of peaks by crate, kind and pass and each pass's wall and load; a pass done is not run again, so a cut run goes on where it stopped (497 T26, 494 T16's, T40's and T41's wrap.sh, run.sh and drive.sh promoted)   WORK=<dir> REV=<commit> CRATES="<package> ..." [EDITS="<label>=<path under the workspace> ..."] [WORKSPACE=rust] [TOOLCHAIN=<name>]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure crate-split build --work "$(WORK)" --repo "$$(git rev-parse --path-format=absolute --git-common-dir)" --rev "$(REV)" --root "$$(git rev-parse --show-toplevel)" --cargo "$$(command -v cargo || echo "$$HOME/.cargo/bin/cargo")" --crates $(CRATES) $(foreach e,$(EDITS),--edit "$(e)") $(if $(WORKSPACE),--workspace "$(WORKSPACE)",) $(if $(TOOLCHAIN),--toolchain "$(TOOLCHAIN)",)

crate-split-report:  ## [project] make crate-split-build's table again from its work directory's logs: each workspace rustc's peak GiB by crate, kind and pass, and each pass's wall and load (497 T26)   WORK=<dir>
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure crate-split report --work "$(WORK)"

crate-split-replay:  ## [project] what a commit compiles before and after a crate's split: each commit of REV since SINCE that touched a source file of OLD (the old crate's src, tests aside) compiles, after, the crates of CRATES holding its files at LAYOUT (default REV) and every crate built on them; their mean count and lines against the old crate's whole, and each crate's commits (497 T26, 494 T41's replay.py promoted, its figures given again on a581587520)   REV=<commit> SINCE=<date> OLD=<source dir> CRATES="<crate dir> ..." [LAYOUT=<commit>]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure crate-split replay --repo "$$(git rev-parse --path-format=absolute --git-common-dir)" --rev "$(REV)" $(if $(LAYOUT),--layout "$(LAYOUT)",) --since "$(SINCE)" --old "$$OLD" --crates $(CRATES)

# PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.checklist_answered
crate-users:     ## [project] how many crates of rust/ are built on each crate named, by their libraries or their tests, at this tree's HEAD: all of them compile again at its every edit   CRATE="<directory or name> ..." (S2393)
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure pace crate-users $(CRATE)

rust-changed:    ## [tests] the correctness tier's Rust tests (461 T188; the GM 2026-11-29: "That feels like something that could come later in develop to main unless we have good reason to believe we're likely to have frequent downstream problems based on real precedent"): make rust-test RUST_OWN=develop, only the crates whose own files (their sources, a workspace manifest, a declared read, a file they compile in) changed since develop, and of the crates built on them those alone that name a public item the change altered (S1991); every crate runs at the develop-to-main promotion
rust-changed: RUST_OWN = develop
rust-changed: rust-test

lint-changed:    ## [tests] the correctness tier's lint (464 T101: lane-26, -27, -29 and -30 each reached develop with a lint red the tier never ran, and turned their batch red at the landing; since 464 T153 its red is REPORTED on the run and moved lines, never ejected, the develop-to-main batch's one fix-up mending it): l7r-gate rust lint --own develop, clippy over only the crates whose own files changed since develop - 462 T609's own-crate lint, the landing tier's LINT_OWN - the crates built on them not linted, each crate once; the rest of make static stays at the landing tier
	"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" rust lint --own develop

rust-test:       ## [project] cargo test over the Rust phases' crates (or CRATE=<dir>), in the shared target directory - a bare cargo is refused like a bare pytest (feature 444 T17); only the crates whose sources, test binary or declared reads moved since their last green run, the rest's result reused (449 T93); ONLY= hands its words to the test binaries as name filters, a builder's run of the tests its change reaches, kept as no crate's green (451 T435) but as its own, the same words on the same code not run again (489 T61); RUST_OWN=<rev> tests only the crates whose own files changed since its merge base with HEAD, not the crates built on them (461 T188); AGAIN= runs the tests of CRATE= it names, by their whole names, one at a time and once, and says of each whether it passed, failed or is not there (525 T05)   [CRATE=tests/fixtures/rust/fixture] [ONLY="<module::path> ..."] [AGAIN="<test>,<test>"] [RUST_OWN=<rev>] [FRESH=1 REASON="..."]
	$(FRESH_ESCAPE)
	@"$$(git rev-parse --show-toplevel)/scripts/gates/meets-staging.sh" compile; [ $$? -ne 3 ]
	"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" rust test $(if $(CRATE),--crate "$(CRATE)",) $(if $(ONLY),--only "$$ONLY",) $(if $(AGAIN),--again "$$AGAIN",) $(if $(RUST_OWN),--own "$(RUST_OWN)",)

# A FAILURE REPRODUCED UNDER LOAD, BOUNDED (462 T321): builders held the machine at a load of 240 to 400 for over an hour by hand
# (451 T104, T304, 2026-11-26). CMD goes through the environment, as ONLY does, so its quotes and `$` reach the shell whole.
# PROCESS: COMPILER_RUNS_SUPERVISED.load_bounded
under-load:      ## [tests] run CMD in COPIES copies at once, each LOOPS times, beside BURNERS busy loops, every process ended at MAX_MINUTES (at most 60) plus 20 s whatever the caller does - a sentinel in the run's process group kills it - and at once if the caller goes; prints the red count (a run cut by the bound counted apart), the load at its start, peak and end, and writes a Phase line (step under-load); build first (a kill at the bound can cut a rustc), give make rust-test FRESH=1 REASON= so each loop runs again (ONLY= reads a standing green and runs nothing), and run it ALONE in its batch (462 T321)   CMD="<command>" COPIES=<n> LOOPS=<n> MAX_MINUTES=<m> [BURNERS=<n>]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" rust under-load --cmd "$$CMD" --copies "$(COPIES)" --loops "$(LOOPS)" --max-minutes "$(MAX_MINUTES)" --burners "$(or $(BURNERS),0)"

# PROCESS: STATIC_RUNS_PER_TASK.third_run_refused
# THE EDIT LOOP OF A TASK'S CRATES IN ONE COMMAND (451 T170): static-runs' refusal (451 FR-007) names this with the delta's crates
# said once, where it named four commands a crate and reached builders at up to 7,909 characters; each step runs every crate at once.
# FASTEST RED FIRST (468 T230): lane-217's fix-up ran it 11.7 min, coverage green, then red on rustfmt alone, and the day's 11 fix-ups'
# reruns came from rustfmt, clippy or a test, never coverage - so `make lint-fix`'s step (clippy's machine fixes, the format, the
# strict lint) runs first, then the tests, then coverage, and the first red ends it. Before them all, with no compile, the functions too
# long of a held tree (`rust fn-length --held`, 497 T37): a fix-up's, split by its steps and not trimmed to just under the bar.
# PROCESS: FUNCTION_SPLIT_BY_STEPS.asked_of_the_mender
crate-checks:    ## [static] a task's crate-scoped checks while iterating - in a held tree first the functions refused as too long, with no compile (rust fn-length --held, 497 T37), then `make lint-fix`'s step (clippy's machine fixes, the format, the strict lint), then test, then cover, each over every crate CRATE= names, stopping at the first red - the edit loop in place of a third make static (451 FR-007, T170; the order 468 T230)   CRATE="<dir> ..."
	@if [ -z "$(CRATE)" ]; then printf 'make crate-checks: CRATE="<crate dir> ..." is required - e.g. make crate-checks CRATE="rust/guard rust/guard/shared/base"\n' >&2; exit 2; fi
	@"$$(git rev-parse --show-toplevel)/scripts/gates/meets-staging.sh" compile; [ $$? -ne 3 ]
	@g="$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh"; \
	green="$$(git rev-parse --show-toplevel)/scripts/gates/builder-green.sh"; \
	"$$g" rust fn-length --held || exit 1; \
	"$$g" rust lint --fix $(foreach c,$(CRATE),--crate "$(c)") || exit 1; \
	held=$$("$$green" tree) || exit 1; \
	for step in "test --cover-next" cover; do "$$g" rust $$step $(foreach c,$(CRATE),--crate "$(c)") || exit 1; done; \
	: "the crates' green kept for the hand-in of a fix-up or a repair, which confirms it (516 T01)"; \
	"$$green" record "$$held" --tests $(CRATE) || [ $$? -eq 3 ]

# THE LANE'S RE-CHECK ON STAGING'S TIP (465 T20): lane-55 filed repair r96 for a lint red staging's tip had already mended; the lane's
# runner now runs the red's one step over its crates there, once, before it owes a repair or an eject for it.
rust-recheck:    ## [project] the landing lane's re-check of a snapshot batch's red on staging's tip (465 T20): ONE step - lint, format --check, test or cover (465 T22: a cover-build or cover-run red, the crates' coverage) - over the crates CRATE= names, one run, red if it is; run by the lane's runner in its tree, not by hand   STEP=lint|format|test|cover CRATE="<dir> ..."
	@if [ -z "$(CRATE)" ] || [ -z "$(filter lint format test cover,$(STEP))" ]; then printf 'make rust-recheck: STEP=lint|format|test|cover and CRATE="<crate dir> ..." are required - e.g. make rust-recheck STEP=lint CRATE="rust/gate/crates/lane"\n' >&2; exit 2; fi
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" rust $(if $(filter format,$(STEP)),format --check,$(STEP)) $(foreach c,$(CRATE),--crate "$(c)")

# THE LANE'S COMPILE CHECK OF A FIX-UP TAKEN HUNK BY HUNK (468 T124): lane-127's cut repicked fix-up r181 in part (its signature's hunks
# rode, the `let` lines binding their value did not), the candidate did not build and the red was filed on main as integrate r182.
# `cargo check --all-targets` alone, no lint or test: a partial carry's leftover lint is the next gate's to read; only a build it broke
# drops it. `--all-targets` (review f192): a test module or `tests/` file left HEAD's (a call site of a changed signature) builds only
# there; a plain `cargo check` passes it and the gate's `clippy --all-targets` is then red on a change or main.
rust-compiles:    ## [project] the landing lane's compile check of a fix-up carried hunk by hunk (468 T124): `cargo check --all-targets` (tests too) of each crate CRATE= names, red if one does not build; run by the lane's runner in its tree, not by hand   CRATE="<dir> ..."
	@if [ -z "$(CRATE)" ]; then printf 'make rust-compiles: CRATE="<crate dir> ..." is required - e.g. make rust-compiles CRATE="rust/gate/crates/lane"\n' >&2; exit 2; fi
	@"$$(git rev-parse --show-toplevel)/scripts/gates/rust-compiles.sh" $(CRATE)

# FR-008's timer (feature 449 T169): T99's method - each test alone, best of three, a fresh TMPDIR, timed around the process - which
# T160, T164, T167 and T168 each ran by hand. It reports and never refuses: time is never a gate (the GM's performance rule).
test-times:      ## [project] each test of a crate timed alone by T99's method (best of three, a fresh TMPDIR, around the process), those over FR-008's tenth of a second listed, a declared end-to-end test marked; reports, never refuses (449 T169); GIT=1 prints instead, of the crates named, each module with more than 5 tests that start the real git, as rows of git_starts_standing.txt   CRATE=<dir> [GIT=1]
	@if [ -z "$(CRATE)" ]; then printf 'make test-times: CRATE=<crate dir> is required - e.g. make test-times CRATE=rust/building_maps\n' >&2; exit 2; fi
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" rust test-times $(if $(GIT),--git) $(foreach c,$(CRATE),--crate "$(c)")

format:         ## [static] rustfmt over the Rust phases' crates (feature 444 T17), or over CRATE=<dir>'s alone, or FILE=<path>'s alone - that file, not its mod children, with its crate's edition (451 T34)   [CRATE=<dir>] [FILE="<path> ..."]
	"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" rust format $(foreach c,$(CRATE),--crate "$(c)") $(foreach f,$(FILE),--file "$(f)")

# PROCESS: FUNCTION_SPLIT_BY_STEPS.asked_of_the_mender
lint-fix:       ## [static] clippy's machine fixes, then the format, then the strict lint, over CRATE=<dir>'s crates one after another (468 T73, T93): exit 0 says they now lint clean, and that a held tree holds no function refused as too long, nor one split from it, past the lower bar (rust fn-length --held, asked first with no compile; a tree no builder holds, the lane's, is not asked: 497 T37); the lane runs it in a red batch's own tree, a crate a call, before it asks a fix-up builder for lint, and commits what it changed as that builder's head start - or, every tooling crate clean, as the fix-up itself, no builder - builders do not lint   CRATE=<dir>
	@if [ -z "$(CRATE)" ]; then printf 'make lint-fix: CRATE=<crate dir> is required - e.g. make lint-fix CRATE=rust/gate/crates/lane\n' >&2; exit 2; fi
	@g="$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh"; rc=0; "$$g" rust fn-length --held || rc=1; \
	"$$g" rust lint --fix $(foreach c,$(CRATE),--crate "$(c)") || rc=1; exit $$rc
