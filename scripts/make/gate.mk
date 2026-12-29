# The whole gate and what it runs: make done, make static, make quick, make verify, the push's conditions.

rust-tooling:   ## [tests] every check, hook, gate and make target that reads Python's syntax tree or .py files has its row in rust/gate/crates/checks/rust-tooling.md, saying what it becomes in the Rust phases; a step of hooks-test (feature 443)
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check rust-tooling

# done runs every phase and reports every failure together, cheapest phase first.
# A run too fast to have worked is not stamped green (`l7r-gate check run-plausible`): make runs $(MAKE)
# sub-invocations even under -n, so a dry run once wrote a green record the push honored.
# PROCESS: COVERAGE_FLOOR_FULL.whole_gate_full
# PROCESS: GATE_PREFLIGHT_FIRST.cheap_first
# PROCESS: GATE_PREFLIGHT_FIRST.verified_skips
# PROCESS: GATE_PREFLIGHT_FIRST.tree_still
# PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.red_gate_held
# PROCESS: EXPENSIVE_RUN_NOT_REPEATED.green_gate_cadence
# PROCESS: EXPENSIVE_RUN_NOT_REPEATED.red_rerun_free
# PROCESS: PUSH_NEEDS_GREEN_GATE.stamped_on_green
# PROCESS: PUSH_NEEDS_GREEN_GATE.hooks_test_skipped
# What this runs replaced: its baseline is measured again, or the task that does so is filed.
# PROCESS: TARGET_TIME_RATCHETED.baseline_pinned
# PROCESS: TARGET_TIME_RATCHETED.done_on_the_median
# PROCESS: TARGET_TIME_RATCHETED.full_runs_only
# PROCESS: GATE_ASKS_FREE_DISK.asked_first
# ESCAPE RECORDED HERE: ARBITER_OK as landing
done:         ## [tests] tier 3, the whole gate: lint, the static checks, the reference map, every test and the 100% floors; run once at the end, backgrounded   FULL=1 INCREMENTAL=0
	$(DISK_FLOOR)
	$(if $(ARBITER_OK),$(LOGESCAPE) ARBITER_OK "$$ARBITER_OK",@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" arbiter gate-held || exit 1)
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" lock acquire "$$(git rev-parse --absolute-git-dir)" "$$PPID"
	$(if $(PREFLIGHT_OK),$(LOGESCAPE) PREFLIGHT_OK "$$PREFLIGHT_OK",@:)
	@$(if $(PREFLIGHT_OK),:,if [ -z "$(FULL)" ] && "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" state verified-done >/dev/null 2>&1; then :; else tp=$$(date +%s); "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" preflight --root "$$(git rev-parse --show-toplevel)" || { touch "$$(git rev-parse --absolute-git-dir)/gate-preflight-red"; printf '\n\033[1mGATE FAILED: preflight\033[0m (fix it and re-run; nothing expensive has run)\n'; exit 1; }; $(RUNSTATS) phase-pre "$$(git rev-parse --absolute-git-dir)" preflight $$(( $$(date +%s) - tp )) "$(CURDIR)" 2>/dev/null || true; fi)
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" preflight --root "$$(git rev-parse --show-toplevel)" --tree-snap "$$(git rev-parse --absolute-git-dir)/gate-tree.json"
	@if [ -z "$(FULL)" ] && "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" state verified-done; then \
	  root=$$(git rev-parse --show-toplevel 2>/dev/null) && [ -n "$$root" ] && "$$root/scripts/gates/l7r-gate.sh" stamp --write diagram $$("$$root/scripts/gates/l7r-gate.sh" state kept-for) || true; \
	  "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check run-plausible --reuse $(DONE_NAME) || exit 1; \
	  if ! "$$root/scripts/gates/l7r-gate.sh" stamp --fresh hooks >/dev/null 2>&1; then echo "make done: ...but the hooks stamp is stale (a hook path changed; the set and its why in the tree crate's stamp.rs, 468 T208) - running make hooks-test first"; $(MAKE) --no-print-directory hooks-test FROM_DONE= ||{ $(LOGRUN) $(DONE_NAME) reference 0 failed:hooks-test; $(COMMIT_RUN_RECORD) failed; exit 1; }; fi; \
	  $(LOGRUN) $(DONE_NAME) reference 0 already-verified; $(STATE_WRITE) green-local $(DONE_NAME) reused; $(COMMIT_RUN_RECORD) already-verified; \
	  printf '\n\033[1mgate green\033[0m (already verified - nothing the gate exercises has changed since the last green run)\n'; exit 0; \
	fi; \
	$(if $(FULL),$(MAKE) --no-print-directory bypass-audit || exit 1;,) \
	T0=$$(date +%s); fail=""; \
	G=$$(git rev-parse --absolute-git-dir); $(RUNSTATS) start "$$G" 2>/dev/null || true; \
	statics() { for phase in static format $(if $(filter-out integrated,$(or $(PORT),unreadable)),seeds,); do \
	  printf '\n\033[1m== %s ==\033[0m\n' "$$phase"; ts=$$(date +%s); \
	  $(MAKE) --no-print-directory $$phase || { fail="$$fail $$phase"; $(RUNSTATS) fail "$$G" $$phase 2>/dev/null; }; \
	  $(RUNSTATS) phase "$$G" $$phase $$(( $$(date +%s) - ts )) "$(CURDIR)" 2>/dev/null || true; \
	done; }; \
	: "THE STATIC CHECKS BESIDE THE TESTS AT rust-only (feature 444 T36; the GM 2026-11-07: \"Can static checks run in parallel with everything else?\"): they ran first so a red one stopped the gate before the reference map was rolled, and at rust-only no map is rolled - so they run in the background, their output kept and shown after the tests, both groups' failures reported together"; \
	par=$(if $(filter rust-only,$(PORT)),yes,); \
	if [ -n "$$par" ]; then ( statics; printf '%s' "$$fail" > "$$G/static-fail" ) > "$$G/static.log" 2>&1 & spid=$$!; else statics; fi; \
	if [ -z "$$par" ] && [ -n "$$fail" ]; then RUN_STATS="$$($(RUNSTATS) end "$$G" 2>/dev/null)" $(LOGRUN) $(DONE_NAME) "$(if $(FULL),full,reference)" "$$(( $$(date +%s) - $$T0 ))" "failed:$$fail"; $(COMMIT_RUN_RECORD) red; $(STATE_WRITE) failed-gate $(DONE_NAME); printf '\n\033[1mGATE FAILED:%s\033[0m (the static checks run FIRST now, so the map roll has not happened - fix these and re-run)\n' "$$fail"; exit 1; fi; \
	tr=$$(date +%s); $(if $(filter rust-only,$(PORT)),printf '\nreference step SKIPPED - the port switch stands at rust-only (feature 444 FR-023): make done rolls no map\n';,$(if $(REF_OK),$(LOGESCAPE) REF_OK "$$REF_WHY"; $(LOGBYPASS) permitted "REF_OK - reference step skipped: $$REF_WHY"; printf '\nreference step SKIPPED (REF_OK, logged to .git/l7r-records/bypass-log/ and the firing log)\n';,$(MAKE) --no-print-directory _reference || { $(RUNSTATS) fail "$$G" reference 2>/dev/null; RUN_STATS="$$($(RUNSTATS) end "$$G" 2>/dev/null)" $(LOGRUN) $(DONE_NAME) "$(if $(FULL),full,reference)" "$$(( $$(date +%s) - $$T0 ))" "failed: reference"; $(COMMIT_RUN_RECORD) red; $(STATE_WRITE) failed-gate $(DONE_NAME); exit 1; };)) $(RUNSTATS) phase "$$G" reference $$(( $$(date +%s) - tr )) "$(CURDIR)" 2>/dev/null || true; \
	for phase in hooks-test counters-inert; do \
	  printf '\n\033[1m== %s ==\033[0m\n' "$$phase"; \
	  if [ "$$phase" = hooks-test ] && root=$$(git rev-parse --show-toplevel 2>/dev/null) && "$$root/scripts/gates/l7r-gate.sh" stamp --fresh hooks; then \
	    printf 'hooks-test: skipped - no hook path changed since a green hooks-test, its key %s (the set and its why in the tree crate%ss stamp.rs; the GM 2026-12-05, 468 T208)\n' "$$("$$root/scripts/gates/l7r-gate.sh" stamp --key hooks 2>/dev/null)" "'"; continue; fi; \
	  ts=$$(date +%s); $(MAKE) --no-print-directory $$phase FROM_DONE=1 || { fail="$$fail $$phase"; $(RUNSTATS) fail "$$G" $$phase 2>/dev/null; }; \
	  $(RUNSTATS) phase "$$G" $$phase $$(( $$(date +%s) - ts )) "$(CURDIR)" 2>/dev/null || true; \
	done; \
	if [ -n "$$par" ]; then wait $$spid; cat "$$G/static.log"; fail="$$(cat "$$G/static-fail" 2>/dev/null)$$fail"; rm -f "$$G/static.log" "$$G/static-fail"; fi; \
	if [ -n "$$fail" ]; then RUN_STATS="$$($(RUNSTATS) end "$$G" 2>/dev/null)" $(LOGRUN) $(DONE_NAME) "$(if $(FULL),full,reference)" "$$(( $$(date +%s) - $$T0 ))" "failed:$$fail"; $(COMMIT_RUN_RECORD) red; $(STATE_WRITE) failed-gate $(DONE_NAME); printf '\n\033[1mGATE FAILED:%s\033[0m (every phase ran - fix them together, then re-run once)\n' "$$fail"; exit 1; fi; \
	root=$$(git rev-parse --show-toplevel 2>/dev/null); \
	mode=$(if $(FULL),full,incremental); sel=; \
	[ -z "$$root" ] || "$$root/scripts/gates/l7r-gate.sh" preflight --root "$$root" --tree-check "$$(git rev-parse --absolute-git-dir)/gate-tree.json" || { RUN_STATS="$$($(RUNSTATS) end "$$G" 2>/dev/null)" $(LOGRUN) $(DONE_NAME) "$(if $(FULL),full,reference)" "$$(( $$(date +%s) - $$T0 ))" "failed: tree moved"; $(STATE_WRITE) failed-gate tree-moved; $(COMMIT_RUN_RECORD) failed; exit 1; }; \
	"$$root/scripts/gates/l7r-gate.sh" check run-plausible $(DONE_NAME) "$$(( $$(date +%s) - $$T0 ))" "$$mode" || exit 1; \
	: "A RUN TOLD TO KEEP CHECKS ACROSS A FIX-UP IS GREEN FOR ITS OWN LANE ATTEMPT ALONE (standalone S9): the crate checks it kept did not run on the fixed code, so the next gate must find no green here and run them"; \
	own=$${L7R_KEPT_ACROSS:+--this-attempt}; \
	[ -n "$$root" ] && "$$root/scripts/gates/l7r-gate.sh" stamp --write diagram $$own && "$$root/scripts/gates/l7r-gate.sh" stamp --write page $$own || true; \
	RUN_MODE="$$mode" RUN_SELECTED="$$sel" RUN_STATS="$$($(RUNSTATS) end "$$G" 2>/dev/null)" $(LOGRUN) $(DONE_NAME) "$(if $(FULL),full,reference)" "$$(( $$(date +%s) - $$T0 ))" green; $(COMMIT_RUN_RECORD) green; \
	root=$$(git rev-parse --show-toplevel); \
	scp="$(if $(FULL),full,reference)"; \
	med=$$("$$root/scripts/gates/l7r-gate.sh" measure gatecost $(DONE_NAME) "$$scp" 2>/dev/null | grep -oE '^[0-9]+' | head -1); \
	n=$$("$$root/scripts/gates/l7r-gate.sh" measure gatecost --count $(DONE_NAME) "$$scp" 2>/dev/null || echo 0); \
	if [ "$$mode" = incremental ]; then printf 'ratchet: not judged - a run that reuses results times the change, not the gate; the median is over FULL=1 runs\n'; else "$$root/scripts/gates/l7r-gate.sh" measure ratchet $(DONE_NAME) "$$(( $$(date +%s) - $$T0 ))" "$${med:-}" "$$scp" "$$n" || exit 1; fi; \
	$(STATE_WRITE) green-local $(DONE_NAME) $$own; \
	$(if $(FULL),printf '\n\033[1mgate green (FULL - plus the perf bookends)\033[0m\n',printf '\n\033[1mgate green\033[0m (the whole suite and every pool map; `FULL=1` adds only the perf bookends)\n')

# ---- expensive: they generate ----
# THE OWED LIST IS READ AGAIN AFTER THE REDRAW (449 T289, 2026-11-22): a compound not current has no legend now, so the list read before
# `make map` redrew it held none of the units its new elements owe; the snapshot took that list and dropped the genkan's glyph-check
# and size-audit and the round-trip's ten. Don't snapshot the first reading once a map was redrawn.
# PROCESS: REVIEW_ON_GREEN_GATE.verify_prepares, REVIEW_ON_GREEN_GATE.gate_as_typed
# THE REVIEW TREE (451 T164, 2026-11-22): the gate and the snapshot judged the coordinator's shared working tree, so three builders' half-done
# edits turned the 449 T312 bundle's gate red or "tree moved" four times and seven finished verdicts NOT-REVIEWABLE. Both build in a
# worktree at a temporary commit of the bundle's own files on HEAD (scripts/gates/review-tree.sh, which keeps the redraw rule above);
# each unit is judged by that gate's record, never the coordinator's tree's stamp.
verify:        ## [tests] THE PAIRED RUN: the gate and the review snapshot built together in the review tree, a worktree at a commit of the bundle's own files (feature 151; 451 T164)   T=<task(s)> [F=<feature>] [FILES="<paths no task's edit names>"] [REVIEW_TREE_OK="<why>"]
##  T=<task(s)>      the bundle whose work is reviewed: the files lines filed under its tasks name go into the review commit
##  F=<feature>      the tasks' feature (default: $SPECIFY_FEATURE)
# ESCAPE RECORDED ELSEWHERE: REVIEW_TREE_OK
##  FILES="<paths>"  the bundle's files no task's line names (a make target's write), taken in too
	@printf '\033[1mverify\033[0m: starts the gate and takes the review snapshots; dispatch the reviews once the gate is green (`make verify-wait`).\n'
	@if [ -z "$(T)" ]; then printf 'make verify: T= is required - the task(s) whose work is reviewed, so the review tree holds their files and no other builder'"'"'s (451 T164): make verify T=<task(s)> [F=<feature>] [FILES="<paths>"]\n' >&2; exit 2; fi
	@f="$(or $(F),$(SPECIFY_FEATURE))"; [ -n "$$f" ] || { printf 'make verify: F= is required (no SPECIFY_FEATURE exported): make verify F=<feature> T=$(T)\n' >&2; exit 2; }; \
	  set -f; REVIEW_TREE_OK="$(REVIEW_TREE_OK)" bash "$$(git rev-parse --show-toplevel)/scripts/gates/review-tree.sh" "$$f" "$(T)" $$FILES

verify-wait:    ## [tests] wait for the gate `make verify` started, on ITS OWN log, and print its verdict - run it with run_in_background (exit 0 green, 1 red, 3 no log, 4 timed out, 5 the gate died)
	@bash "$$(git rev-parse --show-toplevel)/scripts/gates/verify_wait.sh"

# ---- the push ----
ci-status:      ## [project] the delta, the route and a gated push's conditions   ROUTE=1 -> just DIRECT|GATED
##  ROUTE=1  print just DIRECT|GATED instead of the whole condition table
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" ci status $(if $(ROUTE),--route,)
engine-key:      ## [project] the content hash the gate and the push key on   REF=<commit>
##  REF=<commit>  which commit to key (default: HEAD)
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" delta key $(or $(REF),HEAD)

gated-check:    ## [project] {internal} a gated push may land: its conditions, refused unless each holds. Called by sync-with-main.sh
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" ci gated-check

LOGRUN = "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" log run

RUNSTATS = "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure runstats

# A RUN'S RECORD IS NO LONGER COMMITTED (462 T595): it is written to the run records' store, <common .git>/l7r-records, outside the
# tree, so scripts/gates/commit-run-record.sh (feature 375 amendment 7) went and its call sites do nothing
COMMIT_RUN_RECORD = :

# PROCESS: PUSH_NEEDS_GREEN_GATE.stamped_on_green
# THE PAGE'S TESTS, THEN ITS STAMP (S1389): the tests that read map-data/interactive/assets/ are all in rust/building_maps, whose kept green
# an asset edit unkeys. The key is taken first, so an asset edited while they run is not stamped. While the map work is off the crate is left
# out and the run says so, as in make done (HELD_CODE_LEFT_UNCHECKED.held_code_left_out). The gate is called with no nested make: make runs
# a line that names one even under -n, and a dry run would write the stamp.
page-check:     ## [tests] what an asset edit owes at push: run the page's tests (rust/building_maps) and, only where they are green, write the `page` stamp
	@gate="$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh"; ran=$$("$$gate" stamp --key page) || exit 1; \
	"$$gate" rust test --crate rust/building_maps || { printf 'page-check: the page tests did not pass (above), so no page stamp is written\n  fix: mend what they name, then make page-check again\n' >&2; exit 1; }; \
	"$$gate" stamp --write page "$$ran"

# THE SHARED DIFFERENTIAL RUNNER (feature 449 T161; the GM 2026-11-16 and 2026-11-11): every port's comparison runs here, not through a
# hand-written driver loop. The default reruns only the sides whose key moved; VERIFY=1 reruns every new side and writes the report a
# plan's case count cites (`make decide` refuses an uncited one); ALL=1 takes a REASON, which the runner itself refuses short and records
# in the guard log, so a direct `l7r-gate diff-run --all` is held the same (docs/process/diff-run.md). JOBS=n runs the owed sides on n workers,
# each in its own world (feature 449 T173: T170's verify spent 381 of its 392.6 s building and removing worlds, one after another).
diff-run:       ## [project] run a differential's cases on both sides, rerunning only what a fix touched (feature 449 T161; docs/process/diff-run.md)   CASES=<cases file> [ONLY=<case name>] [VERIFY=1] [TWICE=1] [ALL=1 REASON="..."] [JOBS=n]
	@if [ -z "$(CASES)" ]; then printf 'make diff-run: CASES=<cases file> is required (docs/process/diff-run.md has the format)\n' >&2; exit 2; fi
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" diff-run "$(CASES)" $(if $(ONLY),--only "$(ONLY)",) $(if $(VERIFY),--verify,) $(if $(TWICE),--twice,) $(if $(ALL),--all --reason "$$REASON",) $(if $(JOBS),--jobs "$(JOBS)",)

# PROCESS: GATE_PREFLIGHT_FIRST.cheap_first
preflight:      ## [tests] the gate's first phase, in seconds: a probe test left in the tree refused, the derived files regenerated (docs, building-programs, glossary), the record built and its pointers resolved, make quick - the first failure stops it (feature 375; GATE_PREFLIGHT_FIRST cheap_first)
	@$(call TIMED,preflight,preflight,"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" preflight --root "$$(git rev-parse --show-toplevel)")

# Timed with date +%s, not $$SECONDS: make's shell is sh, where SECONDS is unset.
# The ratchet judges a run that built no tool and is not the gate's preflight; the green is recorded once it passes (S1435). It has a line
# of its own, since `make -n quick`, which `make task-add` reads, runs any line that names $(MAKE). make reads a recipe whole before its
# first line runs, so QUICK_T0 is the start.
# What this runs replaced: its baseline is measured again, or the task that does so is filed.
# PROCESS: TARGET_TIME_RATCHETED.baseline_pinned
# PROCESS: TARGET_TIME_RATCHETED.quick_on_the_run
quick:           ## [tests] tier 2: the fast tree checks (no Python test remains since feature 449 T211; pytest is gone since T213, ruff since T158)
	$(eval QUICK_T0 := $(shell date +%s))@$(call TIMED,quick,quick,$(MAKE) --no-print-directory _quick)
	$(if $(FROM_PREFLIGHT),,@root=$$(git rev-parse --show-toplevel); "$$root/scripts/gates/l7r-gate.sh" measure ratchet quick "$$(( $$(date +%s) - $(QUICK_T0) ))" --built "$${L7R_GATE_TARGET:-$$HOME/.cache/l7r-cargo-target/$${root##*/}}" "$(QUICK_T0)")
	@printf '\n\033[1mquick: clean\033[0m - `make done` before pushing.\n'
	@$(STATE_WRITE) green-local quick

# make quick's checks, timed whole by `quick` into its Phase line (feature 451 T153)
# THE DERIVED FILES (451 T198): each file `make done`'s preflight regenerates is checked here too, so a stale one fails a builder's
# closing checks naming its regenerate command instead of costing a red `make done` (0.4-0.7 s each warm, 2026-12-12; pinned by `derived_quick.rs`, a scan of `check tree-scans`).
# PROCESS: GATE_PREFLIGHT_FIRST.derived_in_quick
# PROCESS: GATE_PREFLIGHT_FIRST.quick_engine_last
# PROCESS: SPEC_LINTED_BEFORE_REVIEW.run_before_round
# THE CHEAP CHECKS FIRST (477 T409): the text, size and ident checks, then the tree-wide ones, then
# the derived files; `building-maps building-programs --check` last, as it builds `l7r-building-maps` from this tree's sources where stale (342 s
# cold in pool tree b4, 2026-12-12; every other line 0.07-3.4 s), so a red on md-size or process-idents comes back in seconds.
# PROCESS: HOUSE_STYLE_CORRECTED.delta_fails_quick
# PROCESS: HELD_CODE_LEFT_UNCHECKED.held_steps_skipped
_quick:
	@$(MAKE) --no-print-directory _doc-checks
	@g="$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh"; "$$g" switches map-skip "make quick's building-maps building-programs --check" || "$$g" building-maps building-programs --check

# EVERY LINE OF QUICK BUT ITS ENGINE BUILD (500 T35): the conversion checklist sent a light tree, where nothing compiles, to make quick,
# which is refused there, so its text, size, ident and tree checks ran on no hand-in (500 T58, T61). quick runs this and then the build,
# so the two never differ. The delta is read from the tree's own start, as make builder-checks reads it: from develop's merge base, a
# tree taken on staging's tip is red on the staged words of other tasks (29 of feature 510's, 2026-12-24).
doc-checks:     ## [tests] make quick without its engine build: the text, size, ident, tree and derived-file checks, in seconds - what a light tree runs before its hand-in, as nothing compiles there (500 T35)
	@g="$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh"; b="$${L7R_DELTA_BASE:-$$(L7R_GATE_AS_BUILT=1 "$$g" rust base)}" || b="$$(git merge-base HEAD develop)"; export L7R_DELTA_BASE="$$b"; \
	$(call TIMED,doc-checks,doc-checks,$(MAKE) --no-print-directory _doc-checks)
	@printf '\n\033[1mdoc-checks: clean\033[0m\n'

# PROCESS: FILE_LINE_CAP.over_bar_refused
# PROCESS: MARKDOWN_SIZE_CAPPED.bar_refused
_doc-checks:
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check house-style-delta --selftest >/dev/null
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check house-style-delta .
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check question-size
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check md-size
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check process-idents .
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check procedures .
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check process-coverage .
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check gm-attributions .
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check measurement-doc .
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check spec-lint --delta .
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check file-scale .
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" make-docs . --check
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record check glossary
	@if "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check needs partial-citations; then "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check partial-citations .; fi

# PROCESS: EVERYTHING_RUNS_THROUGH_MAKE.prompt_answered
bypass-audit:    ## [project] every escape token taken, with the reason its user gave   (the FULL prompt reads this)
	@why="$$REF_WHY"; \
	if [ -n "$$why" ] && [ ! -t 0 ]; then \
	  printf "\n\033[1mREFUSED: a FULL run with REF_WHY set, with nothing attached to answer for it.\033[0m\n\n"; \
	  printf "The prompt below exists because its default answer is NO. Passing REF_WHY on the\n"; \
	  printf "command line skips it, and a backgrounded run cannot be asked to reconsider - which is\n"; \
	  printf "exactly how feature 126 ran the full gate THREE times against a standing instruction to\n"; \
	  printf "run only the reference settlement. Every bypass was logged and none was stopped.\n\n"; \
	  printf "  \033[1mmake rust-test CRATE=rust/building_maps\033[0m  the pool sweep: every pool sheet through its tier's checks\n"; \
	  printf "  \033[1mmake done\033[0m        reference + lint/types + the suite (NOT the quick one)\n\n"; \
	  printf "If you truly need the FULL set, run it in the FOREGROUND and answer the prompt.\n\n"; \
	  $(LOGBYPASS) refused "$$why"; \
	  exit 1; \
	fi; \
	if [ -z "$$why" ]; then \
	  printf '\n\033[1mAbout to run the FULL test set.\033[0m\n\n'; \
	  printf 'The default rebuilds the reference settlement alone. The full set also rolls every\n'; \
	  printf 'live pool map and re-gates each - minutes, not seconds.\n\n'; \
	  printf '\033[1mMost of the time the right answer here is to back out.\033[0m Press Enter to CANCEL\n'; \
	  printf 'and run the reference-scope gate instead - that is the default and it is usually right.\n\n'; \
	  printf 'Legitimate reasons to continue: the reference map is itself under surgery and expected\n'; \
	  printf 'to fail; you are bisecting a knowingly-red tree; the subject is a check that only fires\n'; \
	  printf 'on a non-reference map; you are about to push and need the full pre-push verdict.\n'; \
	  printf 'Not legitimate: wanting to see everything, impatience, or "while I am here".\n\n'; \
	  printf 'Reason to continue (Enter cancels): '; \
	  if [ ! -t 0 ]; then printf '\n\033[1mREFUSED: this prompt has no terminal to answer it\033[0m - a backgrounded or piped run cannot be asked; run it in the foreground, or use the target that does not prompt.\n\n'; exit 1; fi; read why || true; \
	fi; \
	if [ -z "$$why" ]; then \
	  $(LOGBYPASS) cancelled "(no reason given - backed out at the prompt)"; \
	  printf '\n\033[1mCancelled - good call.\033[0m Nothing expensive ran.\n'; \
	  printf 'Run `make done` on its own for the reference-scope gate.\n\n'; \
	  exit 1; \
	fi; \
	mkdir -p dev; \
	$(LOGBYPASS) permitted "$$why"; \
	printf '\nlogged to .git/l7r-records/bypass-log/ - proceeding\n\n'

_reference:
	@:

# PROCESS: IDLE_SESSION_RUNS_TESTS.own_record
# PROCESS: IDLE_SESSION_RUNS_TESTS.whole_gate
IDLE_CTX = $(eval IDLE_CTX := $(shell $(SWITCH) idle 2>/dev/null || echo unreadable))$(IDLE_CTX)
DONE_NAME = $(if $(filter 0,$(IDLE_CTX)),done,idle-done)
idle-tests:     ## [tests] {inactive: arming is disabled - the GM turned it off 2026-09-06; the target still runs by hand} what an idle session runs unattended (feature 136): the whole gate, never FULL, recorded as `idle-done`
	@PAIR_OK="idle run: no session attached to dispatch a review" $(MAKE) --no-print-directory done INCREMENTAL=0; rc=$$?; \
	  "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" log usage --tool idle-tests --kind target --outcome "$$( [ $$rc -eq 0 ] && echo passed || echo failed )"; \
	  exit $$rc

# PROCESS: AGENT_STALL_REPORTED.status_on_ask
builder-status:  ## [project] each builder of an open task the session reads as running, said working or stalled, and each dead-producer waiter, by the idle check's own reading: the session's last Stop list, re-read now (451 T193) - the coordinator's status of a builder, never its last message   [TRANSCRIPT=<the session's .jsonl; default the newest under ~/.claude/projects/-diagram>]
	@t="$(TRANSCRIPT)"; [ -n "$$t" ] || t=$$(ls -t "$$HOME"/.claude/projects/-diagram/*.jsonl 2>/dev/null | head -1); \
	  "$$(git rev-parse --show-toplevel)/scripts/hooks/l7r-guard.sh" --builder-status "$$t"

.PHONY: builder-status

fresh-tally:      ## [performance] seeds nobody has used: the failed share pooled, by form and by cause (feature 417)   [COMMIT=<sha prefix>] [SINCE=<UTC stamp>]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure fresh-tally $(if $(COMMIT),--commit "$(COMMIT)",) $(if $(SINCE),--since "$(SINCE)",)

guard:           ## [static] {internal} refuse to run in main's tree - main is the integration point, never a workspace
	@top=$$(git rev-parse --show-toplevel 2>/dev/null); \
	[ -n "$$top" ] && [ "$$DIAGRAM_ALLOW_MAIN" != 1 ] || exit 0; \
	: "MAIN IS THE RESOLVER'S MAIN-CHECKOUT (463 T069, plan D2; the old shape's arms - a tree holding .clones/ is main, a path under .clones/ never is - removed by 476 T54, step 11; asked alone since 476 T96: it waited on layout shape answering layout, the old shape's distinction, so an unanswered shape - the command dropped - left main empty and refused nothing): asked unbuilt as builder-done asks it; no answer (no binary: a fixture's stub, a tree not yet built) refuses nothing, and /diagram always has develop's shared tools build (L7R_GATE_TOOLS)"; \
	g="$$top/scripts/gates/l7r-gate.sh"; \
	main=$$(L7R_GATE_TOOLS=1 L7R_GATE_STALE_OK=1 L7R_GATE_NO_BUILD=1 "$$g" layout main-checkout 2>/dev/null); \
	if [ "$$top" = "$$main" ]; then \
	    echo "ERROR: this ran from the MAIN tree ($$top). Main is the integration point, never a workspace."; \
	    echo "Check CLAUDE.md, section 'Worktrees' (reload CLAUDE.md if it has fallen out of your context"; \
	    echo "window): work in your tree under /diagram/.worktrees/<role> - the coordinator's, or the pool tree your"; \
	    echo "brief names - and run this same command there. (GM override: DIAGRAM_ALLOW_MAIN=1)"; \
	    exit 1; \
	fi

static format test: | guard

# THE CLAIMS FORM BEFORE THE LANDING (feature 449 T169): `claims coverage --rust` names a walked crate's unit with no `Research:` claim,
# which T168 met only at `make claims-owed`, before lint; it reads the Rust alone, 0.05 s over every walked crate (measured 2026-11-17).
# PROCESS: GUARD_CRATE_NOT_DEPENDED_ON.no_dependent
# NO CRATE BUILDS ON THE GUARD (feature 451 T66): `check guard-deps` refuses a manifest under rust/ naming `l7r_guard`, but the guard's,
# so a hook edit keeps rebuilding the guard alone (T58: 1 crate where the dependents made it 32); it names the shared crates instead.
# EVERY STEP RUNS, EVERY RED TOGETHER (feature 468 T17): the steps were this recipe's lines and make stops at the first that fails, so a
# lint red hid `rust cover` and `rust dead` (lane-69-1.log); scripts/gates/static-run.sh runs each step as its own unit, all side by
# side, and names every red in its last line. The step list and its why are its header; tests/hooks/test-static-run.sh pins it.
static:        ## [static] the static checks, every step run side by side and every red reported together (468 T17, scripts/gates/static-run.sh): file-scale, the Rust crates' checks (was `lint`), each crate's kept green result reused while its inputs stand (449 T93); LINT_OWN=<rev> lints only the crates whose own files changed since its merge base with HEAD, not the crates built on them (462 T581, a knob; make land's gate sets it to origin/main, 462 T609)   [FRESH=1 REASON="..."] [LINT_OWN=<rev>]
	$(FRESH_ESCAPE)
	@LINT_OWN="$(LINT_OWN)" "$$(git rev-parse --show-toplevel)/scripts/gates/static-run.sh"

# THE PORT SWITCH (feature 444 amendment 8, FR-023; the GM 2026-11-07: "the functionality of a make done or a make land are both
# going to have to change temporarily"): at rust-only, make done rolls no map - no map-rolling test, no reference map, no floor that
# rolls a settlement - so nothing waits on the Python stages after the Rust front. `make port-integrated` throws it back.
# The project's program answers it (F532.T67). One that gives no answer is said, and skips nothing: the seed
# roll of rust-only and the reference step of integrated both run.
PORT = $(eval PORT := $(shell $(SWITCH) state port 2>/dev/null || { echo 'make: the port switch gave no answer (make switches says why) - the seed roll and the reference step both run' >&2; echo unreadable; }))$(PORT)

# PYTEST IS GONE (feature 449 T213, after T211 deleted the last Python test and FR-001b, the GM 2026-11-10: "Yes delete everything except
# that group, please."): the gate's test phase (`test`, `test-full`), `test-file`, `durations` and `soak` ran pytest and are retired with
# it; the Rust crates' tests run under `make rust-test` and `make static`, the guard suites under `make hooks-test`.
