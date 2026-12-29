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
# NEITHER THE SPEC LINT NOR THE COMMENT FORM IS ASKED HERE (S2274): validation asks both once for all, in make static, where the batch's one
# fix-up mends them. Here they were red in 5 tasks of five days. make decide asks the lint of the feature it names.
# PROCESS: CHECK_RUN_AT_LATEST_STAGE.earlier_only_if_develop_breaks
# PROCESS CITATIONS TOO (477 T292): a new setting with no PROCESS: citation, a citation without its ident's summary or the stale
# baseline row a removal leaves met only the lane's gate - on 2026-12-09 it ejected 477 T241, T249 and T273 and left T283's for T291.
# check process-idents --delta reads what the change can move and refuses only the problems naming a file of the tree's delta against
# develop's merge base, or an ident whose directory holds one; what stands elsewhere is the landing's, which judges the whole tree.
# A build made before the flag answers with a usage exit (2): that is said and skipped, never a builder's red.
# WHAT COMPILES NOTHING WAITS FOR NO BUILD (516 T21): each of these checks, and the base before them, runs a build of
# karo-gate or karo-rust there is (the launcher's KARO_GATE_AS_BUILT: the tree's own where it is current, else the newest kept one its HEAD
# holds). They took a median 78 s in the runs they ended: the first of them stood behind the shared build of staging's tools, over three
# minutes in one tree with nothing logged, or process-idents built the tree's own (78 builds in two days, a median 92 s). The cost: a
# rule of the check that the tree edits, or its base brought, may not be in the build that judges, so there a red is shown and does not count, and
# promotion asks a fresh build. A wait for a shared build is logged now, a Phase line of step `tool-wait`.
# PROCESS: CHECK_RUN_AT_LATEST_STAGE.comments_compile_nothing, CHECK_RUN_AT_LATEST_STAGE.dependents_at_validation, CHECK_RUN_AT_LATEST_STAGE.lint_at_validation
# PROCESS: CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests, CHECKS_RERUN_ONLY_WHAT_CHANGED.whole_left_to_coverage
# A COMMENT-ONLY CHANGE COMPILES NOTHING HERE (485 T58; the GM 2026-12-15: "if we're only updating comments then we should probably
# not even have the builders recompile, since that can happen at the promotion phase"): the test run, which reads the change to pick its
# tests, ends before any lock or slot where all of it is comments (rust/gate/crates/rustc/src/rustc/comments.rs: every .rs file the same
# without its comments, doc comments too, every shell or Makefile change a # line, any .md line, any data file under docs/ (.settings/
# aside) or specs/ whatever its name, 500 T35, a saved measurement's .py or .sh, or rows only taken out of the process citation baseline,
# 490 T95). A doc line clippy refuses is red at the promotion instead (the plan review of 2026-12-15: the GM's words part no comment from
# another). A step of its own asked it in every run, and could have spared a compile in some 10 of 2,183 (S2502). So that no tool is
# compiled or waited for either, the test run too starts on the build there is (KARO_GATE_RUN_AS_BUILT), but for KARO_GATE_OWN_BUILD=1;
# where that build lacks this tree's edits of the program, a line under its red says so. BUILDER_LINT=1 and BUILDER_COVER=1 ask for a
# compile by name, and get it whatever changed. staging is asked without the answer: a conflict stops the hand-in either way.
# A REPEAT OVER UNMOVED CODE SAYS ITS GREENS (489 T61): 28 of the 238 builder cycles from 2026-12-17T21:00Z to 12-18T15:16Z had no edit
# since the one before, 13,179 s. Each dependent's filtered tests now keep their own green (rust/gate/crates/rustc/src/rustc/kept/part.rs),
# so a second run compiles nothing. Where the coverage step below runs (BUILDER_COVER=1, 489 T69), and only there, `test --cover-next`
# leaves it the whole run of a crate a filtered run (`make rust-test ONLY=`) was green on, on this very code: it runs every test of it.
# WHAT COMPILES NOTHING RUNS FIRST, AND ITS RED ENDS THE RUN (497 T36, the GM 2026-12-19: "Shouldn't it be before, since that check is
# presumably very fast to run, and thus should come first?"): 494 T63's builder read a function 6 lines past the bar and four missing
# citations at the end of a run of over 20 min. So the format (first, as it rewrites what the rest read), the
# audit register on its knob, md-size and process-idents all run, each red printed, and one red or more ends it
# there: no test, no compile, no build slot.
# PROCESS: GATE_PREFLIGHT_FIRST.builder_checks_cheap_first
# PROCESS: MECHANISM_ARRIVES_WITH_AUDIT.asked_at_landing
# PROCESS: CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in
# THE HAND-IN'S DELTA CHECKS ARE ASKED HERE ALONE (516 T01; the GM, 2026-12-23: "why any testing is happening at hand-in at all"):
# md-size, feature-sets, split-ties and process-idents, which writes the refs.json lists the tree moved; audit-register is the landing
# tier's (462 T592). The green is kept for exactly the files it read (scripts/gates/builder-green.sh), and make builder-done confirms it and
# runs none. With no CRATE= they run alone and compile nothing: documents, a plan section written since the crates' green.
# THEY RUN BESIDE THE TEST RUN'S OWN READING: it is started with them, reads the tree and picks its tests, then waits on fd 4 for their
# `go` before it takes a lock or a build slot (`--after`, rust/gate/crates/rustc/src/rustc/reaching.rs), so that a red still compiles
# nothing and no slot is held for the wait. `go again`: a list was written, named in the file
# $KARO_CHECKS_WROTE, and it reads the tree afresh where a crate it tests reads that list (S2286).
# A STEP ADDED HERE IS PAID FOR BY EVERY BUILDER, many times a day: docs/process/builder-step-checklist.md first, and its row in
# rust/gate/crates/checks/builder-steps.json, or the promotion files a task against it.
# PROCESS: BUILDER_STEP_WEIGHED.row_judged
# A MANIFEST'S SECOND FEATURE SET IS TOLD BEFORE ANYTHING COMPILES (S1648), and asked only where a Cargo.toml under rust/ changed: the
# promotion compiles the batch before make static's scan reads it, and every batch after pays for the second build until then.
# PROCESS: RUST_BUILD_SETTINGS.one_feature_set
# A NEW TARGET OR COMMAND OF A MAKE FILE IS HELD TO ITS LISTS BEFORE ANYTHING COMPILES (S862), and asked only where a make file here changed,
# or a file of the gate's verbs or of their two lists (532 T88), each verb being held to its lists the same way:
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
# were green, or only open tasks' own files, or a task was filed (S2484). The hand-in confirms by the same script, so no run is owed before it.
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
# the program that picks and runs the tests, for the same question of it
RUNNER_HELD = rust/gate/crates/rustc rust/gate/crates/comments ':(exclude,glob)**/tests/**'
FEATURE_SETS =rust/gate/crates/checks/src/checks/guard_deps/feature_sets.rs
# A NEW TIE OF THE FACTORY'S CODE TO THE PROJECT IT WORKS ON IS REFUSED (F532): code built on the project's, or naming its folders, files or
# words, and a new code file that .settings/split/ puts on no side. Asked only where a file of code changed, in a repository that has those
# lists: the file is in its builder's hands, and the name can go to the project's settings there and then. A tie that met no builder's checks
# is filed by the four-hourly look (rust/gate/crates/pace/src/pace/new_ties.rs).
# PROCESS: MAP_DECISIONS_MARKED_APART.new_tie_refused
SPLIT_CODE = . ':(exclude)docs' ':(exclude)specs' ':(exclude)*.md'
SPLIT_HELD = rust/gate/crates/split ':(exclude,glob)**/tests/**' ':(exclude,glob)**/tests.rs'
# WHICH BUILD ANSWERS IS ASKED ONCE (`there`) and handed to each check (`q`): nine starts of the launcher in one run each walked the
# tree's sources for one answer. THE TIME BETWEEN THE CHECKS IS LOGGED: each start of the launcher (`tool-start`), builder-green.sh's
# reading of the tree (`green-tree`) and the ask of staging (`meets-staging`) adds its span to one file, told to the event log in one
# call at the end.
# PROCESS: GATE_PREFLIGHT_FIRST.builder_checks_cheap_first
SPANS_TOLD = s=$$KARO_STEP_SPANS; unset KARO_STEP_SPANS; [ ! -s "$$s" ] || q measure event-log phase --root "$$top" --src gate --make builder-checks $$(cat "$$s") > /dev/null 2>&1; rm -f "$$s"
# ESCAPE RECORDED ELSEWHERE: LAST_RUN_OK
builder-checks:  ## [static] the FIRST TIER, a builder's checks in its own tree - in a held tree, where CRATE= is given, refused at once where the work conflicts with staging's tip in a file of code as its hand-in would (scripts/gates/meets-staging.sh; STAGING_CONFLICT_OK="<reason>" goes on), then the changed Rust files of every crate CRATE= names formatted first (rustfmt, one line naming what it rewrote; never red on format alone, 462 T586), then, unless the whole change is comments and documents (485 T58), each crate's tests that reach what the delta changed and its declared readers of the tree - the whole crate where the change cannot be followed (its manifest, build.rs, a data file, a line no rule names); the correctness tier runs each changed crate whole (489 T80) -; a crate built on one of them is neither compiled nor tested here, the develop-to-main gate building and testing every crate (516 T03, T19; one you doubt: make rust-test CRATE= ONLY=), all reported, red if any is - before any of those, right after the format, every check that compiles nothing, a red among them ending the run with nothing compiled (497 T36): process-idents' problems naming the delta's files (a setting uncited, a citation without its summary, a stale baseline row; 477 T292), the lists of the touched idents written, and md-size, each asked of a karo-gate there is, none built or waited for (516 T21), the test run reading the tree beside them and compiling only once they are green; each green is kept for exactly the files it read, which make builder-done confirms, and with no CRATE= the checks that compile nothing run alone (516 T01) - the function length and the 1,000-line bar are lint, promotion's - lint (BUILDER_LINT=1, which only a lint-repair brief names, 464 T153) and the push's audit-register row over the tree's delta (BUILDER_AUDIT_REGISTER=1, 451 T527) only on their knob, each run at the landing tier otherwise (462 T592, the GM 2026-11-29); no coverage: a builder writes its tests aiming at 100% and never measures it, the landing tier does (489 T69, the GM 2026-12-18, reversing 477 T678; BUILDER_COVER=1, the opt-in, covers the crates CRATE= names once every check above is green); no hook suites: those run once at the landing's gate over the batch (451 T308)   [CRATE="<dir> ..."]
	@top="$$(git rev-parse --show-toplevel)"; g="$(TOOLS_AT)/scripts/gates/karo-gate.sh"; rc=0; b=; held=; r=; h=; \
	q() { case $$1 in rust) a=$$r ;; *) a=$$h ;; esac; KARO_TREE_READ="$$held $$top" KARO_DELTA_BASE="$$b" KARO_GATE_AS_BUILT="$${a:-1}" "$$g" "$$@"; }; \
	KARO_STEP_SPANS=$$(mktemp) && export KARO_STEP_SPANS; trap '$(SPANS_TOLD)' EXIT; \
	$(if $(strip $(CRATE) $(LAST_RUN_OK) $(filter 1,$(BUILDER_AUDIT_REGISTER) $(BUILDER_LINT) $(BUILDER_COVER))),,if held=$$("$(TOOLS_AT)/scripts/gates/builder-green.sh" stands --keep); then printf 'builder-checks: the green of the checks that compile nothing still stands, so none ran: nothing they read has moved since (LAST_RUN_OK="<reason>" runs them)\n'; exit 0; fi;) \
	seen() { [ -n "$$held" ] || held=$$("$(TOOLS_AT)/scripts/gates/builder-green.sh" tree) || held=; }; \
	there() { KARO_GATE_PRINT_FRESH=1 KARO_GATE_AS_BUILT=1 "$$g" "$$1"; }; r=$$(there rust); h=$$(there check); \
	ran() { p=$$(cat "$${1%/*}/commit" 2>/dev/null); git -C "$$top" rev-parse -q --verify "$${p:-HEAD}^{commit}" || echo HEAD; }; \
	b="$$(q rust base)" || b="$$(git rev-parse -q --verify refs/heads/develop >/dev/null && git merge-base HEAD develop)"; seen; export KARO_GATE_KEPT_SAID=1; \
	$(if $(strip $(CRATE)),"$(TOOLS_AT)/scripts/gates/meets-staging.sh" refuse; [ $$? -ne 3 ] || exit 1;) \
	$(if $(strip $(CRATE)),o=$$(q rust format --changed $(foreach c,$(CRATE),--crate "$(c)")) || rc=1; [ -z "$$o" ] || printf '%s\n' "$$o"; case "$$o" in (*"rewrote "*) held= ;; esac; seen;) \
	quick() { [ -n "$$held" ] || held=$$("$(TOOLS_AT)/scripts/gates/builder-green.sh" tree) || rc=1; \
	$(if $(filter 1,$(BUILDER_AUDIT_REGISTER)),"$$g" check audit-register --delta "$$top" || rc=1;,printf 'builder-checks: audit-register runs at the landing tier (the push table of make land, the develop-to-main promotion), not here (462 T592, the GM 2026-11-29; BUILDER_AUDIT_REGISTER=1 runs it here)\n';) \
	q check md-size --base "$${b:-HEAD}" || rc=1; \
	o=$$(q check process-idents --delta "$$top"); c=$$?; [ -z "$$o" ] || printf '%s\n' "$$o"; \
	case "$$o" in *"written: "*) held=$$("$(TOOLS_AT)/scripts/gates/builder-green.sh" tree) || rc=1 ;; esac; \
	if [ $$c -eq 2 ]; then printf 'builder-checks: process-idents --delta skipped - the karo-gate that ran predates it (a usage exit); the landing runs the whole check (477 T292)\n'; \
	elif [ $$c -ne 0 ] && { ! git -C "$$top" diff --quiet "$$(ran "$$h")" -- $(CHECKS_HELD) || [ -n "$$(git -C "$$top" ls-files -o --exclude-standard -- $(CHECKS_HELD))" ]; }; then \
	  printf 'builder-checks: process-idents (above) does not count here - this tree or its base changed that check, and the build that ran may lack the change; mend what your change made, and promotion asks it of a fresh build\n' >&2; \
	elif [ $$c -ne 0 ]; then rc=1; fi; \
	[ -z "$$(git -C "$$top" diff --name-only "$${b:-HEAD}" $$held -- 'rust/*Cargo.toml')" ] || q check feature-sets --delta "$$top" || { [ $$? -eq 2 ] && printf 'builder-checks: feature-sets --delta skipped - this tree'"'"'s karo-gate predates it (S1648)\n'; } \
	  || { ! git -C "$$top" diff --quiet "$$(ran "$$h")" -- $(FEATURE_SETS) && printf 'builder-checks: feature-sets (above) does not count here - this tree or its base changed that check'"'"'s own list, and the build that ran may lack the change; make static asks it of a fresh build (S164)\n' >&2; } || rc=1; \
	[ -z "$$(git -C "$$top" diff --name-only "$${b:-HEAD}" $$held -- 'scripts/make/*.mk' 'rust/gate/programs/*/src/lib.rs' rust/gate/src/tests/operations.rs rust/gate/crates/core/src/via_make.rs)" ] || q check make-lists --delta "$$top" || { [ $$? -eq 2 ] && printf 'builder-checks: make-lists --delta skipped - this tree'"'"'s karo-gate predates it (S862)\n'; } || rc=1; \
	[ ! -f "$$top/.settings/split/sides.json" ] || [ -z "$$(git -C "$$top" diff --name-only "$${b:-HEAD}" $$held -- $(SPLIT_CODE))" ] || q check split-ties --delta "$$top" || { [ $$? -eq 2 ] && printf 'builder-checks: split-ties --delta skipped - this tree'"'"'s karo-gate predates it (F532)\n'; } \
	  || { ! git -C "$$top" diff --quiet "$$(ran "$$h")" -- $(SPLIT_HELD) && printf 'builder-checks: split-ties (above) does not count here - this tree or its base changed that check, and the build that ran may lack the change; the four-hourly look asks it of what landed (F532)\n' >&2; } || rc=1; }; \
	told() { [ $$rc -eq 0 ] || { printf 'builder-checks: stopped before compiling - no test has run; mend every red above, then run this again (497 T36)\n' >&2; exit 1; }; }; \
	case '$(if $(strip $(CRATE)),tests,none)' in none) quick; told; printf 'builder-checks: no CRATE= named, so nothing was compiled or tested - each changed crate needs its own green: make builder-checks CRATE="<crate dir> ..."\n' ;; \
	*) exec 3>&1; $(if $(filter 1,$(BUILDER_COVER)),quick; told;) for step in $(if $(filter 1,$(BUILDER_COVER)),"test --cover-next","test --reaching") $(if $(filter 1,$(BUILDER_LINT)),lint,); do case "$$step" in \
	*--reaching) a=$${r:-1}; [ -z "$${KARO_GATE_OWN_BUILD:-}" ] || a=; v=$$(mktemp) || exit 1; export KARO_CHECKS_WROTE="$$v.wrote"; { quick >&3; echo "$$rc $$held" > "$$v"; case "$$rc$$o" in 0*"written: "*) printf '%s\n' "$$o" | sed -n 's/^check-process-idents: written: \([^ ]*\).*/\1/p' > "$$v.wrote"; echo go again ;; 0*) echo go ;; esac; } \
	  | KARO_GATE_RUN_AS_BUILT="$$a" KARO_PICK_TREE="$$held $$top" "$$g" rust $$step $(foreach c,$(CRATE),--crate "$(c)") --after /dev/fd/4 4<&0 < /dev/null; t=$$?; read -r rc held < "$$v" || rc=1; rm -f "$$v" "$$v.wrote"; told; \
	  [ $$t -eq 0 ] || { rc=1; [ -z "$$a" ] || git -C "$$top" diff --quiet "$$(ran "$$r")" -- $(RUNNER_HELD) || printf 'builder-checks: the program that ran these tests is a build without what this tree or its base changes in it; where a refusal above is its own and not a test'"'"'s, KARO_GATE_OWN_BUILD=1 builds and runs the tree'"'"'s own\n' >&2; } ;; \
	*) "$$g" rust $$step $(foreach c,$(CRATE),--crate "$(c)") || rc=1 ;; esac; done; \
	$(if $(filter-out 1,$(or $(BUILDER_COVER),0)),printf 'builder-checks: coverage not run - the landing tier measures it; write your tests aiming at 100%% (489 T69)\n';,if [ $$rc -eq 0 ]; then "$$g" rust cover $(foreach c,$(CRATE),--crate "$(c)") || { rc=1; printf 'builder-checks: coverage (above) - the landing tier refuses these lines in the crates you changed; drive each with a test, or delete it unreached (477 T678)\n'; }; else printf 'builder-checks: coverage not run - a red above first; run this again once it is mended (477 T678)\n'; fi;) ;; esac; \
	$(if $(filter 1,$(BUILDER_LINT))$(if $(strip $(CRATE)),,none),,printf 'builder-checks: lint skipped - the correctness tier reports a lint red without ejecting it and the one fix-up of the develop-to-main batch mends it (464 T153); BUILDER_LINT=1 runs it here, on a lint-repair brief only\n';) \
	n=0; while [ $$rc -eq 0 ]; do \
	  "$(TOOLS_AT)/scripts/gates/builder-green.sh" record "$$held" $(CRATE); c=$$?; [ $$c -ne 0 ] || break; \
	  if [ $$c -ne 3 ] || [ $$n -ge $(DOCS_AGAIN) ]; then rc=1; printf 'builder-checks: green, but not kept (above) - run this again once the files stand still\n' >&2; \
	  else n=$$((n + 1)); printf 'builder-checks: the crates keep their green - the checks that compile nothing are asked again, of the documents as they stand now\n'; held=; quick; fi; done; \
	exit $$rc

# PROCESS: CODE_COMMENT_SAYS_WHY.one_comment_form
# ONE RUST COMMENT FORM (477 T576, the GM 2026-12-15): plain `//`, no `///` or `//!`; `make static` refuses one
# under rust/ (`karo-gate check comment-form --tree`), and this rewrites those a change wrote - ALL=1 every `.rs` file under rust/,
# a `//!` header running straight into code given a blank line after it: the workspace's one-time sweep.
comment-form-fix: ## [static] rewrite each `///` or `//!` this tree's change wrote to `//` (the one Rust comment form, 477 T576), the base the hand-in's, else the tree's own start in the pool, else develop's merge base (490 T43); ALL=1 sweeps every .rs under rust/   [ALL=1]
	@top="$$(git rev-parse --show-toplevel)"; g="$(TOOLS_AT)/scripts/gates/karo-gate.sh"; b="$$("$$g" rust base)" || b="$$(git rev-parse -q --verify refs/heads/develop >/dev/null && git merge-base HEAD develop)"; KARO_DELTA_BASE="$${KARO_DELTA_BASE:-$$b}" "$$g" check comment-form $(if $(filter 1,$(ALL)),--all,--fix) "$$top"
