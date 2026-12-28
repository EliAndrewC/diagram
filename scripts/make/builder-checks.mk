# The first tier: a builder's checks in its own tree.

# PROCESS: COVERAGE_FLOOR_FULL.landing_tier_only
# THE FIRST TIER (feature 451 T308, the GM 2026-11-26: the full rigor belongs where work reaches main, not where a builder's tree
# hands in). A builder's tree runs this and nothing heavier: the changed crates' tests, lint and format - no coverage
# build, no hook-suite fan-out. Measured 2026-11-26: of a three-builder run's compile minutes coverage builds were 57.9 and coverage
# runs 19.8 against lint 33.2 and test builds 6.2, and every memory and compiler peak fell where three trees were in a coverage build
# at once. The second tier is the landing's gate (make land), once over the batch carried into the lane's tree.
# IT FORMATS BEFORE IT CHECKS, AND ASKS THE LINE BAR (feature 462 T586, the GM 2026-11-28: "twenty minutes as the floor of a tiny change
# is unacceptable"; F462/measurements/2026-11-28/small-task-floor/results.md, cut 5): 3 of the six smallest tasks paid a format-only red
# and the re-run it forced, and 461 T110 and T153 first met the 1,000-line bar at make builder-done. So its first step rewrites the
# changed Rust files of the crates named (format --changed, one line naming them; first, so the tests and lint are kept on the
# formatted text) and it runs no format --check - that stays the landing tier's, make static's.
# LINT IS NOT OFFERED (462 T613; F462/measurements/2026-11-29/t582-lint-slot-waits/results.md): on
# 2026-11-29 57 of 111 tasks in the pool trees turned lint back on with BUILDER_LINT=1, which this notice offered - 212 lint lines,
# 67.2 min, 19 slot waits - so the notice stopped naming the knob. 464 T123 named it again (the correctness tier ejected a lint red);
# 464 T153 took it back out, by the GM's ruling for 462 ("any amount of time that we spend fixing lint errors in the builders affects
# our task throughput"): the tier reports a lint red, never ejects it, and only a lint-repair brief names BUILDER_LINT=1.
# FUNCTION LENGTH AND THE 1,000-LINE BAR ARE LINT TOO (516 T21): the first is clippy's too_many_lines, which promotion's lint refuses, and
# promotion's make static asks the second of the whole tree, so neither is asked here.
# PROCESS: SPEC_LINTED_BEFORE_REVIEW.touched_files_whole
# SPEC-LINT RUNS TOO (462 T629): a builder's unlabeled figure in a specs/open/features/*/research.md met only the lane's push-checks, each stalling a
# batch (358 T05 left 3, T01 11; observed 2026-12-01, method: the lane's push-check output). It lints the WHOLE of each spec file the
# tree touches, against the tree's own base (develop's merge base: another task's red in a file this tree leaves alone is not its),
# not --delta, which subtracts a figure the base already held - 358 T03's tree ran it clean over 11. Seconds;
# BUILDER_SPEC_LINT=0 skips it. make builder-done confirms this green and asks none itself (516 T01).
# PROCESS CITATIONS TOO (477 T292): a new setting with no PROCESS: citation, a citation without its ident's summary or the stale
# baseline row a removal leaves met only the lane's gate - on 2026-12-09 it ejected 477 T241, T249 and T273 and left T283's for T291.
# check process-idents --delta reads what the change can move and refuses only the problems naming a file of the tree's delta against
# develop's merge base, or an ident whose directory holds one; what stands elsewhere is the landing's, which judges the whole tree.
# A build made before the flag answers with a usage exit (2): that is said and skipped, never a builder's red.
# WHAT COMPILES NOTHING WAITS FOR NO BUILD (516 T21): each of these checks, and the base and the comment test before them, runs a build of
# l7r-gate or l7r-rust there is (the launcher's L7R_GATE_AS_BUILT: the tree's own where it is current, else the newest kept one its HEAD
# holds). They took a median 78 s in the runs they ended: the first of them stood behind the shared build of staging's tools, over three
# minutes in one tree with nothing logged, or process-idents built the tree's own (78 builds in two days, a median 92 s). The cost: a
# rule of the check that the tree edits, or its base brought, may not be in the build that judges, so there a red is shown and does not count, and
# promotion asks a fresh build. A wait for a shared build is logged now, a Phase line of step `tool-wait`.
# PROCESS: CHECK_RUN_AT_LATEST_STAGE.comments_compile_nothing, CHECK_RUN_AT_LATEST_STAGE.dependents_at_validation, CHECK_RUN_AT_LATEST_STAGE.lint_at_validation
# PROCESS: CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests, CHECKS_RERUN_ONLY_WHAT_CHANGED.whole_left_to_coverage
# A COMMENT-ONLY CHANGE COMPILES NOTHING HERE (485 T58; the GM 2026-12-15: "if we're only updating comments then we should probably
# not even have the builders recompile, since that can happen at the promotion phase"): `l7r-gate rust comments` reads the delta
# against develop's merge base first (rust/gate/crates/rustc/src/rustc/comments.rs) - `comments` (every .rs file the same without its
# comments, doc comments too, every shell or Makefile change a # line, any .md line, any data file under docs/ (.settings/ aside)
# or specs/ whatever its name, 500 T35, a saved measurement's .py or .sh, or rows only taken out of the process citation baseline,
# 490 T95) runs the format alone, no build, test or lint, a
# doc line clippy refuses red at the promotion instead (the plan review of 2026-12-15: the GM's words part no comment from another);
# `code`, or no answer, every step as before. The checks that compile nothing (spec-lint, process-idents, comment-form) run whatever it says.
# A REPEAT OVER UNMOVED CODE SAYS ITS GREENS (489 T61): 28 of the 238 builder cycles from 2026-12-17T21:00Z to 12-18T15:16Z had no edit
# since the one before, 13,179 s. Each dependent's filtered tests now keep their own green (rust/gate/crates/rustc/src/rustc/kept/part.rs),
# so a second run compiles nothing. Where the coverage step below runs (BUILDER_COVER=1, 489 T69), and only there, `test --cover-next`
# leaves it the whole run of a crate a filtered run (`make rust-test ONLY=`) was green on, on this very code: it runs every test of it.
# WHAT COMPILES NOTHING RUNS FIRST, AND ITS RED ENDS THE RUN (497 T36, the GM 2026-12-19: "Shouldn't it be before, since that check is
# presumably very fast to run, and thus should come first?"): 494 T63's builder read a function 6 lines past the bar and four missing
# citations at the end of a run of over 20 min. So the format (first, as it rewrites what the rest read), the
# audit register on its knob, spec-lint, process-idents and the comment form all run, each red printed, and one red or more ends it
# there: no test, no compile, no build slot.
# PROCESS: GATE_PREFLIGHT_FIRST.builder_checks_cheap_first
# PROCESS: MECHANISM_ARRIVES_WITH_AUDIT.asked_at_landing
# PROCESS: CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in
# THE HAND-IN'S DELTA CHECKS ARE ASKED HERE ALONE (516 T01; the GM, 2026-12-23: "why any testing is happening at hand-in at all"):
# spec-lint, md-size, comment-form, feature-sets and process-idents, which writes the refs.json lists the tree moved; audit-register is the landing
# tier's (462 T592). The green is kept for exactly the files it read (scripts/gates/builder-green.sh), and make builder-done confirms it and
# runs none. With no CRATE= they run alone and compile nothing: documents, a plan section written since the crates' green.
# THEY RUN BESIDE THE TEST RUN'S OWN READING: it is started with them, reads the tree and picks its tests, then waits on fd 4 for their
# `go` before it takes a lock or a build slot (`--after`, rust/gate/crates/rustc/src/rustc/reaching.rs), so that a red still compiles
# nothing and no slot is held for the wait. `go again`: a list was written, named in the file
# $L7R_CHECKS_WROTE, and it reads the tree afresh where a crate it tests reads that list (S2286).
# A STEP ADDED HERE IS PAID FOR BY EVERY BUILDER, many times a day: docs/process/builder-step-checklist.md first, and its row in
# rust/gate/crates/checks/builder-steps.json, or the promotion refuses it.
# PROCESS: BUILDER_STEP_WEIGHED.row_judged
# A MANIFEST'S SECOND FEATURE SET IS TOLD BEFORE ANYTHING COMPILES (S1648), and asked only where a Cargo.toml under rust/ changed: the
# promotion compiles the batch before make static's scan reads it, and every batch after pays for the second build until then.
# PROCESS: RUST_BUILD_SETTINGS.one_feature_set
# A NEW TARGET OR COMMAND OF A MAKE FILE IS HELD TO ITS LISTS BEFORE ANYTHING COMPILES (S862), and asked only where a make file here changed:
# four promotions in three days went red for a line missing from one, with 18 to 55 changes in each.
# Git is asked once whether one did, of the tree already read (`held`, below), which names a file new to git too (S2352).
# PROCESS: BUILDER_STEP_WEIGHED.should_stated
# PROCESS: CHECK_RUN_AT_LATEST_STAGE.make_lists_in_builder
# CHANGING THIS RECIPE: another crate's tests run it, and turned two promotions red for a change to it (r626, r718). About two minutes, asked by no step:
# make rust-test CRATE=rust/gate/crates/task_brief ONLY="builder_brief::tests::crate_checks"
# A CONFLICT WITH staging IS TOLD BEFORE ANYTHING COMPILES (the GM, 2026-12-23): of 74 hand-ins that day 18 were refused for one, after
# their full checks, and 7 of those compiled and tested again. make rust-test and make crate-checks refuse it too, any
# compile being one its resolution owes again (the GM, 2026-12-24), but in a tree that is resolving one already (scripts/gates/meets-staging.sh).
# One in documents alone, whose resolution owes none, is told in a line (S2034).
# PROCESS: CONFLICT_ASKED_BEFORE_COMPILE.conflict_refused
# A GREEN THAT STILL STANDS IS SAID, AND NOTHING RUNS (S2230): with no CRATE=, where nothing moved since the checks that compile nothing
# were green, or only the text of a standalone task's own file. The hand-in confirms by the same script, so no run is owed before it.
# The green is kept anew for the tree as it is, since a hand-in run by a build older than this asks for that very tree. The tree
# is read once for all of it, logged as `green-tree` though no check runs, and where the checks do run they begin on that reading: it
# was read three times (S2286).
# LAST_RUN_OK="<reason>" runs them.
# WHAT CHANGED IS ASKED OF GIT ONCE (S2320): each step made a status and a diff of its own, 0.4 to 0.9 processor seconds. `held`, the tree
# read before the first of them, is handed to each (rust/guard/shared/base/src/untracked.rs), and read again only where the format or
# process-idents wrote a file. The test run has it under a name of its own, for its pick: the tests it starts read the disk.
# PROCESS: CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in
# DOCUMENTS THAT MOVED WHILE THE TESTS RAN (S1831) are asked again by themselves, this many times at most: a builder writes its plan
# section beside the tests, and the whole green was lost for it 69 times on 2026-12-25.
# PROCESS: GUESS
# PROCESS: CHECK_RUN_AT_LATEST_STAGE.documents_moved_keep_green
DOCS_AGAIN = 3
# the crates that hold process-idents, their tests aside: where the tree holds a change of one that the build that ran lacks, its own or
# its base's, builder-checks shows the check's red and does not count it. The base is staging's tip and the build develop's, so a base
# can bring data with the code that reads it before any kept build knows either: on 2026-12-26 S1966 was refused so, for a kind of
# trigger it had not written (S1971). `ran`, below, is the commit of the build that ran: HEAD where it is the tree's own
CHECKS_HELD = rust/gate/crates/checks rust/gate/crates/process_checks ':(exclude,glob)**/tests/**' ':(exclude,glob)**/tests.rs'
FEATURE_SETS = rust/gate/crates/checks/src/checks/guard_deps/feature_sets.rs
# WHICH BUILD ANSWERS IS ASKED ONCE (`there`) and handed to each check (`q`): nine starts of the launcher in one run each walked the
# tree's sources for one answer. THE TIME BETWEEN THE CHECKS IS LOGGED: each start of the launcher (`tool-start`), builder-green.sh's
# reading of the tree (`green-tree`) and the ask of staging (`meets-staging`) adds its span to one file, told to the event log in one
# call at the end.
# PROCESS: GATE_PREFLIGHT_FIRST.builder_checks_cheap_first
SPANS_TOLD = s=$$L7R_STEP_SPANS; unset L7R_STEP_SPANS; [ ! -s "$$s" ] || q measure event-log phase --root "$$top" --src gate --make builder-checks $$(cat "$$s") > /dev/null 2>&1; rm -f "$$s"
builder-checks:  ## [static] the FIRST TIER, a builder's checks in its own tree - in a held tree, where CRATE= is given and code changed, refused at once where the work conflicts with staging's tip in a file of code as its hand-in would (scripts/gates/meets-staging.sh; STAGING_CONFLICT_OK="<reason>" goes on), then a comment-only delta (l7r-gate rust comments, 485 T58) running the format alone, else the changed Rust files of every crate CRATE= names formatted first (rustfmt, one line naming what it rewrote; never red on format alone, 462 T586), then each crate's tests that reach what the delta changed and its declared readers of the tree - the whole crate where the change cannot be followed (its manifest, build.rs, a data file, a line no rule names); the correctness tier runs each changed crate whole (489 T80) -; a crate built on one of them is neither compiled nor tested here, the develop-to-main gate building and testing every crate (516 T03, T19; one you doubt: make rust-test CRATE= ONLY=), all reported, red if any is - before any of those, right after the format, every check that compiles nothing, a red among them ending the run with nothing compiled (497 T36): spec-lint over the whole of each spec file the tree touches (seconds; BUILDER_SPEC_LINT=0 skips it, 462 T629) and process-idents' problems naming the delta's files (a setting uncited, a citation without its summary, a stale baseline row; 477 T292), the lists of the touched idents written, md-size and the comment form, each asked of an l7r-gate there is, none built or waited for (516 T21), the test run reading the tree beside them and compiling only once they are green; each green is kept for exactly the files it read, which make builder-done confirms, and with no CRATE= the checks that compile nothing run alone (516 T01) - the function length and the 1,000-line bar are lint, promotion's - lint (BUILDER_LINT=1, which only a lint-repair brief names, 464 T153) and the push's audit-register row over the tree's delta (BUILDER_AUDIT_REGISTER=1, 451 T527) only on their knob, each run at the landing tier otherwise (462 T592, the GM 2026-11-29); no coverage: a builder writes its tests aiming at 100% and never measures it, the landing tier does (489 T69, the GM 2026-12-18, reversing 477 T678; BUILDER_COVER=1, the opt-in, covers the crates CRATE= names once every check above is green); no hook suites: those run once at the landing's gate over the batch (451 T308)   [CRATE="<dir> ..."]
	@top="$$(git rev-parse --show-toplevel)"; g="$$top/scripts/gates/l7r-gate.sh"; rc=0; b=; held=; r=; h=; \
	q() { case $$1 in rust) a=$$r ;; *) a=$$h ;; esac; L7R_TREE_READ="$$held $$top" L7R_DELTA_BASE="$$b" L7R_GATE_AS_BUILT="$${a:-1}" "$$g" "$$@"; }; \
	L7R_STEP_SPANS=$$(mktemp) && export L7R_STEP_SPANS; trap '$(SPANS_TOLD)' EXIT; \
	$(if $(strip $(CRATE) $(LAST_RUN_OK) $(filter 1,$(BUILDER_AUDIT_REGISTER) $(BUILDER_LINT) $(BUILDER_COVER))),,if held=$$("$$top/scripts/gates/builder-green.sh" stands --keep); then printf 'builder-checks: the green of the checks that compile nothing still stands, so none ran: nothing they read has moved since (LAST_RUN_OK="<reason>" runs them)\n'; exit 0; fi;) \
	seen() { [ -n "$$held" ] || held=$$("$$top/scripts/gates/builder-green.sh" tree) || held=; }; \
	there() { L7R_GATE_PRINT_FRESH=1 L7R_GATE_AS_BUILT=1 "$$g" "$$1"; }; r=$$(there rust); h=$$(there check); \
	ran() { p=$$(cat "$${h%/*}/commit" 2>/dev/null); git -C "$$top" rev-parse -q --verify "$${p:-HEAD}^{commit}" || echo HEAD; }; \
	b="$$(q rust base)" || b="$$(git rev-parse -q --verify refs/heads/develop >/dev/null && git merge-base HEAD develop)"; seen; k=$$(q rust comments --base "$$b") || k=code; export L7R_GATE_KEPT_SAID=1; \
	$(if $(strip $(CRATE)),[ "$$k" != code ] || { "$$top/scripts/gates/meets-staging.sh" refuse; [ $$? -ne 3 ] || exit 1; };) \
	$(if $(strip $(CRATE)),o=$$(q rust format --changed $(foreach c,$(CRATE),--crate "$(c)")) || rc=1; [ -z "$$o" ] || printf '%s\n' "$$o"; case "$$o" in (*"rewrote "*) held= ;; esac; seen;) \
	quick() { [ -n "$$held" ] || held=$$("$$top/scripts/gates/builder-green.sh" tree) || rc=1; \
	$(if $(filter 1,$(BUILDER_AUDIT_REGISTER)),"$$g" check audit-register --delta "$$top" || rc=1;,printf 'builder-checks: audit-register runs at the landing tier (the push table of make land, the develop-to-main promotion), not here (462 T592, the GM 2026-11-29; BUILDER_AUDIT_REGISTER=1 runs it here)\n';) \
	$(if $(filter 0,$(BUILDER_SPEC_LINT)),,q check spec-lint --touched "$$top" || { rc=1; printf 'builder-checks: spec-lint (above) - the lane'"'"'s push-checks refuse these in a spec file this tree touches; label each figure as its line says and run this again (462 T629)\n'; };) \
	q check md-size --base "$${b:-HEAD}" || rc=1; \
	o=$$(q check process-idents --delta "$$top"); c=$$?; [ -z "$$o" ] || printf '%s\n' "$$o"; \
	case "$$o" in *"written: "*) held=$$("$$top/scripts/gates/builder-green.sh" tree) || rc=1 ;; esac; \
	if [ $$c -eq 2 ]; then printf 'builder-checks: process-idents --delta skipped - the l7r-gate that ran predates it (a usage exit); the landing runs the whole check (477 T292)\n'; \
	elif [ $$c -ne 0 ] && { ! git -C "$$top" diff --quiet "$$(ran)" -- $(CHECKS_HELD) || [ -n "$$(git -C "$$top" ls-files -o --exclude-standard -- $(CHECKS_HELD))" ]; }; then \
	  printf 'builder-checks: process-idents (above) does not count here - this tree or its base changed that check, and the build that ran may lack the change; mend what your change made, and promotion asks it of a fresh build\n' >&2; \
	elif [ $$c -ne 0 ]; then rc=1; fi; \
	[ -z "$$(git -C "$$top" diff --name-only "$${b:-HEAD}" $$held -- 'rust/*Cargo.toml')" ] || q check feature-sets --delta "$$top" || { [ $$? -eq 2 ] && printf 'builder-checks: feature-sets --delta skipped - this tree'"'"'s l7r-gate predates it (S1648)\n'; } \
	  || { ! git -C "$$top" diff --quiet "$$(ran)" -- $(FEATURE_SETS) && printf 'builder-checks: feature-sets (above) does not count here - this tree or its base changed that check'"'"'s own list, and the build that ran may lack the change; make static asks it of a fresh build (S164)\n' >&2; } || rc=1; \
	[ -z "$$(git -C "$$top" diff --name-only "$${b:-HEAD}" $$held -- 'scripts/make/*.mk')" ] || q check make-lists --delta "$$top" || { [ $$? -eq 2 ] && printf 'builder-checks: make-lists --delta skipped - this tree'"'"'s l7r-gate predates it (S862)\n'; } || rc=1; \
	q check comment-form --delta "$$top" || { [ $$? -eq 2 ] && printf 'builder-checks: comment-form --delta skipped - this tree'"'"'s l7r-gate predates it (477 T576)\n' || rc=1; }; }; \
	told() { [ $$rc -eq 0 ] || { [ "$$k" = comments ] || printf 'builder-checks: stopped before compiling - no test has run; mend every red above, then run this again (497 T36)\n' >&2; exit 1; }; }; \
	case "$$k$(if $(strip $(CRATE)),,-none)" in comments*) quick; told ;; \
	*-none) quick; told; printf 'builder-checks: no CRATE= named, so nothing was compiled or tested - each changed crate needs its own green: make builder-checks CRATE="<crate dir> ..."\n' ;; \
	*) exec 3>&1; $(if $(filter 1,$(BUILDER_COVER)),quick; told;) for step in $(if $(filter 1,$(BUILDER_COVER)),"test --cover-next","test --reaching") $(if $(filter 1,$(BUILDER_LINT)),lint,); do case "$$step" in \
	*--reaching) v=$$(mktemp) || exit 1; export L7R_CHECKS_WROTE="$$v.wrote"; { quick >&3; echo "$$rc $$held" > "$$v"; case "$$rc$$o" in 0*"written: "*) printf '%s\n' "$$o" | sed -n 's/^check-process-idents: written: \([^ ]*\).*/\1/p' > "$$v.wrote"; echo go again ;; 0*) echo go ;; esac; } \
	  | L7R_PICK_TREE="$$held $$top" "$$g" rust $$step $(foreach c,$(CRATE),--crate "$(c)") --after /dev/fd/4 4<&0 < /dev/null; t=$$?; read -r rc held < "$$v" || rc=1; rm -f "$$v" "$$v.wrote"; told; [ $$t -eq 0 ] || rc=1 ;; \
	*) "$$g" rust $$step $(foreach c,$(CRATE),--crate "$(c)") || rc=1 ;; esac; done; \
	$(if $(filter-out 1,$(or $(BUILDER_COVER),0)),printf 'builder-checks: coverage not run - the landing tier measures it; write your tests aiming at 100%% (489 T69)\n';,if [ $$rc -eq 0 ]; then "$$g" rust cover $(foreach c,$(CRATE),--crate "$(c)") || { rc=1; printf 'builder-checks: coverage (above) - the landing tier refuses these lines in the crates you changed; drive each with a test, or delete it unreached (477 T678)\n'; }; else printf 'builder-checks: coverage not run - a red above first; run this again once it is mended (477 T678)\n'; fi;) ;; esac; \
	$(if $(filter 1,$(BUILDER_LINT)),,[ "$$k" != code ] || printf 'builder-checks: lint skipped - the correctness tier reports a lint red without ejecting it and the one fix-up of the develop-to-main batch mends it (464 T153); BUILDER_LINT=1 runs it here, on a lint-repair brief only\n';) \
	n=0; while [ $$rc -eq 0 ]; do \
	  "$$top/scripts/gates/builder-green.sh" record "$$held" $(CRATE); c=$$?; [ $$c -ne 0 ] || break; \
	  if [ $$c -ne 3 ] || [ $$n -ge $(DOCS_AGAIN) ]; then rc=1; printf 'builder-checks: green, but not kept (above) - run this again once the files stand still\n' >&2; \
	  else n=$$((n + 1)); printf 'builder-checks: the crates keep their green - the checks that compile nothing are asked again, of the documents as they stand now\n'; held=; quick; fi; done; \
	exit $$rc

# PROCESS: CODE_COMMENT_SAYS_WHY.one_comment_form
# ONE RUST COMMENT FORM (477 T576, the GM 2026-12-15): plain `//`, no `///` or `//!`; `make builder-checks` and the hand-in refuse one
# a change wrote (`l7r-gate check comment-form --delta`), and this rewrites exactly those lines - ALL=1 every `.rs` file under rust/,
# a `//!` header running straight into code given a blank line after it: the workspace's one-time sweep.
comment-form-fix: ## [static] rewrite each `///` or `//!` this tree's change wrote to `//` (the one Rust comment form, 477 T576), the base the hand-in's, else the tree's own start in the pool, else develop's merge base (490 T43); ALL=1 sweeps every .rs under rust/   [ALL=1]
	@top="$$(git rev-parse --show-toplevel)"; g="$$top/scripts/gates/l7r-gate.sh"; b="$$("$$g" rust base)" || b="$$(git rev-parse -q --verify refs/heads/develop >/dev/null && git merge-base HEAD develop)"; L7R_DELTA_BASE="$${L7R_DELTA_BASE:-$$b}" "$$g" check comment-form $(if $(filter 1,$(ALL)),--all,--fix) "$$top"
