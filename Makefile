# The diagram project's operations: `make help` lists them, `make docs` writes docs/generated/make-targets.html from the `##` lines.
# A target's `##` line is published help text: keep notes and escape markers off it.
# PROCESS: RECIPE_COMMENT_NEVER_RUNS.comment_runs_nothing
# Comments go above a target as `#` lines. A recipe's `: "..."` string is shell, so a backtick or $$( in it RUNS.
# A .PHONY name with no rule still exits 0, a caller passing having run nothing: retire a target's .PHONY entry with its rule
# (tests/hooks/test-make-only-hooks.sh section 7 fails on one, feature 449 T223).
# FILE_SIZE_OK: one table of targets its readers take whole by this one path (make docs, the citation, setting and audit checks, the carry that merges it by target); an include would hide targets from each

# FREE TEXT REACHES A RECIPE THROUGH THE ENVIRONMENT, NEVER THROUGH A QUOTED SHELL WORD (feature 449 T186): `--units "$(UNITS)"`
# put a claim key holding `well` in backticks inside a double-quoted shell word, so the shell ran `well` and the bundle refused.
# Each name below is made a simple variable holding its text as given (make no longer expands a $ in it) and exported, and a
# recipe reads it as "$$NAME", which the shell expands once and never reads again. A list (URLS, MATCH, ...) is split by the shell
# with globbing off (`set -f`, then an unquoted $$NAME or a loop over it), one argument a word as before, so a `?` or `*` in a URL
# stays itself. A recipe naming one as $(NAME) outside an $(if ...) test fails tests/hooks/test-make-only-hooks.sh section 6; a
# path, a number, an id or an enum stays $(NAME) (the plan's T186 list).
FREE_TEXT = UNITS WITH KEYS KEY CLASS KIND SUBJECT REASON GROWTH_REASON SPREAD NOTE WHY WORDS TITLE MSG FINDING OLD NEW RESULT \
	FIXED_BY OUTCOME SOUGHT SOURCE STATUS WRITE LINE Q Q_JA Q_ZH Q_KO QUESTION TERMS K MARK URL REVIEW APPROVED REREAD \
	ARBITER_OK PREFLIGHT_OK REF_WHY SET_DOWN_OK HOLD_OK MISSING_OK COVER_OK NOT_OWED_OK PLAN_REVIEW_OK KEY_CAP_OK WRITE_CAP_OK \
	CHECK_ORDER_OK URLS MATCH NONE SHARD EXTRA IMAGES DIRS LAND SUITES PERF_LATER_OK DEFER_FORM_OK QUICK_OK BY OVER NAME ALSO ITEM \
	WHAT FILING_WAITS_OK
$(foreach v,$(FREE_TEXT),$(if $(filter command line environment,$(origin $(v))),$(eval override $(v) := $$(value $(v)))$(eval export $(v))))

.PHONY: rust-changed lint-changed hooks-changed audits state-push state-restore modal-bundle modal-prepass done docs static format guard _reference _quick bypass-audit quick page-check tick claim open-features audit guard-edit context-ok guard-log scratch-sweep cache-clean disk-sweep disk-audit hooks-test guard-messages citations fragment-move \
	 switches _switch research-deferred research-open tiers tiers-init tiers-staged tiers-origin _tiers-switch \
	 map maps cohort cohort-landing hamlet placement-stages pool-index pool-index-if-stale compound render-sync idle-tests \
	 pack-audit help \
	 notes-census glossary page-lit picture-diff \
	 ci-status gated-check

# A STANDALONE TASK NAMES ITS OWN HOME (498 T24): `T=S123` needs no F=, and an exported SPECIFY_FEATURE, or an F= given, is another
# feature's. The recipes take the key `standalone` where a feature's number stands.
ifneq ($(filter S0% S1% S2% S3% S4% S5% S6% S7% S8% S9%,$(firstword $(T))),)
override F := standalone
endif

# ---- performance: a bookend pair over band 1 is a flag mentioned at landing, never a refusal ----

work-budget:    ## [performance] the counted work of the reference hamlet per stage, from the Rust driver built with its counters, against its budget at 10/20/40/80 households (features 443, 444)   [WRITE=1: replace the standing record docs/generated/work-budget.md]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure work-budget $(if $(WRITE),--write,)

rust-tooling:   ## [tests] every check, hook, gate and make target that reads Python's syntax tree or .py files has its row in docs/guidance/engine/rust-tooling.md, saying what it becomes in the Rust phases; a step of hooks-test (feature 443)
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check rust-tooling

# PROCESS: MAP_CHECKS_WAIT_ON_SWITCH.map_paths_skipped
work-budget-review: ## [performance] the push's ratchet: on a push carrying engine code, every ACCEPTED hamlet stage held to its accepted figure and twice its budget at 40 and 80 households (a form at its own sizes), every pool-sheet stage to twice its budget on each sheet, re-counted only where what it reads moved; a stage nothing counts is printed, never passed silently; no arbiter accept clears it (features 443, 444 FR-022, 449 T224)   ROUTE=<GATED|GATED-LOCAL|DIRECT>
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" switches map-skip "the work-budget review" || "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure work-budget-review "$(ROUTE)"

work-budget-bundle: ## [performance] the work-budget agent's bundle: MODE=budget a stage's derivation (refused holding code or today's counts), MODE=audit the landed code against its counters (feature 443)   MODE=budget|audit PHASE=<stage> [DERIVATION=<file>] [BUDGET=<file>]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" work-budget-bundle "$(MODE)" "$(PHASE)" $(if $(DERIVATION),--derivation "$(DERIVATION)",) $(if $(BUDGET),--budget "$(BUDGET)",)

budget-set:     ## [performance] a stage's FIRST work budget, only from a SOUND work-budget MODE BUDGET verdict; refused on a stage already budgeted; the budget is per thing x the derivation's own items at each size (features 443, 444)   PHASE=<stage> PER_THING=<ops> EXPONENT=<e> ITEMS_AT_20=<n> ITEMS_AT_40=<n> ITEMS_AT_80=<n> DERIVATION=<file> VERDICT=<verdict file> | ARBITER=ask:<id> SPREAD="<low>-<high> at <households>" (the round arbiter's accept, feature 444 FR-013) [REASON="<why above today's count at 40>"] [GROWTH_REASON="<why its n is bounded>": past rubric S6's 1.15 from 20 to 80] [LOWER=1: re-pin a budgeted stage, no higher at any size] [RAISE=1: raise a budgeted stage on a SOUND re-derivation naming the work its first missed (444 FR-022) - past twice its first at 40 with SECOND=<an independent MODE BUDGET's SOUND>, never past 10 times it] | a Mode A stage, its derivation sized by `Sizes: pool sheets`: PHASE= DERIVATION= VERDICT= alone, its budget the derivation's Totals line on each sheet (feature 449 T201)
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" budget-change set "$(PHASE)" "$(PER_THING)" "$(EXPONENT)" "$(DERIVATION)" "$(VERDICT)" $(if $(ARBITER),--arbiter "$(ARBITER)",) $(if $(SPREAD),--spread "$$SPREAD",) $(if $(ITEMS_AT_10),--items-at-10 "$(ITEMS_AT_10)",) $(if $(ITEMS_AT_20),--items-at-20 "$(ITEMS_AT_20)",) $(if $(ITEMS_AT_40),--items-at-40 "$(ITEMS_AT_40)",) $(if $(ITEMS_AT_80),--items-at-80 "$(ITEMS_AT_80)",) $(if $(REASON),--reason "$$REASON",) $(if $(GROWTH_REASON),--growth-reason "$$GROWTH_REASON",) $(if $(LOWER),--lower,) $(if $(RAISE),--raise,) $(if $(SECOND),--second "$(SECOND)",)

budget-sheets:  ## [performance] a Mode A stage's counted operations against its per-sheet budget (docs/settings/work-budget.json's sheet_stages, set by make budget-set on a pool-sheet derivation): each sheet's ratio, and those past twice it (feature 449 T201)   PHASE=<stage> COUNTS="<sheet>=<ops> <sheet>=<ops> ..."
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" budget-change sheets "$(PHASE)" "$(COUNTS)"

budget-change:  ## [performance] change a budgeted stage's figure with the GM's own words, checked against the session by the hook budget-change-hooks and logged in docs/records/work-budget-changes.jsonl (feature 443)   PHASE=<stage> TO=<ops per thing> [EXPONENT=<e>] [ITEMS_AT_<h>=<items>, at the stage's own sizes: 20 40 80, a form's 10 20 (449 T253)] [DERIVATION=<file> VERDICT=<SOUND verdict>: re-point it, 444 FR-015] WORDS="<the GM's words>" | a pool-sheet stage: TO="<sheet>=<ops> ..." and/or DERIVATION= VERDICT= (its Totals), WORDS= (449 T243)
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" budget-change change "$(PHASE)" "$$TO" $(if $(EXPONENT),--exponent "$(EXPONENT)",) $(if $(ITEMS_AT_10),--items-at-10 "$(ITEMS_AT_10)",) $(if $(ITEMS_AT_20),--items-at-20 "$(ITEMS_AT_20)",) $(if $(ITEMS_AT_40),--items-at-40 "$(ITEMS_AT_40)",) $(if $(ITEMS_AT_80),--items-at-80 "$(ITEMS_AT_80)",) $(if $(DERIVATION),--derivation "$(DERIVATION)",) $(if $(VERDICT),--verdict "$(VERDICT)",) --words "$$WORDS"

budget-accept:  ## [performance] accept a rebuilt phase: its MODE AUDIT verdict WITHIN and its counted operations at its sizes (40 and 80 households; a form at its own) in the newest work-budget run at most its budget (LEEWAY: at most twice it, 444 FR-022), recorded as the figures the push's ratchet holds (feature 444 FR-005)   PHASE=<stage> AUDIT=<MODE AUDIT verdict file, in the repository beside the stage's derivation> [ARBITER=<the round arbiter's accept, when the audit's last round was not WITHIN>] | a pool-sheet stage: COUNTS="<sheet>=<ops> ..." its count on every sheet, held to its budget there (449 T243)
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" budget-change accept "$(PHASE)" "$(AUDIT)" $(if $(ARBITER),--arbiter "$(ARBITER)",) $(if $(COUNTS),--counts "$$COUNTS",)

budget-program: ## [performance] set the whole roll's work budget with the GM's own words, checked and logged as budget-change is (feature 443; 444 FR-002)   OPS_AT_40=<ops> EXPONENT=<e> WORDS="<the GM's words>"
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" budget-change program "$(OPS_AT_40)" "$(EXPONENT)" --words "$$WORDS"

counters-inert: ## [performance] the work counters change no map: every Rust test passes in the counting build as in the default one, its counters compiled out (features 443, 444; the GM 2026-11-07: "We should probably run with counters compiled out by default")   [FRESH=1 REASON="..."]
	$(FRESH_ESCAPE)
	"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" rust test-counters

# THE RUST CHECKS REUSE A CRATE'S LAST GREEN RESULT BY DEFAULT (feature 449 T93; the GM 2026-11-11: "being able to reuse things which have
# already been compiled, and also the results of tests which have already run so that we don't have to run them again, is exactly what we
# should be doing"): a crate's test, cover, lint and dead run again only when its sources, the crates it builds from, or what its tests
# declare they read moved (`rust/gate/crates/rustc/src/rustc.rs`). Every crate fresh is an escape that states its reason and is recorded
# (`FRESH=1 REASON="..."`), or `make done FULL=1`'s own logged path; `INCREMENTAL=0` and `FULL` on these targets once turned reuse off silently.
FRESH_ESCAPE = $(if $(FRESH),$(LOGESCAPE) FRESH "$$REASON",@:)
static rust-test counters-inert: export L7R_RUST_FRESH := $(if $(FRESH),1,$(L7R_RUST_FRESH))
done: export L7R_RUST_FRESH := $(if $(FULL),1,)

STATE = "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" state write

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
# PROCESS: TARGET_TIME_RATCHETED.done_on_the_median
# PROCESS: TARGET_TIME_RATCHETED.full_runs_only
# PROCESS: GATE_ASKS_FREE_DISK.asked_first
done:          ## [tests] tier 3, the whole gate: lint, the static checks, the reference map, every test and the 100% floors; run once at the end, backgrounded   FULL=1 INCREMENTAL=0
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
	  $(LOGRUN) $(DONE_NAME) reference 0 already-verified; $(STATE) green-local $(DONE_NAME) reused; $(COMMIT_RUN_RECORD) already-verified; \
	  printf '\n\033[1mgate green\033[0m (already verified - nothing the gate exercises has changed since the last green run)\n'; exit 0; \
	fi; \
	$(if $(FULL),$(MAKE) --no-print-directory bypass-audit || exit 1;,) \
	T0=$$(date +%s); fail=""; \
	rm -f "$$(git rev-parse --absolute-git-dir)/roll-cache-class"; \
	G=$$(git rev-parse --absolute-git-dir); $(RUNSTATS) start "$$G" 2>/dev/null || true; \
	statics() { for phase in static format $(if $(filter rust-only,$(PORT)),seeds,); do \
	  printf '\n\033[1m== %s ==\033[0m\n' "$$phase"; ts=$$(date +%s); \
	  $(MAKE) --no-print-directory $$phase || { fail="$$fail $$phase"; $(RUNSTATS) fail "$$G" $$phase 2>/dev/null; }; \
	  $(RUNSTATS) phase "$$G" $$phase $$(( $$(date +%s) - ts )) "$(CURDIR)" 2>/dev/null || true; \
	done; }; \
	: "THE STATIC CHECKS BESIDE THE TESTS AT rust-only (feature 444 T36; the GM 2026-11-07: \"Can static checks run in parallel with everything else?\"): they ran first so a red one stopped the gate before the reference map was rolled, and at rust-only no map is rolled - so they run in the background, their output kept and shown after the tests, both groups' failures reported together"; \
	par=$(if $(filter rust-only,$(PORT)),yes,); \
	if [ -n "$$par" ]; then ( statics; printf '%s' "$$fail" > "$$G/static-fail" ) > "$$G/static.log" 2>&1 & spid=$$!; else statics; fi; \
	if [ -z "$$par" ] && [ -n "$$fail" ]; then RUN_STATS="$$($(RUNSTATS) end "$$G" 2>/dev/null)" $(LOGRUN) $(DONE_NAME) "$(if $(FULL),full,reference)" "$$(( $$(date +%s) - $$T0 ))" "failed:$$fail"; $(COMMIT_RUN_RECORD) red; $(STATE) failed-gate $(DONE_NAME); printf '\n\033[1mGATE FAILED:%s\033[0m (the static checks run FIRST now, so the map roll has not happened - fix these and re-run)\n' "$$fail"; exit 1; fi; \
	tr=$$(date +%s); $(if $(filter rust-only,$(PORT)),printf '\nreference step SKIPPED - the port switch stands at rust-only (feature 444 FR-023): make done rolls no map\n';,$(if $(REF_OK),$(LOGESCAPE) REF_OK "$$REF_WHY"; $(LOGBYPASS) permitted "REF_OK - reference step skipped: $$REF_WHY"; printf '\nreference step SKIPPED (REF_OK, logged to .git/l7r-records/bypass-log/ and the firing log)\n';,$(MAKE) --no-print-directory _reference || { $(RUNSTATS) fail "$$G" reference 2>/dev/null; RUN_STATS="$$($(RUNSTATS) end "$$G" 2>/dev/null)" $(LOGRUN) $(DONE_NAME) "$(if $(FULL),full,reference)" "$$(( $$(date +%s) - $$T0 ))" "failed: reference"; $(COMMIT_RUN_RECORD) red; $(STATE) failed-gate $(DONE_NAME); exit 1; };)) $(RUNSTATS) phase "$$G" reference $$(( $$(date +%s) - tr )) "$(CURDIR)" 2>/dev/null || true; \
	for phase in hooks-test counters-inert; do \
	  printf '\n\033[1m== %s ==\033[0m\n' "$$phase"; \
	  if [ "$$phase" = hooks-test ] && root=$$(git rev-parse --show-toplevel 2>/dev/null) && "$$root/scripts/gates/l7r-gate.sh" stamp --fresh hooks; then \
	    printf 'hooks-test: skipped - no hook path changed since a green hooks-test, its key %s (the set and its why in the tree crate%ss stamp.rs; the GM 2026-12-05, 468 T208)\n' "$$("$$root/scripts/gates/l7r-gate.sh" stamp --key hooks 2>/dev/null)" "'"; continue; fi; \
	  ts=$$(date +%s); $(MAKE) --no-print-directory $$phase FROM_DONE=1 || { fail="$$fail $$phase"; $(RUNSTATS) fail "$$G" $$phase 2>/dev/null; }; \
	  $(RUNSTATS) phase "$$G" $$phase $$(( $$(date +%s) - ts )) "$(CURDIR)" 2>/dev/null || true; \
	done; \
	if [ -n "$$par" ]; then wait $$spid; cat "$$G/static.log"; fail="$$(cat "$$G/static-fail" 2>/dev/null)$$fail"; rm -f "$$G/static.log" "$$G/static-fail"; fi; \
	if [ -n "$$fail" ]; then RUN_STATS="$$($(RUNSTATS) end "$$G" 2>/dev/null)" $(LOGRUN) $(DONE_NAME) "$(if $(FULL),full,reference)" "$$(( $$(date +%s) - $$T0 ))" "failed:$$fail"; $(COMMIT_RUN_RECORD) red; $(STATE) failed-gate $(DONE_NAME); printf '\n\033[1mGATE FAILED:%s\033[0m (every phase ran - fix them together, then re-run once)\n' "$$fail"; exit 1; fi; \
	root=$$(git rev-parse --show-toplevel 2>/dev/null); \
	mode=incremental; sel=; \
	[ -z "$$root" ] || "$$root/scripts/gates/l7r-gate.sh" preflight --root "$$root" --tree-check "$$(git rev-parse --absolute-git-dir)/gate-tree.json" || { RUN_STATS="$$($(RUNSTATS) end "$$G" 2>/dev/null)" $(LOGRUN) $(DONE_NAME) "$(if $(FULL),full,reference)" "$$(( $$(date +%s) - $$T0 ))" "failed: tree moved"; $(STATE) failed-gate tree-moved; $(COMMIT_RUN_RECORD) failed; exit 1; }; \
	"$$root/scripts/gates/l7r-gate.sh" check run-plausible $(DONE_NAME) "$$(( $$(date +%s) - $$T0 ))" "$$mode" || exit 1; \
	: "A RUN TOLD TO KEEP CHECKS ACROSS A FIX-UP IS GREEN FOR ITS OWN LANE ATTEMPT ALONE (standalone S9): the crate checks it kept did not run on the fixed code, so the next gate must find no green here and run them"; \
	own=$${L7R_KEPT_ACROSS:+--this-attempt}; \
	[ -n "$$root" ] && "$$root/scripts/gates/l7r-gate.sh" stamp --write diagram $$own && "$$root/scripts/gates/l7r-gate.sh" stamp --write page $$own || true; \
	$(if $(BROWSER_SKIP),,[ -n "$$root" ] && "$$root/scripts/gates/l7r-gate.sh" stamp --write browser $$own || true;) \
	RUN_MODE="$$mode" RUN_SELECTED="$$sel" RUN_STATS="$$($(RUNSTATS) end "$$G" 2>/dev/null)" $(LOGRUN) $(DONE_NAME) "$(if $(FULL),full,reference)" "$$(( $$(date +%s) - $$T0 ))" green "$$(cat "$$(git rev-parse --absolute-git-dir)/roll-cache-class" 2>/dev/null || true)"; $(COMMIT_RUN_RECORD) green; \
	root=$$(git rev-parse --show-toplevel); \
	cls=$$(cat "$$(git rev-parse --absolute-git-dir)/roll-cache-class" 2>/dev/null || true); \
	scp="$(if $(FULL),full,reference)"; \
	med=$$("$$root/scripts/gates/l7r-gate.sh" measure gatecost $(DONE_NAME) "$$scp" "$${cls:-}" 2>/dev/null | grep -oE '^[0-9]+' | head -1); \
	n=$$("$$root/scripts/gates/l7r-gate.sh" measure gatecost --count $(DONE_NAME) "$$scp" "$${cls:-}" 2>/dev/null || echo 0); \
	if [ "$$mode" = incremental ]; then printf 'ratchet: incremental run (%s tests) - not judged; the median is over full runs\n' "$$sel"; else "$$root/scripts/gates/l7r-gate.sh" measure ratchet $(DONE_NAME) "$$(( $$(date +%s) - $$T0 ))" "$${med:-}" "$${cls:-}" "$$scp" "$$n" || exit 1; fi; \
	$(STATE) green-local $(DONE_NAME) $$own; \
	$(if $(FULL),printf '\n\033[1mgate green (FULL - plus the perf bookends)\033[0m\n',printf '\n\033[1mgate green\033[0m (the whole suite and every pool map; `FULL=1` adds only the perf bookends)\n')

COHORT_FRESH = 4

# ---- iteration switches (docs/settings/switches.json) ----
SWITCH = "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" switches

switches:       ## [project] the iteration switches: claims, port and research, with reason, who and when (feature 132; research 451 T244), then the tiers' knobs as make tiers shows them (461 T130)
	@$(SWITCH) show
claims-report-only: ## [project] CLAIMS AT REPORT - a claims finding refuses no landing and files no task; it is checked and listed by make claims-report (feature 445; the shipped state)   REASON="..."
##  REASON=<text>  why claims go to report - recorded with who and when
	@$(MAKE) --no-print-directory _switch AXIS=claims STATE=report MSG="claims at report"
claims-clean:   ## [project] CLAIMS CLEAN - a landing refuses while make claims-report lists any open finding, so a finding is fixed where it is noticed (feature 445)   REASON="..."
##  REASON=<text>  why claims go clean - recorded with who and when
	@$(MAKE) --no-print-directory _switch AXIS=claims STATE=clean MSG="claims clean"
port-integrated: ## [project] PORT INTEGRATED - make done rolls the map-rolling tests, the reference map and the floors, and make land the landing cohort, as before feature 444 amendment 8; thrown when the last stage is Rust (FR-023)   REASON="..."
##  REASON=<text>  why the port goes integrated - recorded with who and when
	@$(MAKE) --no-print-directory _switch AXIS=port STATE=integrated MSG="port integrated"
port-rust-only: ## [project] PORT RUST-ONLY - the default while any stage is Python: no landing waits on the Python stages after the Rust front, make done rolls no map, make land lands on the Rust stage gate alone (feature 444 FR-023)   REASON="..."
##  REASON=<text>  why the port goes rust-only - recorded with who and when
	@$(MAKE) --no-print-directory _switch AXIS=port STATE=rust-only MSG="port rust-only"
# PROCESS: RESEARCH_WAITS_ON_SWITCH.thrown_with_reason
research-deferred: ## [project] RESEARCH DEFERRED - no research-pass dispatch and no make page-session starts unasked (RESEARCH_OK="<reason>" escapes, recorded); no task whose own work is an internet search for new sources is handed out, one filed later neither, and a search at work ends its page and hands in; work on the record goes on, make page-session WORK=documentation (S1565); a physical task's boxes may be answered `deferred: UNRESEARCHED`; a port stage's end lists its backlog, unsearched (feature 451 T244)   REASON="<the GM's words>"
##  REASON=<text>  why research is deferred - recorded with who and when
	@$(MAKE) --no-print-directory _switch AXIS=research STATE=deferred MSG="research deferred"
research-open:  ## [project] RESEARCH OPEN - the shipped rules: a search pass runs when a decision needs it, and each port stage's end searches the backlog it touched (feature 451 T244)   REASON="..."
##  REASON=<text>  why research reopens - recorded with who and when
	@$(MAKE) --no-print-directory _switch AXIS=research STATE=open MSG="research open"
# THE KNOBS OF THE THREE BRANCHES ARE AXES OF THE SAME FILE (feature 461 T130, plan D19; FR-012, US7: "each of the knobs is one
# recorded setting with its reason, changed in one place"): read from the COORDINATOR'S TREE'S docs/settings/switches.json by every tree
# (rust/guard/shared/lane_facts/src/knobs.rs, the one reader), never from the environment - a variable on one make line reached one process.
# A READ RUNS UNBUILT (495 T35, `UNBUILT` below): a pool tree on staging ahead of develop in a tool source matches no kept build, so its
# first make tiers built l7r-gate - 87 such builds, 18,653 s, on 2026-12-18 and 19 (the tool-build lines of l7r-events/). A set judges.
# PROCESS: SETTING_CHANGED_WITHOUT_TASK.set_without_a_task
tiers:          ## [project] the knobs of the three branches (feature 461 T130, FR-012): hand-in-base (clone, origin, staged), start-base (origin, develop), check-tier-checks, check-tier-wait-s, land-tier-wait-s, review-tier, builders (the builder count, 461 T161; make builders-set), builder-reuse (fresh, warm: a builder kept warm across tasks, 462 T588) and slot-wait-report-only (off, on: the sampler's build-slot waits only reported, stepping no builder down, 470 T106), host-io-report-only (off, on: the sampler's host io full avg300 only reported, stepping no builder down, 470 T119), step-up-builders (the most builders one step up of the sampler adds, 0 for all the way, 501 T67), each with its value, reason, who and when, what it takes, what it sets and its place - a sheet of its own, the general sheet (docs/settings/sheets/) or never moved and why (529 T09) -, read from the coordinator's tree's docs/settings/switches.json by every tree of the repository; with SET= one knob is set in the coordinator's tree (refused in a pool tree or the lane's), a knob line written on the lane's log and the file committed and, at hand-in-base staged, filed onto staging (527 T31) - an unknown knob or value refused with the list; make tiers-staged and make tiers-origin set both bases together   [SET=<knob>=<value> REASON="<why>"]
##  SET=<knob>=<value>  the knob to set - make tiers lists each with what it takes
##  REASON=<text>       why - recorded with who and when
	@gate="$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh"; \
	  if [ -z "$$SET" ]; then $(UNBUILT) "$$gate" lane tiers; exit $$?; fi; \
	  "$$gate" lane tiers set "$$SET" --why "$$REASON"; rc=$$?; [ $$rc != 2 ] || exit 2; \
	  MSG="chore: tiers $$SET - $$REASON" "$$gate" lane setting-filed || exit 1; \
	  exit $$rc
# THE SWITCH (464 T05, 461 plan D24): both bases at once, one commit of the switch record each way.
tiers-staged:   ## [project] THE SWITCH TO THE TIERS - hand-in-base staged, then start-base develop, one commit of the switch record (feature 464 T05, 461 plan D24); refused, nothing written, naming every ground that does not stand with its fix: staging and develop exist and hold origin/main as last fetched (make tiers-init), the correctness tier's tree in the pool, and both runners able to start (the lane's tree in the pool with its launcher, no make lane-hold standing); a knob already at its value left as it is, both already refused   REASON="<why>"
##  REASON=<text>  why the switch - recorded with who and when on each knob it sets
	@$(MAKE) --no-print-directory _tiers-switch WAY=staged
tiers-origin:   ## [project] THE SWITCH BACK - start-base origin, then hand-in-base origin, one commit of the switch record; refuses nothing of the branches or the runners: the lane at origin batches every hand-in still waiting, a staged one among them, the correctness tier takes main into staging and moves develop until all three hold the same, and new handouts start at origin/main (feature 464 T05, 461 plan D24)   REASON="<why>"
##  REASON=<text>  why the switch back - recorded with who and when on each knob it sets
	@$(MAKE) --no-print-directory _tiers-switch WAY=origin
# PROCESS: MEASURED_MAX_BUILDERS.count_recorded
# PROCESS: MEASURED_MAX_BUILDERS.raised_quickly
builders-set:   ## [project] THE BUILDER COUNT, one recorded setting (feature 461 T161): the builders at once - the count make builder-next and the pool-idle Stop guard keep filled and, plus the tiers' knob tree-spare (default 3, 499 T89), the pool's cap and the trees the cache sweep keeps warm - set as the tiers' knob builders (default 4) in the coordinator's tree's docs/settings/switches.json and committed there, as make tiers SET= sets any knob; every tree of the repository and every hook read it at once, no restart; no environment variable is over it (511 T23); the repository's sampler steps the count kept filled below it while another container is busy (461 T231, make sampler shows it)   N=<count> REASON="<why>"
##  N=<count>      the builders at once, a whole number, at least 1
##  REASON=<text>  why - recorded with who and when
	@[ -n "$(N)" ] || { printf 'make builders-set: N=<count> is required - make builders-set N=<count> REASON="<why>" (make tiers shows the count now)\n' >&2; exit 2; }
	@$(MAKE) --no-print-directory tiers SET=builders=$(N) REASON="$$REASON"
_tiers-switch:
	@[ -n "$$REASON" ] || { printf '\n\033[1mREFUSED: a reason is required\033[0m - a reason someone will READ is a decision you have to defend.\n  make tiers-$(WAY) REASON="..."\n\n'; exit 1; }
	@gate="$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh"; \
	  "$$gate" lane tiers $(WAY) --why "$$REASON"; rc=$$?; [ $$rc != 2 ] || exit 2; \
	  MSG="chore: tiers $(WAY) - $$REASON" "$$gate" lane setting-filed || exit 1; \
	  exit $$rc
# `lane setting-filed` commits the record alone and files it onto staging, in this recipe and the two above: a hand `git commit` stood on no
# branch, and the next checkout of staging in the coordinator's tree dropped the setting with it (527 T31).
_switch:
	@[ -n "$$REASON" ] || { printf '\n\033[1mREFUSED: a reason is required\033[0m - a reason someone will READ is a decision you have to defend.\n  make <target> REASON="..."\n\n'; exit 1; }
	@$(SWITCH) set $(AXIS) $(STATE) --why "$$REASON"
	@MSG="chore: $$MSG - $$REASON" "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" lane setting-filed

# ---- expensive: they generate ----
# THE OWED LIST IS READ AGAIN AFTER THE REDRAW (449 T289, 2026-11-22): a compound not current has no legend now, so the list read before
# `make map` redrew it held none of the units its new elements owe; the snapshot took that list and dropped the genkan's glyph-check
# and size-audit and the round-trip's ten. Don't snapshot the first reading once a map was redrawn.
# PROCESS: REVIEW_ON_GREEN_GATE.verify_prepares
# THE REVIEW TREE (451 T164, 2026-11-22): the gate and the snapshot judged the coordinator's shared working tree, so three builders' half-done
# edits turned the 449 T312 bundle's gate red or "tree moved" four times and seven finished verdicts NOT-REVIEWABLE. Both build in a
# worktree at a temporary commit of the bundle's own files on HEAD (scripts/gates/review-tree.sh, which keeps the redraw rule above);
# each unit is judged by that gate's record, never the coordinator's tree's stamp.
verify:        ## [tests] THE PAIRED RUN: the gate and the review snapshot built together in the review tree, a worktree at a commit of the bundle's own files (feature 151; 451 T164)   T=<task(s)> [F=<feature>] [FILES="<paths no task's edit names>"] [REVIEW_TREE_OK="<why>"]
##  T=<task(s)>      the bundle whose work is reviewed: the files lines filed under its tasks name go into the review commit
##  F=<feature>      the tasks' feature (default: $SPECIFY_FEATURE)
##  FILES="<paths>"  the bundle's files no task's line names (a make target's write), taken in too
	@printf '\033[1mverify\033[0m: the gate and the independent review run TOGETHER - neither alone (GM 2026-08-29).\n'
	@if [ -z "$(T)" ]; then printf 'make verify: T= is required - the task(s) whose work is reviewed, so the review tree holds their files and no other builder'"'"'s (451 T164): make verify T=<task(s)> [F=<feature>] [FILES="<paths>"]\n' >&2; exit 2; fi
	@f="$(or $(F),$(SPECIFY_FEATURE))"; [ -n "$$f" ] || { printf 'make verify: F= is required (no SPECIFY_FEATURE exported): make verify F=<feature> T=$(T)\n' >&2; exit 2; }; \
	  REVIEW_TREE_OK="$(REVIEW_TREE_OK)" bash "$$(git rev-parse --show-toplevel)/scripts/gates/review-tree.sh" "$$f" "$(T)" $(FILES)

verify-wait:    ## [tests] wait for the gate `make verify` started, on ITS OWN log, and print its verdict - run it with run_in_background (exit 0 green, 1 red, 3 no log, 4 timed out, 5 the gate died)
	@bash "$$(git rev-parse --show-toplevel)/scripts/gates/verify_wait.sh"

# ONE RUST DRIVER FOR EVERY POOL MAP (feature 449 T221, rebuilt from F449/derivations/T219-pipeline.md): the walk's kind
# names the engine and the spec, the generation cache (rust/gate/crates/pool/src/cache.rs) serves the map or draws it. The two
# `--no-cache` stanzas this recipe had are its keep now: an entry drawn with the picture skipped serves only a run that skips it, and a
# modal or page asset is one of the reads every sheet reports (a miss among them), its change regenerating the sheets that read it.
map:            ## [maps] draw ONE pool map through the generation cache (Rust since 449 T221) - a hamlet, a generated compound or a hand sheet - and say CACHED, REGENERATED (with why) or FROZEN   MAP=pool/<tier>/<map> (or a file in it, or its name; --all: every live map)
##  MAP=<folder|spec>  the map: its folder pool/<tier>/<map>, any file in it (its .spec.json, .compound.json or .svg), or its bare name
	@if [ -n "$(GEN)" ]; then printf 'make map: GEN= went with the .gen.py files (feature 449 T221) - name the map: make map MAP=%s\n' "$$(dirname "$(GEN)")" >&2; exit 2; fi
	@if [ -z "$(MAP)" ]; then printf 'make map: MAP= is required - the map'\''s folder, a file in it, or its name, e.g. make map MAP=pool/magistracies/ubame-magistracy, make map MAP=pool/hamlets/sawada/sawada.spec.json, or make map MAP=--all for every live map\n' >&2; exit 2; fi
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" pool map "$(MAP)"
	@$(MAKE) --no-print-directory pool-index-if-stale
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure maps-moved $(if $(filter --all,$(MAP)),,--only "$(MAP)")

# THE ONE SELF-SCOPING COMMAND (GM 2026-08-23; rebuilt in Rust by feature 449 T252 on the GM's 2026-11-22 ruling): the
# scope is read from how the last run went (.git/maps-state.json), never chosen by the session - the tier table and why are
# rust/gate/crates/pool/src/maps.rs
maps:           ## [maps] draw and check the pool, picking its own scope from how the last run went: after a failure (or none) each tier's reference map alone, stopping at the first problem and widening once clean; after a pass every tier whole, every failure reported (449 T252)   [SCOPE=reference|all] [TIER=hamlets|mode-a]
##  SCOPE=reference|all  override the scope; by default it picks its own - the reference maps alone after a failed run, every tier whole after a clean one
##  TIER=<row>           one row of the tier table (hamlets, mode-a)
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" pool maps $(if $(SCOPE),--scope "$(SCOPE)",) $(if $(TIER),--tier "$(TIER)",)
	@$(MAKE) --no-print-directory pool-index-if-stale

maps-moved:     ## [maps] which live maps' drawings (the generation cache's artifacts) moved against HEAD's - the mirror's render-sync drawing, wherever HEAD's inputs for a map are the mirror's; else NOT COMPARED with why, never unchanged (feature 429; 449 T230)
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure maps-moved --root "$$(git rev-parse --show-toplevel)"

# PROCESS: UNLANDED_WORK_BACKED_UP.saved_without_landing
backup:         ## [project] save this tree's commits to backup/<its directory's name> on GitHub without landing them - no gate runs (the GM 2026-11-07: "stop landing things until we've gotten this time down")
	@"$$(git rev-parse --show-toplevel)/scripts/sync-with-main.sh" backup

# THE DRIVER, NO PYTHON BETWEEN (feature 444 T36; the GM 2026-11-07: "Why does `make hamlet` run Python at all?"): the Python
# `l7r-gate rust hamlet` only put the command together and its start was ~20 ms of a ~110 ms map (measured 2026-11-07).
# THROUGH THE LAUNCHER'S HAMLET ARM (470 T46): `cargo run --release` compiled rust/phases with no build slot and wrote no Phase line
# (470 T42's census), a second release build of the engine beside the arm's tool-profile one that `make map` already runs. The arm
# builds only where rust/phases or the workspace's files are newer than its binary, under a wide slot, booked `tool-build`, then execs it
HAMLET_RUN = "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" hamlet

seeds:          ## [maps] NO FIXED SEEDS: the known-failing pool (docs/settings/known-seeds.txt) rolled again - a seed that now rolls clean dropped - and N fresh seeds of each field form from a start the clock draws, a failing one added to the pool; refuses while any fails. make done runs it at rust-only (feature 444 T36; the GM 2026-11-07)   [N=200]
	@$(HAMLET_RUN) --seeds "$(CURDIR)/docs/settings/known-seeds.txt" $(or $(N),200)

cohort-seeds:   ## [maps] which seeds found which failure, the fewest first seeds that find them all, and the fresh-seed rate (feature 375, 386)
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" cohort seeds

cohort:         ## [maps] roll N cohort seeds through the Rust driver, one line a seed, each refusal or broken rule named, the time taken (feature 444 T42)   [N=48] [SEED=1] [FIELD=polder_grid|mulberry_dike_fishpond]
	@$(call TIMED,cohort,cohort,$(HAMLET_RUN) --cohort $(or $(SEED),1) $(or $(N),48) $(FIELD))

# THE LANDING COHORT HAS NO ROLLER WHILE THE PORT SWITCH STANDS AT rust-only (feature 449 T223): its recipe rolled the Python cohort and
# wrote the .git/l7r-records/cohort-log/ record `l7r-gate cohort check` reads, and went with the Python driver (feature 444 T39), leaving a .PHONY name
# with no rule - `make land` at `integrated` ran it, passed having rolled nothing, and landed. `make cohort` (the Rust driver) writes no
# such record, so it cannot stand in. Feature 444 FR-023 brings the landing cohort back when the switch is thrown to `integrated`; until a
# roller writes that record, the target refuses rather than pass. At rust-only nothing calls it: `make land` skips it, cohort-gate.sh notes it.
# PROCESS: NO_KNOWN_REGRESSION_LANDS.cohort_required
cohort-landing: ## [maps] the landing cohort a GATED landing owes at the port switch's `integrated` (feature 386, 444 FR-023): REFUSES - no roller writes its .git/l7r-records/cohort-log/ record since the Python driver was deleted (444 T39); at rust-only nothing owes it (449 T223)
	@printf 'cohort-landing: REFUSED - no landing cohort can be rolled. The Python driver that rolled it and wrote its .git/l7r-records/cohort-log/ record is deleted (feature 444 T39), and `make cohort` (the Rust driver) writes no record `l7r-gate cohort check` reads.\nThe port switch stands at %s. At rust-only no landing owes the cohort (444 FR-023) and nothing runs this; at integrated a landing owes it, so a roller writing that record is owed before one can land (or the switch goes back to rust-only: make switches).\n' "$$("$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" cohort port)" >&2; exit 2

hamlet:         ## [maps] roll one pool hamlet with the Rust driver (feature 444 T42): its map and record written beside the spec, the wall time printed   SPEC=pool/hamlets/<name>/<name>.spec.json
	@if [ -z "$(SPEC)" ]; then printf 'make hamlet: SPEC=pool/hamlets/<name>/<name>.spec.json is required\n' >&2; exit 2; fi
	@$(HAMLET_RUN) "$(abspath $(SPEC))"

placement-stages: ## [maps] the stage-by-stage walk-through page - FROZEN (feature 444 amendment 11): generated from the deleted Python engine, kept as the Rust port's reference until a page from the Rust driver replaces it
	@printf 'placement-stages: FROZEN - docs/generated/placement-stages-frozen/hamlet-placement.html was generated on 2026-10-31 from main'\''s Python hamlet engine, since deleted, and is kept as the temporary reference the Rust port is judged against (feature 444 amendment 11, FR-024 part 1); nothing regenerates it until a page from the Rust driver replaces it\n'

pool-index:     ## [maps] write the pool index, pool/index.html: every map of both trees, grouped by tree and tier, from the Rust pool walk (449 T220); rewritten only when it differs, and a folder the walk cannot classify named
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" pool index

# THE WALK IS THE STALENESS CHECK (feature 449 T220): the index is composed from one listing of each pool directory and written only when
# it differs from the page on disk, so this is the same command as pool-index, quiet; the name stays because sync-with-main.sh calls it.
# It runs the gate binary there is, stale or not (L7R_GATE_STALE_OK): the edit hook's sync-in runs it, and a merge that moved a gate source
# would otherwise rebuild l7r-gate there (tens of seconds) for an index; 0.02 s with the binary built (measured 2026-11-19). A stale
# binary older than the `pool` verb fails, and only then is the gate built.
pool-index-if-stale: ## [maps] {internal} the pool index, written only when it differs (sync-in calls it)
	@g="$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh"; L7R_GATE_STALE_OK=1 "$$g" pool index >/dev/null 2>&1 || "$$g" pool index >/dev/null

compound:       ## [maps] compose a Mode A compound sheet from its feet-based program, drawn whole by the compound generator (Rust since 449 T152, `l7r-mode-a`) - a starting point the GM then refines by hand   SPEC=<map>.compound.json
##  SPEC=<map>.compound.json  the program; the sheet, its picture and its page are written beside it as <map>.svg, .png, .html
	@if [ -z "$(SPEC)" ]; then printf 'make compound: SPEC=<map>.compound.json is required - e.g. make compound SPEC=pool/magistracies/county-magistracy-example/county-magistracy-example.compound.json\n' >&2; exit 2; fi
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" mode-a compound "$(SPEC)"

# MAIN'S RENDERS, THE RUST ONLY (feature 449 T222): every live map drawn or served through the generation cache, then the pool index, then
# the record's site built when its stamp differs from its inputs - the three duties render_cache.py held, its log's three lines. A map that
# fails stops neither later step (the driver draws every other map first; the index and the site do not depend on one map), and the
# recipe exits 1 at the end, so the runner's status file says FAILED. `guard` keeps it out of main's tree but under DIAGRAM_ALLOW_MAIN=1,
# which sync-with-main.sh sets under the sync lock. It renders the tree it runs in: render_cache's ARGS (--skill-dir/--main-repo) are taken
# only where they name that tree - a tree's sync-with-main.sh not yet merged past T222 still passes main's own path - and refused otherwise.
# PROCESS: MAP_CHECKS_WAIT_ON_SWITCH.map_paths_skipped
# PROCESS: FAILED_MAP_STOPS_NO_OTHER.later_steps_run, FAILED_MAP_STOPS_NO_OTHER.failure_kept
# PROCESS: RENDERS_DERIVED_NOT_TRACKED.redrawn_on_need
render-sync: guard ## [maps] {internal} regenerate MAIN's renders (called by sync-with-main.sh; not for hand use): every live map, the pool index, the record site
	@here="$$(cd "$$(git rev-parse --show-toplevel)" && pwd -P)"; set -- $(ARGS); while [ $$# -gt 0 ]; do \
	  case "$$1" in --skill-dir|--main-repo) [ "$$(cd "$${2:-/nonexistent}" 2>/dev/null && pwd -P)" = "$$here" ] || { printf 'render-sync: ARGS names %s %s, not this tree - it renders the tree it runs in (feature 449 T222): cd there and run it with no ARGS\n' "$$1" "$${2:-<nothing>}" >&2; exit 2; }; shift 2 ;; \
	  *) printf 'render-sync: ARGS holds %s, which it does not take - it renders the tree it runs in (feature 449 T222): cd there and run it with no ARGS\n' "$$1" >&2; exit 2 ;; esac; done
	@g="$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh"; root="$$(git rev-parse --show-toplevel)"; failed=""; \
	"$$g" switches map-skip "render-sync's maps (pool map --all)" || "$$g" pool map --all || failed="$$failed a map (above)"; \
	"$$g" pool index || failed="$$failed the pool index"; \
	if site=$$("$$g" record site-stale --root "$$root"); then printf "render-sync: the record's site %s (research/site/index.html)\n" "$$site"; else failed="$$failed the record's site"; fi; \
	[ -z "$$failed" ] || { printf 'render-sync: FAILED -%s; every other step ran\n' "$$failed" >&2; exit 1; }

# ---- cheap: they read a recorded artifact ----

pack-audit:     ## [diagnostics] empty space and geometry in a HAND-DRAWN Mode A compound SVG (Rust since 449 T175, `l7r-mode-a`)   ARGS=<in.svg>
##  ARGS=<in.svg>  the Mode A compound SVG to measure
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" mode-a pack-audit $(ARGS)

sheet-render:   ## [maps] render a hand-drawn Mode A sheet with its captions placed by the ONE placer (feature 286; Rust since 449 T152, `l7r-mode-a`)   SHEET=<svg> OUT=<png>
##  SHEET=<svg>         the hand-drawn sheet (its drawing and its captions' declarations)
##  OUT=<png>           the picture to write
	@if [ -z "$(SHEET)" ] || [ -z "$(OUT)" ]; then printf 'make sheet-render: SHEET=<svg> and OUT=<png> are required - e.g. make sheet-render SHEET=pool/<tier>/<map>/<map>.svg OUT=/tmp/<map>.png\n' >&2; exit 2; fi
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" mode-a sheet-render "$(SHEET)" "$(OUT)"

page-lit:       ## [diagnostics] light ONE class on a map's page and report which classes' pixels change   MAP=<page.html> CLASS="<key>" [VECTOR=1] [OUT=lit.png]
##  the reviewer's page measurement (feature 231): raster mode at the opening view, VECTOR=1 past the switch (Rust since 449 T150, `l7r-mode-a`, the browser `l7r-browser lit`)
	@if [ -z "$(MAP)" ] || [ -z "$$CLASS" ]; then printf 'make page-lit: MAP=<page.html> CLASS="<class key>" are required - e.g. make page-lit MAP=pool/hamlets/kuwabata/kuwabata.html CLASS="mulberry dike"\n' >&2; exit 2; fi
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" mode-a page-lit "$(MAP)" "$$CLASS" $(if $(VECTOR),--vector,) $(if $(OUT),--out "$(OUT)",)

picture-diff:   ## [diagnostics] two renders compared: the differing share, the max delta, the bbox, and whose ink   A=<png|svg> B=<png|svg> [PAGE=<the new .html>]
##  the reviewer's picture measurement (feature 231); an SVG argument is rendered by the engine's own rasterizer,
##  and PAGE names the rendered page whose own id map says which class each differing pixel lies on (Rust since 449 T150, `l7r-mode-a`)
	@if [ -z "$(A)" ] || [ -z "$(B)" ]; then printf 'make picture-diff: A=<render> B=<render> are required - e.g. make picture-diff A=main.png B=pool/hamlets/kuwabata/kuwabata.svg PAGE=pool/hamlets/kuwabata/kuwabata.html\n' >&2; exit 2; fi
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" mode-a picture-diff "$(A)" "$(B)" $(if $(PAGE),--page "$(PAGE)",) $(if $(SVG),--svg "$(SVG)",)

notes-census:   ## [diagnostics] refresh the derived counts inside each map's notes census block (Rust since 449 T170, `l7r-mode-a`)   M="pool/hamlets/*/*.json"
##  M=<glob>  which manifests to refresh (default: every manifest in both pool trees)
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" mode-a notes-census $(or $(wildcard $(M)),$(wildcard pool/*/*/*.json) $(wildcard legacy-hand-authored-pool/*/*/*.json))

building-programs: ## [docs] render each declared Mode A type's required-items table into docs/guidance/maps/building-programs.md from l7r/diagram/buildings/types.json (feature 254; Rust since 449 T168, `l7r-mode-a`)   CHECK=1: exit 1 if stale
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" mode-a building-programs $(if $(CHECK),--check,)

glossary:       ## [docs] assemble interactive/assets/glossary.json from its per-term files, then write research/assets/glossary.js from it - the ONE glossary the map's modals and the record's pages share (features 209, 259)   CHECK=1: exit 1 if either is stale   SPLIT=1: the one-time split into per-term files
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record $(if $(CHECK),check glossary,glossary $(if $(SPLIT),--split,))

footnote-census: ## [docs] count the record's footnotes by kind - cited, grounds, ABSENT, settled. The ABSENT column is the backlog and the only one anybody has to act on (feature 235)
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record footnote-census

citations:      ## [docs] the same as `make record` (feature 301: the record's site carries the notes; kept as a name)   CHECK=1: as `make record CHECK=1`
	@$(MAKE) --no-print-directory record $(if $(CHECK),CHECK=1,)

record:         ## [docs] build the record's site, research/site/, from its questions (features 258, 301, 303) - a page per question, a page per section of each half and per tag, the whole record on one page   CHECK=1: build in memory and exit 1 on any refusal, writing nothing
	@$(call TIMED,record,$(if $(CHECK),check,site),"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record $(if $(CHECK),check record,site))
	$(if $(CHECK),,@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record sources mark-filled)

money-conversions: ## [docs] copy gm-assistant's money conversion table into research/assets/money-conversions.json, which the record's build converts each marked amount of money from (feature 413)   CHECK=1: write nothing, exit 1 while the copy is stale
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record money-conversions $(if $(CHECK),--check,)

money-candidates: ## [docs] every amount of money in the record not yet marked for the conversion tooltip, those within 25 years of a built era first; each is marked or passed over with its reason in $$(scripts/gates/l7r-gate.sh find F413/backfill.md) (feature 413)   CHECK=1: exit 1 while one is neither
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record money-candidates $(if $(CHECK),--check,) $(if $(ALL),--all,) $(if $(Q),--stem "$$Q",) $(if $(CONTEXT),--context,)

source-tags-contract: ## [docs] derive research/source-tags.json's values and explanations into docs/guidance/research/source-tags.md, which the source-applicability agent's bundle carries (feature 305) - run after editing the vocabulary; a test fails while the block is stale   CHECK=1: write nothing, exit 1 while stale
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record source-tags-contract $(if $(CHECK),--check,)

fragment-move:  ## [docs] rename or renumber a question - every file of its stem - and rewrite every pointer to it - the record's own links, about: markers, confusables, the Entry: lines, the code and docs (features 301, 303)   FROM=research/questions/NNNN-<slug>.html TO=research/questions/NNNN-<new slug>.html
	@test -n "$(FROM)" -a -n "$(TO)" || { echo "make fragment-move FROM=research/questions/NNNN-<slug>.html TO=research/questions/NNNN-<new slug>.html" >&2; exit 2; }
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record fragment-move "$(FROM)" "$(TO)" --root "$$(git rev-parse --show-toplevel)"

# The suites fan out in parallel. A suite that turns out to race is serialized, never retried: a retry hides the race.
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.own_hook_at_tier
hooks-changed:  ## [tests] the correctness tier's hook suites (461 T182; the GM 2026-11-29: "if we do change a hook, then we should rerun the tests for that specific hook ... we certainly don't need to run all 72 every time"): make hooks-test HOOKS_OWN=develop, only the suites whose hook's own sources (its module, script, suite and fixtures) changed since develop, without the guard-messages step (462 T603); every suite and the guard-messages step run in the full make hooks-test, at make done and the develop-to-main promotion
hooks-changed: HOOKS_OWN = develop
hooks-changed: hooks-test

# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.suite_on_no_roster_refused
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.affected_alone
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.read_when_green
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.suites_in_parallel
# PROCESS: GUARD_MESSAGE_TERSE.budget_by_kind
# PROCESS: CONTAINER_MISSING_PROGRAM_SUDO.self_test
# PROCESS: PUSH_NEEDS_GREEN_GATE.stamped_on_green
hooks-test:    ## [tests] run every tests/hooks/test-*-hooks.sh, and prove each guard still has a companion; HOOKS_OWN=<rev> runs only the suites whose hook's own sources changed since its merge base with HEAD (l7r-guard deps --own, 461 T182), and each suite HOOKS_NAMED names besides (499 T04), writing the hooks stamp only where every suite is green or unchanged at its key and the messages check green (464 T65); SUITE=<guard> runs that one guard's suite, every shard, stamped at its key, and nothing else (477 T182)   [HOOKS_ALL=1] [HOOKS_OWN=<rev> [HOOKS_NAMED=<guard>,...]] [SUITE=<guard>]
	@root=$$(git rev-parse --show-toplevel); gitdir=$$(git rev-parse --path-format=absolute --git-common-dir); fail=""; n=0; skipped=0; unpicked=0; across=0; \
	: "SUITE=<guard> RUNS THAT ONE GUARD'S SUITE (477 T182): hooks-test took no SUITE=, so 484 T28's builder, briefed to run one suite with it, got '0 guard suites green, 74 unchanged' and nothing run; it runs as make guard-messages SUITE= runs it (hookrun.sh --suite: every shard, even at a stamped key, stamped green), its wordings left to that target"; \
	if [ -n "$(SUITE)" ]; then export L7R_SUITE_BUILD="$${L7R_SUITE_BUILD:-kept}"; st=$$("$$root/scripts/hooks/l7r-guard.sh" messages store "$$root") && [ -n "$$st" ] || { echo "hooks-test: no store of rendered messages (l7r-guard messages store $$root said nothing)" >&2; exit 1; }; \
	  exec "$$root/tests/hooks/hookrun.sh" --suite "$$gitdir" "$$st" "$(SUITE)" hooks-test; fi; \
	work=$$(mktemp -d); trap 'rm -rf "$$work"' EXIT; \
	: "THE STAMP NAMES WHAT THE SUITES RAN OVER (524 T92): the hook paths' key is taken here, before any suite is keyed, picked or skipped, and the stamp at the end is written only where the tree still has it; hashed at the end alone, a guard edited after its suite ran was stamped green and pushed untested. HOOKS_HELD has hookrun.sh ask the same of each suite's own key"; \
	ranat=$$("$$root/scripts/gates/l7r-gate.sh" stamp --key hooks); export HOOKS_HELD=1; moved="a hook path changed while the suites ran, so they vouch for neither content - run make hooks-test again and edit none till it ends"; \
	roster=$$(for h in $$root/scripts/hooks/*-hooks.sh $$root/scripts/gates/review-gate.sh $$root/scripts/gates/entry-gate.sh $$root/scripts/gates/claims-gate.sh $$root/scripts/gates/cohort-gate.sh $$root/scripts/gates/plan-gate.sh $$root/scripts/gates/static-run.sh $$root/scripts/gates/review-tree.sh $$root/scripts/gates/l7r-gate.sh $$root/scripts/sync-with-main.sh $$root/scripts/land-tooling.sh $$root/scripts/state-sync.sh $$root/scripts/container/setup-dev-env.sh $$root/scripts/git-hooks/pre-commit $$root/scripts/pages/page-session.sh $$root/scripts/hooks/l7r-guard.sh $$root/tests/hooks/parts.sh $$(for s in layout-world verify-wait-layout makefile-layout check-tool-signals one-build guard-log; do [ -f $$root/tests/hooks/test-$$s.sh ] && echo $$root/tests/hooks/$$s.sh; done) $$(find $$root/tests/hooks -maxdepth 1 -lname guard-shim.sh | sort); do basename $$h; done | sort -u); \
	: "A NAME ON THE ROSTER RUNS ITS SUITE, test-<name>: layout-world is the helper of test-layout-world.sh, the guards in the new layout's trees (463 T113); verify-wait-layout is no file, only the name that runs test-verify-wait-layout.sh (463 T074), which no roster named (463 T114); makefile-layout is no file either, the name that runs test-makefile-layout.sh, the guard and builder-done recipes in the new layout (476 T54); check-tool-signals runs test-check-tool-signals.sh, the suite of the gate check this recipe asks below (496 T31); one-build runs test-one-build.sh, the list of the places that may compile a tool; guard-log runs test-guard-log.sh, the log entry of every guard. Each is named where its suite stands: test-parts.3.sh runs this recipe in a tree of stubs that holds neither"; \
	: "A SUITE'S STAMP IS A SET OF KEYS (feature 451 T304): one key a suite in the common git directory let each tree's green run replace the key another tree's content went green at, so trees run in turn reran each other's suites; its stamp is one line a kept key, newest first (hookrun.sh, HOOKS_STAMP_KEEP), a fresh trace names the key it was kept at, and a suite is skipped at any kept key with its rendering"; \
	: "THE GUARD BUILT FIRST, OR NOTHING RUNS (feature 451 T449): with no fresh guard binary every fixture that execs it failed for a cause no suite named (2026-11-27: test-parts.3.sh 14 FAIL, an exec of an empty path; test-context-cap-hooks.sh on the old rules), so the run stops on the build log's first error; this first call builds outside any hook, so it takes 600 s, not a hook's 45 s, and a loaded machine does not cut it"; \
	: "A TREE THAT RUNS DEVELOP'S KEPT TOOLS STAMPS NOTHING WHERE ITS OWN SOURCES DIFFER: the launchers make this file (tools_which, scripts/hooks/lib/tool-source.sh), and hookrun.sh and the hooks stamp below read it"; \
	export L7R_SUITE_OTHER="$$work/other-build"; \
	gfresh=$$(L7R_GUARD_RUN=$$$$ L7R_GUARD_BUILD_SECS=600 L7R_GUARD_PRINT_FRESH=1 "$$root/scripts/hooks/l7r-guard.sh" 2> "$$work/guard-fresh" </dev/null) || { echo "hooks-test: the guard does not build - $$(head -1 "$$work/guard-fresh")" >&2; exit 1; }; \
	: "ONLY THE CHANGED HOOKS' SUITES WITH HOOKS_OWN (feature 461 T182): the freshness key holds a suite to the guard and gate binaries' whole sources, so a promotion re-ran 34 to 136 suites (2026-11-29, the Phase lines under make=check-tier); here a suite runs where its hook's own sources changed since the merge base, the rest held at their last renderings"; \
	if [ -n "$(HOOKS_OWN)" ]; then mb=$$(git merge-base "$(HOOKS_OWN)" HEAD) || { echo "hooks-test: HOOKS_OWN=$(HOOKS_OWN) has no merge base with HEAD - name a commit or branch of this repository (the correctness tier's is develop)" >&2; exit 1; }; \
	  git diff --name-only --no-renames "$$mb" > "$$work/changed" && picked=" $$("$$root/scripts/hooks/l7r-guard.sh" deps --own "$$work/changed" $$roster | tr '\n' ' ')" || { echo "hooks-test: l7r-guard deps --own failed" >&2; exit 1; }; fi; \
	: "A SUITE NAMED RUNS WHETHER OR NOT ITS HOOK CHANGED (499 T04): HOOKS_NAMED=<guard>[,<guard>...] adds each to the HOOKS_OWN pick - the correctness tier's prefix runs name the suites its snapshot was red in, since check-3378 (2026-12-20) ran sync-with-main.sh's suite only where 496 T20 changed that script, blind to the stale list an earlier close-out had written, and ejected T20"; \
	[ -z "$(HOOKS_NAMED)" ] || picked="$$picked $$(printf '%s' "$(HOOKS_NAMED)" | tr ',' ' ') "; \
	: "A REACH KEEP RUNS ONLY THE SUITES ITS FIX-UP'S PATHS SELECT (468 T203; the GM 2026-12-05: \"I feel like the rerun gate should be partial\"): the lane tells a fix-up's attempt hooks:reach, and the suites deps --own names over its commit's files - the hooks-changed reading - run, the rest stand on the red attempt's mark; a commit or a selection that does not read is '!', and every suite runs"; \
	reached=; case "$${L7R_KEPT_ACROSS:-}" in *"hooks:reach"*) git diff-tree -r --root --no-commit-id --name-only --no-renames "$${L7R_KEPT_ACROSS%% *}" > "$$work/reached" 2>/dev/null && reached=" $$("$$root/scripts/hooks/l7r-guard.sh" deps --own "$$work/reached" $$roster | tr '\n' ' ') " || reached='!' ;; esac; \
	traced=$$(if [ -z "$(HOOKS_ALL)" ]; then "$$root/scripts/hooks/l7r-guard.sh" trace fresh "$$gitdir" "$$root" $$roster 2>/dev/null; fi); \
	: "A HELD SUITE'S RENDERING TAKEN WHEN ITS SKIP IS DECIDED (repair r599, batch lane-567): read from the shared directory after the fan-out, minutes on, it was gone where another tree's green run of that suite had meanwhile removed the oldest past the bound (hookrun.sh, stamp_keep), and messages gather failed the run (shell-check-hooks, source-block-hooks, lane-567-2); each rendering at the key is copied into this run's own directory here, the suite held only where one copy landed, and gather reads those copies"; \
	mkdir -p "$$work/rendered"; kept_at() { [ -n "$$1" ] || return 1; k=1; for f in "$$gitdir/hooks-test/rendered/$$b@$$1.jsonl" "$$gitdir/hooks-test/rendered/$$b".[0-9]*"@$$1.jsonl"; do [ -f "$$f" ] && cp "$$f" "$$work/rendered/" 2>/dev/null && k=0; done; return $$k; }; \
	: "A TIER RUN SKIPS ONLY ON ITS OWN GREEN (477 T84): from check-1595 the tier held test-l7r-guard.sh green on a key a pool tree had stamped, red at every tier run of it since check-1591 (477 T73); with HOOKS_OWN a suite the run picks (its hook changed) is skipped only at a key a HOOKS_OWN run stamped (hookrun.sh, <guard>.tier, written where HOOKS_TIER is 1); a suite it does not pick is never run here, so it is held on any stamp as before, or the tier would never write the hooks stamp (464 T65); every other run counts any stamp"; \
	: "A SUITE NAMED STANDS ON NO STAMP (501 T60): a prefix run names the suites its snapshot was red in to ask whether they are red there now, and a stamp is keyed by the tree alone, never by the host state a suite may read (the stall watchdog's read of /proc, 2026-12-21)"; \
	tier_at() { case ",$(HOOKS_NAMED)," in *",$$b,"*) return 1 ;; esac; [ -z "$(HOOKS_OWN)" ] || case "$$picked " in *" $$b "*) awk -v k="$$1" '$$1 == k { f = 1 } END { exit !f }' "$$stf.tier" 2>/dev/null ;; esac; }; export HOOKS_TIER="$(if $(HOOKS_OWN),1)"; \
	export HOOKS_SHIM="$$("$$root/scripts/hooks/l7r-guard.sh" trace shim "$$gitdir" 2>/dev/null)" HOOKS_ROOT="$$root"; \
	: "THE LAUNCHERS' BINARIES BUILT AND CHECKED ONCE A RUN (feature 449 T205): each call of l7r-gate.sh or l7r-guard.sh walked its Rust sources to see whether to build, about 1,400 and 2,000 paths, and under the read recorder each path was a line of the suite's log - sync-with-main's run wrote 1,260,877 lines; with the fresh binaries named here a call skips the walk and hookrun.sh records the sources once a suite (an empty gate name, where its build failed, leaves every call to walk as before; the guard's is never empty here, the run having stopped above, 451 T449)"; \
	: "ITS l7r-gate ANSWERS EVERY VERB OF THE RUN (499 T38): L7R_GATE_FRESH_ALL tells the launcher the fresh l7r-gate is the run's, so an area's verb runs it, never a program of its own"; \
	export L7R_GATE_FRESH="$$(L7R_GATE_PRINT_FRESH=1 "$$root/scripts/gates/l7r-gate.sh" 2>/dev/null </dev/null)" L7R_GUARD_FRESH="$$gfresh" L7R_GATE_FRESH_ALL=1 L7R_SUITE_BUILD=own; \
	: "THIS TREE'S STORE OF RENDERED MESSAGES (feature 451 T281), under its own git directory: a green job writes it (hookrun.sh), the check below reads it"; \
	HOOKS_MESSAGES="$$("$$root/scripts/hooks/l7r-guard.sh" messages store "$$root")"; export HOOKS_MESSAGES; [ -n "$$HOOKS_MESSAGES" ] || { echo "hooks-test: no store of rendered messages (l7r-guard messages store $$root said nothing)" >&2; exit 1; }; \
	: "A SPLIT SUITE'S SHARDS ARE KEYED TOO (feature 451 T20, plan D17): deps seeds a guard's key from test-<name>.sh, which a split suite no longer has, so each shard is keyed as a name of its own and the suite's sha is its guard's key and its shards' keys hashed together - an edited shard reruns the suite"; \
	shards=$$(for f in "$$root"/tests/hooks/test-*.[0-9]*.sh; do [ -f "$$f" ] && basename "$$f"; done); \
	keys=$$("$$root/scripts/hooks/l7r-guard.sh" deps --keys $$roster $$shards); \
	owned=$$(for b in $$roster; do t=test-$${b%.py}; case $$t in *.sh) ;; *) t=$$t.sh ;; esac; printf '%s ' "$$t"; done); \
	pairs=$$("$$root/tests/hooks/hookrun.sh" --jobs "$$root/tests/hooks" $$owned); \
	for h in $$root/scripts/hooks/*-hooks.sh $$root/scripts/gates/review-gate.sh $$root/scripts/gates/entry-gate.sh $$root/scripts/gates/claims-gate.sh $$root/scripts/gates/cohort-gate.sh $$root/scripts/gates/plan-gate.sh $$root/scripts/gates/static-run.sh $$root/scripts/gates/review-tree.sh $$root/scripts/gates/l7r-gate.sh $$root/scripts/sync-with-main.sh $$root/scripts/land-tooling.sh $$root/scripts/state-sync.sh $$root/scripts/container/setup-dev-env.sh $$root/scripts/git-hooks/pre-commit $$root/scripts/pages/page-session.sh $$root/scripts/hooks/l7r-guard.sh $$root/tests/hooks/parts.sh $$(for s in layout-world verify-wait-layout makefile-layout check-tool-signals one-build guard-log; do [ -f $$root/tests/hooks/test-$$s.sh ] && echo $$root/tests/hooks/$$s.sh; done) $$(find $$root/tests/hooks -maxdepth 1 -lname guard-shim.sh | sort); do \
	  : "A ROSTER PATH THE TREE LACKS IS NO GUARD (475 T03, repair r141): test-parts.3's fixture stubs no setup-dev-env or page-session, and each named roster addition turned it red as a guard without a test"; \
	  : "... BUT A NAME WITH A SUITE RUNS IT, FILE OR NONE (496 T31): passed over here, verify-wait-layout last ran on 2026-12-02 and makefile-layout never"; \
	  [ -e "$$h" ] || [ -f "$$root/tests/hooks/test-$$(basename "$$h")" ] || continue; \
	  b=$$(basename $$h); case $$b in test-*) continue ;; esac; case " $$seen " in *" $$b "*) continue ;; esac; seen="$$seen $$b"; \
	  t=test-$${b%.py}; case $$t in *.sh) ;; *) t=$$t.sh ;; esac; \
	  jobs=$$(printf '%s\n' "$$pairs" | awk -v t="$$t" '$$1 == t { $$1 = ""; print substr($$0, 2) }'); \
	  if [ "$$jobs" = "!" ]; then fail="$$fail $$b"; continue; fi; \
	  if [ -z "$$jobs" ]; then \
	    printf '\n\033[1mGUARD WITHOUT A TEST: %s has no tests/hooks/%s, nor its shards tests/hooks/%s.<k>.sh\033[0m\n' "$$b" "$$t" "$${t%.sh}"; \
	    printf 'A guard ships with its companion. Without one, nothing can tell whether it still\n'; \
	    printf 'fires - or whether it fires on correct work, which is the more expensive failure.\n\n'; \
	    fail="$$fail $$b"; continue; \
	  fi; \
	  : "A SUITE IS SKIPPED ONLY WITH ITS MESSAGES KEPT (feature 451 T170): the budget check reads each suite's last green renderings, so a suite with none reruns"; \
	  : "... AND KEPT AT THE KEY ITS STAMP HOLDS (feature 451 T281): the stamps are every worktree's, the store of renderings each tree's own (one store in the common git directory let a tree's run replace another's renderings, and judged a tree on a guard only another holds), so a skipped suite's renderings are the ones a green job left beside the stamp, named by its key (hookrun.sh), which messages gather copies into this tree's store after the fan-out"; \
	  stf="$$gitdir/hooks-test/$$b"; st=$$(printf '%s\n' "$$traced" | awk -v b="$$b" '$$1 == b { print $$2; exit }'); \
	  if [ -n "$$st" ] && kept_at "$$st" && tier_at "$$st" && { [ "$$jobs" = "$$t" ] || [ "$$(awk -v k="$$st" '$$1 == k { $$1 = ""; print substr($$0, 2); exit }' "$$stf" 2>/dev/null)" = "$$jobs" ]; }; then skipped=$$((skipped+1)); printf '%s %s\n' "$$b" "$$st" | tee -a "$$work/marks" >> "$$work/held"; continue; fi; \
	  sha=$$(printf '%s\n' "$$keys" | awk -v b="$$b" '$$1 == b { print $$2 }'); mkdir -p "$$gitdir/hooks-test"; \
	  [ -n "$$sha" ] || sha=unkeyed-$$RANDOM; \
	  if [ "$$jobs" != "$$t" ]; then sha=$$( { echo "$$sha"; for j in $$jobs; do printf '%s\n' "$$keys" | awk -v b="$$j" '$$1 == b { print $$2 }'; done; } | sha256sum | cut -c1-16); fi; \
	  if [ -z "$(HOOKS_ALL)" ] && kept_at "$$sha" && tier_at "$$sha" && awk -v k="$$sha" '$$1 == k { f = 1 } END { exit !f }' "$$stf" 2>/dev/null; then skipped=$$((skipped+1)); printf '%s %s\n' "$$b" "$$sha" | tee -a "$$work/marks" >> "$$work/held"; continue; fi; \
	  : "A SUITE PASSED STAYS PASSED ACROSS A LINT OR FORMAT FIX-UP (468 T24; the GM 2026-12-01: \"if all of our unit tests have passed, but there were linting errors, and then we fix the linting errors, then I don't think it's necessary to rerun the unit tests\"): a fix-up's attempt the lane tells to keep hooks (L7R_KEPT_ACROSS, its class table KEEPS) holds a suite green at its red attempt (hookrun.sh --across) at the key it was marked at, its rendering read for the messages check; the suite's own key is not kept for the fixed code, so its next run runs it (the full run stamps the area for its own attempt alone, below; repair r259, 526 T03); HOOKS_ALL stands on nothing"; \
	  if [ -z "$(HOOKS_ALL)" ] && [ -n "$${L7R_KEPT_ACROSS:-}" ] && ak=$$(HOOKS_REACHED="$$reached" "$$root/tests/hooks/hookrun.sh" --across "$$gitdir" "$$b") && kept_at "$${ak%% *}"; then across=$$((across+1)); set -- $$ak; printf 'hooks-test: %s kept across fix-up %s - green at attempt %s (key %s), not run again; no stamp kept for the fixed code, so the next landing gate runs it\n' "$$b" "$$2" "$$3" "$$1"; printf '%s %s\n' "$$b" "$$1" >> "$$work/held"; continue; fi; \
	  : "A HELD SUITE ASKED AT ITS KEY FIRST (464 T65 part 2): with HOOKS_OWN a suite whose hook did not change is not run, but one unchanged at its own key is counted as the full run counts it, so the run can tell whether every suite is green or unchanged - the one case it writes the hooks stamp"; \
	  if [ -n "$(HOOKS_OWN)" ]; then case "$$picked " in *" $$b "*) ;; *) unpicked=$$((unpicked+1)); printf '%s\n' "$$b" >> "$$work/held"; continue ;; esac; fi; \
	  printf '%s\n' "$$b" >> "$$work/held"; \
	  n=$$((n+1)); for j in $$jobs; do printf '%s %s %s\n' "$$b" "$$j" "$$sha" >> "$$work/todo"; done; \
	  [ "$$jobs" = "$$t" ] || printf '%s %s %s\n' "$$b" "$$sha" "$$jobs" >> "$$work/close"; \
	done; \
	"$$root/tests/hooks/hookrun.sh" --orphans "$$root/tests/hooks" $$owned || fail="$$fail suite-on-no-roster"; \
	: "THE LONGEST SUITES START FIRST (feature 449 T125): in roster order the run ended on idle-tests, 36 s started 19.6 s in; ordered by each suite's last seconds (hookrun.sh keeps them in .git/hooks-test/<suite>.s), a suite never timed first, the full run measured 52.4 s against 59.6 s (2026-11-12)"; \
	: "THE USER-LEVEL SELF-TEST RUNS BESIDE THE SUITES (feature 449 T122): run after the fan-out it added its 3.8 s to every full run alone, against a wall of about 35 s (2026-11-17); its pass, its failure and its stamp are read after the fan-out as before"; \
	: "EVERY SUITE'S WALL TIME BOUNDED (feature 469 T09): hookrun.sh bounds each suite at HOOKS_SUITE_TIMEOUT_S (test-sync-with-main.sh hung 77 minutes in a fixture's git push, 2026-12-01, and held the correctness tier and main); the user-level self-test, run here rather than by hookrun.sh, takes the same bound"; \
	uh="$$HOME/.claude/hooks/test-missing-program-hook.sh"; mph=""; \
	uk=$$(cat "$$uh" "$$HOME/.claude/hooks/missing-program-hook.sh" 2>/dev/null | sha256sum | cut -c1-16); \
	if [ -f "$$uh" ] && [ -z "$(HOOKS_ALL)" ] && [ "$$(cat "$$gitdir/hooks-test/missing-program-hook" 2>/dev/null)" = "$$uk" ]; then skipped=$$((skipped+1)); \
	elif [ -n "$(HOOKS_OWN)" ] && [ -f "$$uh" ]; then unpicked=$$((unpicked+1)); \
	elif [ -f "$$uh" ]; then bound=$$("$$root/tests/hooks/hookrun.sh" --bound); { timeout -k 5 "$$bound" bash "$$uh" > "$$work/missing-program-hook.log" 2>&1; e=$$?; [ "$$e" != 124 ] || printf '\nTIMEOUT: %s timed out after %s s (HOOKS_SUITE_TIMEOUT_S)\n  fix: rerun it alone (bash %s) and find the process that waits (ps -ef --forest)\n' "$$uh" "$$bound" "$$uh" >> "$$work/missing-program-hook.log"; echo $$e > "$$work/missing-program-hook.exit"; } < /dev/null & mph=$$!; fi; \
	if [ -s "$$work/todo" ]; then \
	  while read -r b t sha; do k=$${t%.sh}; k=$${k##*.}; case $$k in ''|*[!0-9]*) id=$$b ;; *) id=$$b.$$k ;; esac; printf '%s %s %s %s\n' "$$(cat "$$gitdir/hooks-test/$$id.s" 2>/dev/null || echo 9999)" "$$b" "$$t" "$$sha"; done < "$$work/todo" | sort -s -k1,1 -rn | cut -d' ' -f2- > "$$work/todo.sorted" && mv "$$work/todo.sorted" "$$work/todo"; \
	  mkdir -p "$$gitdir/hooks-test"; \
	  ns=$$(wc -l < "$$work/todo"); [ "$$ns" -gt $(HOOKS_JOBS) ] && ns=$(HOOKS_JOBS); pm=$$(( $(CPU_COUNT) / (ns > 0 ? ns : 1) )); \
	  [ "$$pm" -gt 8 ] && pm=8; [ "$$pm" -lt 1 ] && pm=1; export PARTS_MAX=$$pm; \
	  : "KILLED RUNNERS' LEFTOVERS SWEPT ONCE A RUN, BEFORE THE FAN-OUT (feature 451 T372): each job globbed the whole temp directory for them, 16.5 ms a suite under a /tmp of 5,443 entries, 4,051 suite runs on 2026-11-26; the jobs are told (--swept) and list nothing"; \
	  : "A FAILED SUITE'S WHOLE LOG OUTLIVES THE RUN (feature 451 T414): this work directory goes on exit, and with it the only copy of the red state-sync run's log of 2026-11-26, so hookrun.sh keeps each red job's log under the common git directory (l7r-hooks-failed/), its name in the FAIL line below and in the suite's event line; the sweep bounds them to HOOKS_FAILED_KEEP, once, before any job keeps one"; \
	  : "A SIGNAL ENDS THE RUN WITH ITS SUMMARY, NOT WITHOUT IT (501 T77): lane-648's attempt 1 (2026-12-22 05:23:29Z) lost this recipe's shell to another session's pkill -f, whose pattern matched this text, and make said only Terminated with five suites red. The shell takes the signal once the fan-out ends, prints every red suite below, names those left with no verdict, and is red"; \
	  trap 'signaled=1' TERM HUP INT; \
	  "$$root/tests/hooks/hookrun.sh" --sweep "$$gitdir"; xargs -P $(HOOKS_JOBS) -L1 -a "$$work/todo" "$$root/tests/hooks/hookrun.sh" --swept "$$work" "$$gitdir" || true; \
	  if [ -s "$$work/close" ]; then while read -r b sha js; do "$$root/tests/hooks/hookrun.sh" --close "$$work" "$$gitdir" "$$b" "$$sha" $$js; done < "$$work/close"; fi; \
	  : "EACH SUITE'S PHASE LINE, ONE CALL FOR ALL (feature 451 T153; the GM 2026-11-22: \"make the hook suites measure their time so they won't be missing\"): hookrun.sh leaves each job's span, and the one Phase writer writes them all in one process (one a suite cost 6.9 s for 57, 2026-11-20); they feed the task time breakdown (make task-time, 451 T243)"; \
	  spans=$$(for f in "$$work"/*.span; do [ -f "$$f" ] || continue; read -r a b c < "$$f"; id=$$(basename "$$f" .span); kl=$$(cat "$$work/$$id.kept" 2>/dev/null); printf 'suite:%s:%s:%s:%s%s ' "$$a" "$$b" "$$c" "$$id" "$${kl:+:$$kl}"; done); \
	  [ -z "$$spans" ] || "$$root/scripts/gates/l7r-gate.sh" measure event-log phase --root "$$root" --src hooks $$spans >/dev/null 2>&1 || true; \
	  for rc in "$$work"/*.rc; do \
	    [ -f "$$rc" ] || continue; \
	    b=$$(basename "$$rc" .rc); \
	    if [ "$$(cat "$$rc")" != ok ]; then \
	      kl=$$(cat "$$work/$$b.kept" 2>/dev/null); printf '\n\033[1mHOOK TESTS FAILED: %s%s\033[0m\n' "$$b" "$${kl:+ (whole log kept: $$gitdir/$$kl)}"; sed 's/^/  /' "$$work/$$b.log"; fail="$$fail $$b"; \
	    fi; \
	  done; \
	  if [ -n "$${signaled:-}" ]; then \
	    unrun=$$(while read -r b t sha; do k=$${t%.sh}; k=$${k##*.}; case $$k in ''|*[!0-9]*) id=$$b ;; *) id=$$b.$$k ;; esac; [ -f "$$work/$$id.rc" ] || printf ' %s' "$$id"; done < "$$work/todo"); \
	    [ -z "$$mph" ] || kill "$$mph" 2>/dev/null; \
	    printf '\nhooks-test was ended by a signal: every red suite so far is above; with no verdict:%s\n' "$${unrun:- none}"; \
	    printf '\n\033[1mhooks-test FAILED:%s\033[0m\n\n' "$$fail ended-by-signal"; exit 1; \
	  fi; \
	fi; \
	: "EVERY SUITE HELD AT A KEPT KEY IS MARKED GREEN AT THE LANE'S ATTEMPT (468 T24), as a suite run green marks itself (hookrun.sh), so a fix-up's attempt can stand on it; nothing outside a lane attempt"; \
	[ -z "$${L7R_LANE_ATTEMPT:-}" ] || [ ! -s "$$work/marks" ] || "$$root/tests/hooks/hookrun.sh" --mark "$$gitdir" < "$$work/marks"; \
	if [ -n "$$mph" ]; then wait "$$mph"; \
	  if [ "$$(cat "$$work/missing-program-hook.exit" 2>/dev/null)" = 0 ]; then n=$$((n+1)); printf '%s' "$$uk" > "$$gitdir/hooks-test/missing-program-hook"; \
	  else kl=$$("$$root/tests/hooks/hookrun.sh" --keep "$$gitdir" missing-program-hook "$$work/missing-program-hook.log" 2>/dev/null); printf '\n\033[1mHOOK TESTS FAILED: missing-program-hook (user-level, %s)%s\033[0m\n' "$$uh" "$${kl:+ (whole log kept: $$gitdir/$$kl)}"; sed 's/^/  /' "$$work/missing-program-hook.log"; fail="$$fail missing-program-hook"; fi; \
	fi; \
	if ! "$$root/scripts/gates/l7r-gate.sh" check tool-signals; then fail="$$fail check-tool-signals"; fi; \
	if ! "$$root/scripts/gates/l7r-gate.sh" check rust-tooling --root "$$root"; then fail="$$fail rust-tooling"; fi; \
	: "NO SHELL FILE PIPES INTO AN EARLY-EXIT GREP (feature 451 T253): under pipefail the writer died of SIGPIPE when grep -q exited on its match, and a present line read absent - every suite and script, here where no unchanged suite skips it"; \
	if ! "$$root/scripts/gates/l7r-gate.sh" check pipe-race --root "$$root"; then fail="$$fail pipe-race"; fi; \
	: "EVERY GUARD MESSAGE WITHIN ITS BUDGET AND REVIEWED (feature 451 T170): the suites' renderings against docs/records/guard-messages.tsv"; \
	: "... IN THE FULL RUN ONLY (feature 462 T603; the GM 2026-11-29: \"Landing on main with an unchecked warning is indeed bad. I don't know whether or not we need to get it earlier than that\"): the message check is a review, asked where the task review is (461 FR-012), so the correctness tier's HOOKS_OWN run skips it and the full run - make done, the develop-to-main promotion - asks it; three of the night's correctness-tier reds were this step alone"; \
	if [ -z "$(HOOKS_OWN)" ]; then \
	  if ! "$$root/scripts/hooks/l7r-guard.sh" messages gather "$$work/rendered" "$$HOOKS_MESSAGES" "$$work/held"; then fail="$$fail guard-messages-store"; fi; \
	  if ! "$$root/scripts/hooks/l7r-guard.sh" messages check "$$HOOKS_MESSAGES" "$$root/docs/records/guard-messages.tsv"; then fail="$$fail guard-messages"; fi; \
	fi; \
	if [ -n "$$fail" ]; then printf '\n\033[1mhooks-test FAILED:%s\033[0m\n\n' "$$fail"; exit 1; fi; \
	: "THE CORRECTNESS TIER'S STAMP (464 T65 part 2; the session's ruling, the record silent: the algorithmically safe route): a HOOKS_OWN run writes the hooks stamp only where every suite ran green here or is unchanged at its own key, never with a changed suite unrun, and only where the guard-messages check is green too, asked without failing the run (462 T603 keeps that red to the full run); the stamp skips the full run at make done and the batch gate, the area's key naming each file by its path in the tree so the lane's tree reads the stamp the tier's tree wrote"; \
	if [ -n "$(HOOKS_OWN)" ]; then why=""; \
	  [ "$$unpicked" = 0 ] || why="$$unpicked suite(s) whose key moved but whose hook did not change since $(HOOKS_OWN) not run"; \
	  [ "$$across" = 0 ] || why="$$across suite(s) kept across a fix-up, not run on the fixed code"; \
	  if [ -z "$$why" ]; then { "$$root/scripts/hooks/l7r-guard.sh" messages gather "$$work/rendered" "$$HOOKS_MESSAGES" "$$work/held" && "$$root/scripts/hooks/l7r-guard.sh" messages check "$$HOOKS_MESSAGES" "$$root/docs/records/guard-messages.tsv"; } > "$$work/messages.log" 2>&1 || why="the guard-messages check is red here - the full make hooks-test names it"; fi; \
	  [ ! -e "$$work/other-build" ] || why="run on develop's kept tools, other code than this tree's"; \
	  [ ! -e "$$work/moved" ] || why="$$moved"; \
	  [ -n "$$why" ] || "$$root/scripts/gates/l7r-gate.sh" stamp --write hooks "$$ranat" || why="$$moved"; \
	  if [ -z "$$why" ]; then said="hooks area stamped: every suite green here or unchanged at its key, the guard-messages check green"; else said="no hooks stamp written: $$why"; fi; \
	  printf 'hooks-test: %s guard suites green, %s unchanged since they last went green, %s not run (%s); a red guard-messages check fails only the full make hooks-test, at make done and the develop-to-main promotion\n' "$$n" "$$skipped" "$$unpicked" "$$said"; else \
	: "BESIDE A SUITE KEPT ACROSS A FIX-UP THE FULL RUN STAMPS FOR ITS OWN ATTEMPT ALONE (repair r259, batch lane-216; 526 T03): the kept suite did not run on the fixed code, so the landing this run is part of reads the stamp and no later gate does, which runs hooks-test and that suite, its own key left unmarked; with no stamp at all, the landing's own make land refused the push it had just gated (35 suites kept across fix-up 5871c8ef87, 2026-12-05 20:38Z)"; \
	if [ -e "$$work/other-build" ]; then said="no hooks stamp written: run on develop's kept tools, other code than this tree's"; \
	elif [ -n "$$fail" ]; then :; \
	elif [ "$$across" != 0 ] && [ -z "$${L7R_LANE_ATTEMPT:-}" ]; then said="no hooks stamp written: $$across kept across a fix-up and not run on the fixed code, and no lane attempt named to stamp for"; \
	elif [ -e "$$work/moved" ] || ! "$$root/scripts/gates/l7r-gate.sh" stamp --write hooks "$$ranat" $$([ "$$across" = 0 ] || echo --this-attempt); then said="no hooks stamp written: $$moved"; \
	elif [ "$$across" = 0 ]; then said="hooks area stamped"; \
	else said="hooks area stamped for attempt $$L7R_LANE_ATTEMPT alone, $$across kept across a fix-up and not run on the fixed code"; fi; \
	printf 'hooks-test: %s guard suites green, %s unchanged since they last went green (%s)\n' "$$n" "$$skipped" "$$said"; fi; \
	ran=$$(for s in "$$work"/*.s; do [ -f "$$s" ] && printf '%s %s\n' "$$(cat "$$s")" "$$(basename "$$s" .s)"; done | sort -rn | awk '{printf "%s%s %ss", (NR>1?", ":""), $$2, $$1}'); \
	[ -z "$$ran" ] || printf 'hooks-test: ran %s\n' "$$ran"

# PROCESS: GUARD_MESSAGE_TERSE.budget_by_kind
guard-messages: ## [tests] the guard messages the suites rendered that owe a review or a cut (451 T170); BUNDLE=1 writes message-check's units; KEY= VERDICT=PASS|FAIL BY="<agent id>" [OVER="<why>"] records a verdict, VERDICT=BASELINE BY="<its measured characters a session>" leaves a newly rendered wording unreviewed under T177's break-even (451 T174); REHEAD=1 writes every stored head again with its paths masked, no other column moved; SUITE=<guard> runs that one guard's suite into the tree's store and judges its wordings alone - a builder's first tier (470 T09) - and with BUNDLE=1 bundles them without a run; it names the recorded wordings no suite renders now, of the guards it ran, and SUITE=<guard> PRUNE=1 drops that guard's once it owes nothing (477 T101)   [BUNDLE=1] [KEY= VERDICT= BY= OVER=] [REHEAD=1] [SUITE=<guard> [PRUNE=1]]
	@exec < /dev/null; : "NO STEP READS THE CALLER'S STDIN (527 T36): a run in the background holds one that never ends, and a step that read it hung"; \
	root=$$(git rev-parse --show-toplevel); g="$$root/scripts/hooks/l7r-guard.sh"; c=$$("$$g" messages store "$$root") || exit 1; r="$$root/docs/records/guard-messages.tsv"; \
	: "EACH TREE'S AND SUITE'S OWN BUNDLE (477 T21): one /tmp/l7r-check/guard-messages/MANIFEST.md for every bundle let a second builder's replace the first's before its message-check read it; a bundle is <that dir>/<tree, - for />/<guard|all>/MANIFEST.md, its path printed"; \
	: "THE OLD WORDINGS NAMED AND DROPPED (477 T101): a recorded wording no suite renders now - workflow-hooks' three UNTYPED rows, cut by 451 T216 - was read as a live finding by 477 T96's audit; a guard the store lacks is unknown here, never stale"; \
	: "ONE GUARD'S SUITE, ITS WORDINGS JUDGED ALONE (470 T09): only make hooks-test filled the store, a run the first tier forbids, so a builder's changed wording met its review at the landing tier (467 T21, T22, T32, T51 on 2026-12-01); a wording no case renders is owed nothing, so a new one gets a case"; \
	: "A GUARD AS EVERY SUITE RENDERS IT (477 T128): test-checks-hooks.sh renders check-bundle-hooks' refusals, so SUITE=<guard> judged on its own suite's file left 7 such wordings to the whole-store check and PRUNE=1 could drop a row only another suite renders; hookrun.sh --stored adds each other suite's renderings of the guard, from the tree's store or the clone's keyed rendering"; \
	: "ONLY A RENDERING AT THIS TREE'S KEY (477 T137): T128 took another suite's newest keyed rendering, its key not computed, so another tree's content was judged as this one's; hookrun.sh --stored takes the rendering at that suite's key here, and with none names the suite and its run here (exit 3: the rest judged, then a failure), its guess only keeping rows under PRUNE=1 (messages prune's kept dir)"; \
	: "A LIGHT TREE RUNS ITS SUITE ON DEVELOP'S KEPT GUARD (500 T18, the GM 2026-12-21; 500 T09 had skipped it): its suite ran on no guard - 119 of 128 context-cap-hooks cases red, a guard build started there (500 T04, 2026-12-21T04:36Z) - until tests/hooks/guard-shim.sh named the shared tools there, which scripts/hooks/l7r-guard.sh's light rule runs"; \
	if [ -n "$(SUITE)" ] && [ -z "$$KEY" ] && [ -z "$(REHEAD)" ]; then h="$$root/tests/hooks/hookrun.sh"; one=$$(mktemp -d); trap 'rm -rf "$$one"' EXIT; \
	  [ -n "$(BUNDLE)" ] || "$$h" --suite "$$(git rev-parse --path-format=absolute --git-common-dir)" "$$c" "$(SUITE)" || exit 1; \
	  "$$h" --stored "$$c" "$(SUITE)" "$$one" "$$(git rev-parse --path-format=absolute --git-common-dir)/hooks-test/rendered" $(if $(PRUNE),"$$one/kept"); s=$$?; [ "$$s" = 2 ] && exit 0; [ "$$s" = 0 ] || [ "$$s" = 3 ] || exit 1; \
	  o=$(SUITE); o=$${o##*/}; o=$${o#test-}; o=--only=$${o%.sh}; \
	  if [ -n "$(PRUNE)" ]; then "$$g" messages prune "$$one" "$$r" "$$one/kept" "$$o"; \
	  elif [ -n "$(BUNDLE)" ]; then "$$g" messages owed "$$one" "$$r" /tmp/l7r-check/guard-messages "$$root" "$$o"; \
	  else "$$g" messages check "$$one" "$$r" "$$o" || { printf '  its bundle alone: make guard-messages SUITE=$(SUITE) BUNDLE=1\n' >&2; exit 1; }; fi; \
	  e=$$?; [ "$$s" != 3 ] || exit 1; exit $$e; \
	elif [ -n "$$KEY" ]; then "$$g" messages verdict "$$c" "$$r" "$$KEY" "$(VERDICT)" "$$BY" $${OVER:+"$$OVER"}; \
	elif [ -n "$(BUNDLE)" ]; then "$$g" messages owed "$$c" "$$r" /tmp/l7r-check/guard-messages "$$root"; \
	elif [ -n "$(REHEAD)" ]; then "$$g" messages rehead "$$c" "$$r"; \
	else "$$g" messages check "$$c" "$$r"; fi

# PROCESS: GUARD_EDIT_STATES_REASON.permit_an_hour
guard-edit: export GUARD_WHY = $(WHY)
guard-edit:     ## [project] permit edits to one guard file for an hour, the reason recorded in the guard log - the root Makefile takes no marker comment (feature 170 amendment 1)   FILE=Makefile WHY="<why the edit is legitimate>"
	@"$$(git rev-parse --show-toplevel)/scripts/hooks/l7r-guard.sh" permit grant "$(abspath $(FILE))" "$$GUARD_WHY"

# D9's per-agent permit (feature 451 T13): the key is the tree's top level, not a bare `context-cap:<id>`, so the permit store is found.
# PROCESS: BUILDER_CONTEXT_CAP.cap
context-ok: export CONTEXT_WHY = $(WHY)
context-ok:     ## [project] let one builder past the context cap for an hour, after its resume was escaped with CONTEXT_OK - each call it lets through recorded in the guard log (feature 451 T13, plan D9)   AID=<agent id> WHY="<why this builder goes on past the cap>"
	@[ -n "$(AID)" ] && [ -n "$$CONTEXT_WHY" ] || { echo 'Usage: make context-ok AID=<agent id> WHY="<why this builder goes on past the cap>"' >&2; exit 2; }
	@"$$(git rev-parse --show-toplevel)/scripts/hooks/l7r-guard.sh" permit grant "$$(git rev-parse --show-toplevel)/context-cap:$(AID)" "$$CONTEXT_WHY"

# The sweep a prompt starts once a day (rust/guard/upkeep/src/guards/scratch_sweep_hooks.rs), run now; DRY=1 takes no lock and stamps nothing.
# PROCESS: DISK_SWEPT_BY_AGE.scratch_by_age
scratch-sweep:  ## [project] remove finished sessions' scratch under /tmp/claude-<uid> now - idle 3 days, held by no live process, never this session's (449 T103), and the review snapshots of the main checkout and the old shape's session clones idle a week and dead .gencache stores (451 T246); DRY=1 lists what it would remove and the total   [DRY=1]
	@"$$(git rev-parse --show-toplevel)/scripts/hooks/l7r-guard.sh" --scratch-sweep $(if $(DRY),dry,now)

# THE DISK AND THE BUILD CACHE (451 T158, rust/guard/upkeep/src/guards/scratch_sweep_hooks/disk.rs; the GM 2026-11-22: "make sure that we clean
# up after ourselves in terms of the file system"): the cache's share of the sweep alone, idle past HOURS (12, a GUESS knob), never in a
# build directory a process holds; DISK_FLOOR, the first line of make done and make land, refuses below the free-space
# floor (L7R_DISK_FLOOR_GB, 15, a GUESS knob), naming the largest build directories and the scratch worktrees; DISK_OK="<reason>" escapes,
# recorded. make land, once it lands, removes the landed tasks' own /tmp/t<N> scratch (`landed`; left to the age rule where another
# feature started a task of that number within the day) and names every scratch worktree (a registered worktree of the main checkout outside its .worktrees/, or of an old-shape session clone outside /diagram/.clones)
# with the command removing it. The day's sweep (make scratch-sweep, and a session's first prompt) takes /tmp/t<N> and /tmp/tmp.* idle a
# day, task outputs idle a day, and past the cache's size budget (L7R_CACHE_BUDGET_GB, 100) what in the cache is not in use, whatever its age.
# THE BUDGET HELD (451 T245, sweep/evict.rs): past the budget, live trees' profiles idle HOURS go, an idle tree's first and the least
# recently built first, until the cache is within it; a removed worktree's build directory goes with it (no idle wait); below
# L7R_DISK_FREE_PCT (20, a GUESS knob) of the disk free, a prompt starts the same eviction (at most hourly) and the next prompt says
# what it freed.
# PROCESS: DISK_SWEPT_BY_AGE.idle_profiles
cache-clean:    ## [project] free the build cache (~/.cache/l7r-cargo-target): a build directory proven dead (no code path builds into its name, every tree its dep-info names gone), what at its root is no build directory once idle (a loose file, a shell of cargo's markers alone; 451 T523), past the budget (L7R_CACHE_BUDGET_GB, 100) live trees' profiles idle HOURS (12), an idle tree's first, and a crate's variants past its newest 16, never in a build directory a build is in; and inside every live profile no process holds, a crate's incremental directories unwritten L7R_CACHE_STALE_HOURS (48) before the profile's last build, its newest kept while a manifest names the crate, a build elsewhere or not (451 T515); and first the builds a tree's own Cargo.lock says no code there can use (494 T97); names the scratch worktrees to remove (451 T158, T245)   [DRY=1] [HOURS=<n>]
	@$(if $(HOURS),L7R_CACHE_IDLE_HOURS="$(HOURS)" ,)"$$(git rev-parse --show-toplevel)/scripts/hooks/l7r-guard.sh" --scratch-sweep $(if $(DRY),cache-dry,cache) </dev/null
# The sweep the lane's runners start each hour, run now (rust/guard/upkeep/src/guards/scratch_sweep_hooks/sweep/hourly.rs, its knobs at the
# top). It lists alone unless DRY=0 is given, that word and no other.
# PROCESS: DISK_SWEPT_BY_AGE.swept_hourly
disk-sweep:     ## [project] what the hourly disk sweep would take now, by part, whatever builds run (a tree whose own build runs is passed over): the build output of trees that are gone, builders' unused tool/ build state, incremental folders unwritten 6 h, artifacts a later build replaced a day ago, /tmp scratch idle 6 h moved to .git/l7r-tmp-kept, and what has stood there 3 days deleted; it only lists unless DRY=0, which does it and adds a line to .git/l7r-lane/disk-sweep.jsonl   [DRY=0]
	@nice -n 19 ionice -c 3 "$$(git rev-parse --show-toplevel)/scripts/hooks/l7r-guard.sh" --scratch-sweep hourly $(if $(filter 0,$(DRY)),act) </dev/null
# PROCESS: MECHANISM_ARRIVES_WITH_AUDIT.overdue_listed
# THE AUDIT REGISTER (451 T259): one entry per optimization or procedure that costs time or tokens, each with its measurement and its
# falsifier; `make static` and the push refuse a new guard module, threshold, gate-chain target or agent file that no entry names.
audits:         ## [project] the audit register (docs/process/audits/): every entry, the overdue first by its cadence, each with its falsifier, threshold and last audit (451 T259)
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check audit-register --list --root "$$(git rev-parse --show-toplevel)"
disk-audit:     ## [project] every place this container writes - the build cache by tree, /tmp/claude-<uid> by session, /tmp/l7r-*, the rest of /tmp, this project's transcripts, the guard log, the old shape's session clones, the mirror, ~/.cache, and within the clones and the mirror their tasks' .git/t<N>, handoff folders, review snapshots and .gencache - each with its size, owner, age and budget, the total against the disk, the host's podman storage named as the host's, and what the low-disk eviction would free now; removes nothing (451 T245, T246)
	@"$$(git rev-parse --show-toplevel)/scripts/hooks/l7r-guard.sh" --scratch-sweep audit </dev/null
done land: export DISK_OK := $(DISK_OK)
# THE FLOOR BUILDS A NEVER-BUILT GUARD (451 T286): its call is often a tree's first of its own guard binary (hooks run the mirror's), and
# past the hook limit (45 s, passed by a cold build at load 56 on 2026-11-26) it died with none built; L7R_GUARD_COLD_SECS (600, a GUESS
# knob: ten times the slowest cold build the guard suite has measured, 60.0 s on 2026-11-11) bounds the wait and the build instead.
# PROCESS: GATE_ASKS_FREE_DISK.asked_first, GATE_ASKS_FREE_DISK.floor_waits_for_guard
DISK_FLOOR = $(if $(DISK_OK),$(LOGESCAPE) DISK_OK "$$DISK_OK",@L7R_GUARD_COLD_SECS="$${L7R_GUARD_COLD_SECS:-600}" "$$(git rev-parse --show-toplevel)/scripts/hooks/l7r-guard.sh" --scratch-sweep floor </dev/null)
SCRATCH_TREES = "$$(git rev-parse --show-toplevel)/scripts/hooks/l7r-guard.sh" --scratch-sweep trees </dev/null

guard-log:      ## [project] the guard firings, listed - GUARD=<name> SINCE=YYYY-MM-DD EVENT=blocked|rewrote|escaped|reminded|passed FULL=1
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure guard-log $(if $(GUARD),--guard $(GUARD)) $(if $(SINCE),--since $(SINCE)) $(if $(EVENT),--event $(EVENT)) $(if $(FULL),--full)

# PROCESS: CONFLICT_MARKERS_NEVER_STAGED.file_declares
# PROCESS: FILE_LINE_CAP.reason_in_file
audit:          ## [project] how the gate has actually been used - every run and every bypass
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure audit runs
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure audit guards
	@printf '\033[1mFiles past the ~1,000-line bar\033[0m (docs/process/FILE_LINE_CAP/ - GATED since feature 173)\n'
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check file-scale --list .
	@printf '  A file over the bar FAILS `make lint`, and so `make done` and the push. The one way out\n'
	@printf '  is the ordered-data carve-out, stated IN the file as `FILE_SIZE_OK: <reason>` and\n'
	@printf '  listed above with its reason - a carve-out nobody can enumerate is one nobody revisits.\n'
	@printf '  If the bulk is a roster restating code elsewhere, DERIVE it, do not split (docs/guidance/engine/rust-code.md).\n\n'
	@printf '\033[1mFiles allowed to carry a conflict triple\033[0m (feature 241 - the file-level exemption)\n'
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check conflict --list .
	@printf '  Declaring it makes the WHOLE file invisible to the hook and to the backstop, so a real\n'
	@printf '  conflict committed into one of these is caught by nothing - which is why the reason must be\n'
	@printf '  argued, must open its line, and is listed here with the file that claims it.\n\n'
	@printf '\033[1mClass entries with no research section\033[0m (feature 234 - the declared-silence form)\n'
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" registry silent --root "$$(git rev-parse --show-toplevel)"
	@printf '  A broken heading and a deliberate silence are told apart by this FORM, never by a non-match.\n\n'
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure audit claims

docs:           ## [project] regenerate docs/generated/make-targets.html from this Makefile's own `##` lines
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" make-docs . --write

help:           ## [project] list every target with its one-line purpose
	@printf '\n\033[1mOperations\033[0m - everything runs through one of these.\n\n'
	@grep -hE '^[a-z][a-z0-9-]*:.*##' $(MAKEFILE_LIST) | sed 's/:.*##/\t/' | sort | awk -F'\t' '{printf "  \033[1m%-18s\033[0m %s\n", $$1, $$2}'
	@cost=$$($(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure gatecost done 2>/dev/null); \
	 printf '\nCheapest first: quick | reference | done (NOT the quick one) | done FULL=1'; \
	 [ -n "$$cost" ] && printf '   -   `make done` median %s s over its recent recorded runs (`make audit`)' "$$cost"; \
	 printf '\n'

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
# READ UNBUILT (470 T83, 472 T34): a quick read or write whose answer no landing trusts as a verdict - plan-section, task-add,
# queue-add, builder-next, lane, tiers, help - runs develop's shared tools build (L7R_GATE_TOOLS) where the tools are on, else the tree's own
# binaries stale or not (L7R_GATE_STALE_OK, which task-add's runs of quick's lines inherit, the l7r-mode-a line among them), building
# only where a tree has none; the landing's gate builds and judges afresh. WHY: each waited on a build slot for its tool's build -
# task-add 152 waits, 7,216.5 s, plan-section 59, 2,577.0 s, builder-next 9, 511.6 s in the 24 h to 2026-12-03T06:00Z
# (docs/records/measurements/2026-12-03/472-t15-lane-width/waits.txt); 45 of task-add's 59 build holds from 2026-12-02T19:13Z were l7r-mode-a,
# for quick's building-programs line, which reads nothing task-add writes and runs on the same binary with and without its line.
# Not tick (it judges) nor owe / owed-done (l7r-guard.sh, another launcher).
# Since 2026-12-23 every arbiter, tree, repair-moot, withdrawal, GM-question, review-row and research-record command too (511 T76, by hand on
# the GM's word: "we *never* recompile or retest our tooling unless there's a strong reason"): a builder closing a repair whose tree was
# ahead of the kept builds waited 15 minutes in line for a compiler token to write one line. Your own unlanded change of such a command
# is tried by its crate's tests, or by scripts/gates/l7r-gate.sh called directly.
# The planning, task and reading commands since 2026-12-23 too: make decide built the whole gate tool in three builders' trees at once,
# 18 to 22 minutes each. Left on the tree's own build: tick and the checks (they judge), docs, process-refs and the claims writers (a
# check compares what they write).
# test-makefile-layout.sh case 10 holds every arbiter and record recipe to it but the ones it names: a judge, or a writer of a file a check compares.
UNBUILT = L7R_GATE_TOOLS=1 L7R_GATE_STALE_OK=1
# A STEP TIMED INTO ITS PHASE LINE (feature 451 T153; the GM 2026-11-22: "we want everything measured so we know where our time goes"):
# $(call TIMED,<src>,<step>,<command>) runs the command, then hands its span and exit to the one Phase writer, and exits as it did
# (its lines feed the task time breakdown, make task-time, 451 T243)
TIMED = t0=$$(date +%s.%N); $(3); rc=$$?; "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure event-log phase --root "$$(git rev-parse --show-toplevel)" --src $(1) "$(2):$$t0:$$(date +%s.%N):$$rc" >/dev/null 2>&1; exit $$rc
# A RUN'S RECORD IS NO LONGER COMMITTED (462 T595): it is written to the run records' store, <common .git>/l7r-records, outside the
# tree, so scripts/gates/commit-run-record.sh (feature 375 amendment 7) went and its call sites do nothing
COMMIT_RUN_RECORD = :

LOGBYPASS = "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" log bypass '$(MAKECMDGOALS)$(if $(FULL), FULL,)'

# PROCESS: GUARD_ESCAPE_STATES_REASON.reason_floor
# PROCESS: GUARD_ESCAPE_STATES_REASON.escape_recorded
LOGESCAPE = @root=$$(git rev-parse --show-toplevel) && bash -c '. "$$0/scripts/hooks/lib/guardlog.sh"; \
  printf "%s" "$$2" | "$$0/scripts/gates/l7r-gate.sh" escape reason-ok >/dev/null || { \
    printf "BLOCKED: %s needs a REASON (two words, eight characters) - it is what a later audit reads.\n" "$$1" >&2; \
    guard_log make blocked "$$2" "$$1-no-reason"; exit 2; }; \
  guard_log make escaped "$$2" "$$(printf "%s" "$$1" | tr "[:upper:]_" "[:lower:]-")"' "$$root"

# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.suites_in_parallel
HOOKS_JOBS ?= $(shell [ "$(CPU_COUNT)" -lt 8 ] && echo "$(CPU_COUNT)" || echo 8)

QUICK_BUDGET = 60

# PROCESS: PUSH_NEEDS_GREEN_GATE.stamped_on_green
page-check:     ## [tests] write the `page` and `browser` stamps - what an asset edit owes at push (its Python tests were deleted, feature 449 FR-001b)
	@root=$$(git rev-parse --show-toplevel) && "$$root/scripts/gates/l7r-gate.sh" stamp --write page && "$$root/scripts/gates/l7r-gate.sh" stamp --write browser

fix-yield:      ## [project] did each tooling fix save what it was meant to: its measure's rate before its ruling and since it was made (feature 385 T119)   F=<feature>
	@if [ -z "$(F)" ]; then printf 'make fix-yield: F=<feature> is required\n' >&2; exit 2; fi
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure fix-yield "$(F)" --root "$$(git rev-parse --show-toplevel)"

tool-yield:     ## [project] every tool measured: how often it runs, how often it changed something, its misfires and what the record cannot see yet (feature 406)   [KIND=guard|target|check|step|review]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure tool-yield --root "$$(git rev-parse --show-toplevel)" $(if $(KIND),--kind "$$KIND")

reads:          ## [project] the bytes builders' tool calls return from named files, whole-output and line-matched (the lines found in those files now and in their history), by UTC day (472 T24; the method: docs/records/measurements/2026-12-01/472-t05-plan-reads/results.md); RANK=1: every transcript's reads of every .md file - sessions and every agent type, nested_memory attachments - ranked by token cost, streamed (477 T113)   NAME=<path regex> DAY=<YYYY-MM-DD[,...]> [ALSO=<command regex>] [BEFORE=<ISO>] [SKIP="<feature> T<n>"] [TOP=10] | RANK=1 SINCE=<ISO UTC> UNTIL=<ISO UTC> [OVER=20480] [TOP=60]
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure reads --root "$$(git rev-parse --show-toplevel)" $(if $(RANK),--rank --since "$(SINCE)" --until "$(UNTIL)" $(if $(OVER),--over "$$OVER",),) $(if $(NAME),--name "$$NAME",) $(if $(DAY),--day "$(DAY)",) $(if $(ALSO),--also "$$ALSO",) $(if $(BEFORE),--before "$(BEFORE)",) $(if $(SKIP),--skip "$(SKIP)",) $(if $(TOP),--top "$(TOP)",)

pool-count:     ## [project] the builders' trees held against the builder count, replayed from the pool's log over a window: each take against the count it read, by its brief's class (repair or fix-up, measurement, SCHED_OK, ordinary), a tree held past its hand-in, and the trees held time-weighted by the count in force - actual, and under 470 T66's rule (a new tree only under the count, a repair or fix-up excepted) with the takes it would defer (470 T67; the method: docs/records/measurements/2026-12-02/470-t66-held-vs-count/results.md)   [SINCE=<ISO UTC>, default UNTIL less 48 h] [UNTIL=<ISO UTC>, default now] [LOG=<builder-pool.log>, default the git common directory's]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure pool-count --log "$(or $(LOG),$$(git rev-parse --path-format=absolute --git-common-dir)/builder-pool.log)" $(if $(SINCE),--since "$(SINCE)",) $(if $(UNTIL),--until "$(UNTIL)",)

check-changes:  ## [project] staging's changes per correctness-tier snapshot by kind - hand-in (the pool log's handed-in done lines), merge, refs.json, revert, other - and the tier minutes each cost: per kind the changes, distinct commits, snapshots holding one and their whole-run minutes, snapshots of it alone and theirs; the no-hand-in snapshots split bookkeeping alone vs a merge or revert; each bisection's prefix runs against ceil(log2) of its changes and hand-ins; whole-run minutes by change count; the other kind's commonest subjects (477 T620, 477 T616's count.py; the method: docs/records/measurements/2026-12-16/477-t616-bookkeeping-commits/record.md)   [SINCE=<ISO UTC>, default UNTIL less 72 h] [UNTIL=<ISO UTC>, default now]
	@common="$$(git rev-parse --path-format=absolute --git-common-dir)"; "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure check-changes --lane "$$common/l7r-lane/lane.jsonl" --pool "$$common/builder-pool.log" --repo "$$common" $(if $(SINCE),--since "$(SINCE)",) $(if $(UNTIL),--until "$(UNTIL)",)

crate-split-build:  ## [project] what splitting a crate buys in compile memory and time: the tree at REV checked out into WORK/src, then built pass by pass - warm (-j 3), two clean passes of CRATES (their incremental directories removed, library roots touched) and two passes after one body edit of each EDITS file, at -j 1 - each workspace rustc's peak memory and wall logged by GNU time as cargo's workspace wrapper, each pass's cargo under a build slot and the machine's compiler tokens (499 T52; a -j 1 pass at cargo's own -j 1 on one token); then the table of peaks by crate, kind and pass and each pass's wall and load; a pass done is not run again, so a cut run goes on where it stopped (497 T26, 494 T16's, T40's and T41's wrap.sh, run.sh and drive.sh promoted)   WORK=<dir> REV=<commit> CRATES="<package> ..." [EDITS="<label>=<path under the workspace> ..."] [WORKSPACE=rust] [TOOLCHAIN=<name>]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure crate-split build --work "$(WORK)" --repo "$$(git rev-parse --path-format=absolute --git-common-dir)" --rev "$(REV)" --root "$$(git rev-parse --show-toplevel)" --cargo "$$(command -v cargo || echo "$$HOME/.cargo/bin/cargo")" --crates $(CRATES) $(foreach e,$(EDITS),--edit "$(e)") $(if $(WORKSPACE),--workspace "$(WORKSPACE)",) $(if $(TOOLCHAIN),--toolchain "$(TOOLCHAIN)",)

crate-split-report:  ## [project] make crate-split-build's table again from its work directory's logs: each workspace rustc's peak GiB by crate, kind and pass, and each pass's wall and load (497 T26)   WORK=<dir>
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure crate-split report --work "$(WORK)"

crate-split-replay:  ## [project] what a commit compiles before and after a crate's split: each commit of REV since SINCE that touched a source file of OLD (the old crate's src, tests aside) compiles, after, the crates of CRATES holding its files at LAYOUT (default REV) and every crate built on them; their mean count and lines against the old crate's whole, and each crate's commits (497 T26, 494 T41's replay.py promoted, its figures given again on a581587520)   REV=<commit> SINCE=<date> OLD=<source dir> CRATES="<crate dir> ..." [LAYOUT=<commit>]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure crate-split replay --repo "$$(git rev-parse --path-format=absolute --git-common-dir)" --rev "$(REV)" $(if $(LAYOUT),--layout "$(LAYOUT)",) --since "$(SINCE)" --old "$$OLD" --crates $(CRATES)

holder-peaks:   ## [project] each build-slot holder kind's memory over its base, from the event logs' Phase lines and the sampler's shared.used: read ALONE (no other span beside it), NO-WIDE (no other wide holder) and ANY (an upper bound), the least-squares mean a live span of each group adds, and the high samples by whether a coverage build was live; a slot start mark no Phase line closes is read as a holder killed - a span from its mark to the kill, where a sample at or past 9.3 GiB falls within its step's longest closed span - and the marks' tally is the second line (470 T75); AT="FROM TO" lists each sample of a burst with every span live at it (470 T50, 470 T45's holders.py; the method: docs/records/measurements/2026-12-02/470-t45-holder-peaks/results.md)   [FROM=<ISO UTC>, default TO less 48 h] [TO=<ISO UTC>, default now] [AT="<ISO> <ISO>"]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure holders --common "$$(git rev-parse --path-format=absolute --git-common-dir)" --slots "$${L7R_BUILD_SLOT_DIR:-$$HOME/.cache/l7r-build-slots}" $(if $(FROM),--from "$(FROM)",) $(if $(TO),--to "$(TO)",) $(if $(AT),--at $(AT),)

tree-idle:      ## [project] each builder tree's busy and idle minutes over a window, every feature's event log read, a builder with no stop ended at its last logged event and clipped to the window; each idle 10 s classed by what the coordinating session was doing (a landing running, stopped, its own turn), and the HELD pass - each warm tree's idle minutes by how many trees were busy then (472 T16, 472 T04's tree-idle.py; the method: docs/records/measurements/2026-11-27/tree-idle/results-2026-12-01.md)   TRANSCRIPT=<the session's .jsonl> FROM=<ISO UTC> TO=<ISO UTC> [MIN_GAP=3] [WARM=<tree,...>]
	@if [ -z "$(TRANSCRIPT)" ] || [ -z "$(FROM)" ] || [ -z "$(TO)" ]; then printf 'make tree-idle: TRANSCRIPT=, FROM= and TO= are required, e.g. TRANSCRIPT=%s FROM=2026-12-01T17:30:00Z TO=2026-12-02T01:30:00Z\n' "$$(ls -t $$HOME/.claude/projects/-diagram/*.jsonl 2>/dev/null | head -1)" >&2; exit 2; fi
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure tree-idle --transcript "$(TRANSCRIPT)" --common "$$(git rev-parse --path-format=absolute --git-common-dir)" --from "$(FROM)" --to "$(TO)" $(if $(MIN_GAP),--min-gap "$(MIN_GAP)",) $(if $(WARM),--warm "$(WARM)",)

hook-output:    ## [project] a session transcript's hook-output firings and bytes per window: the l7r-hook UserPromptSubmit notes and the Stop holds (alone: the hold the Stop's only text, an extra turn), each block's bytes as the session reads it and by its form; the patterns default to the owed reminders' (468 T133, 468 T116's replay.py; the method: docs/records/measurements/2026-12-03/468-t116-owed-after/results.md)   TRANSCRIPT=<the session's .jsonl> FROM=<ISO UTC> TO=<ISO UTC> [NOTE=<regex>] [HOLD=<regex>] [LIST=1] [JSON=1]
	@if [ -z "$(TRANSCRIPT)" ] || [ -z "$(FROM)" ] || [ -z "$(TO)" ]; then printf 'make hook-output: TRANSCRIPT=, FROM= and TO= are required, e.g. TRANSCRIPT=%s FROM=2026-12-03T04:41:49Z TO=2026-12-03T06:41:49Z\n' "$$(ls -t $$HOME/.claude/projects/-diagram/*.jsonl 2>/dev/null | head -1)" >&2; exit 2; fi
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure hook-output --transcript "$(TRANSCRIPT)" --from "$(FROM)" --to "$(TO)" $(if $(NOTE),--note "$$NOTE",) $(if $(HOLD),--hold "$$HOLD",) $(if $(LIST),--list,) $(if $(JSON),--json,)

cover-builds:   ## [project] the workspace coverage builds of a window (470 T51's definition: a cover-build Phase line, 10 or more crates and 20 or more compiled, counted once across the event logs), each with its wall time, peak memory and tree, then the window's peak memory (the samples' shared.used, memguard's reading), its OOM kills (the samples' oom_kill rises) and memguard's kills (memwatch's notices) - the count 470 T48's owed step of the builders from 4 to 5 waits on (470 T73)   [SINCE=<ISO UTC>, default 2026-12-02T11:00:52Z, T48 on the lane] [UNTIL=<ISO UTC>, default now]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure cover-builds --events "$$(git rev-parse --path-format=absolute --git-common-dir)/l7r-events" $(if $(SINCE),--since "$(SINCE)",) $(if $(UNTIL),--until "$(UNTIL)",)

.PHONY: slot-tell
slot-tell:      ## [project] the slot telling of the pool trees' one-crate builds and checks over a window: each joined to the slot-tell line that told it, by its telling and the crates it compiled with the minutes it waited for a slot, the told-wide-compiled-one by the reasons its wide field names; REPLAY=1 adds the telling replayed from each tree's reflog, as told before 497 T46 and by its rule (499 T46, 497 T51's tell.py and 497 T46's why.py; the method: docs/records/measurements/2026-12-20/497-t46-wide-telling/results.md)   [FROM=<ISO UTC>, default TO less 24 h] [TO=<ISO UTC>, default now] [REPLAY=1]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure slot-tell --common "$$(git rev-parse --path-format=absolute --git-common-dir)" $(if $(FROM),--from "$(FROM)",) $(if $(TO),--to "$(TO)",) $(if $(REPLAY),--replay,)

.PHONY: tool-builds
tool-builds:    ## [project] the builder trees' tool builds of a window and their slot waits by binary and make; rows D (a paperwork make's gate build) and E (l7r-rust) classed by the task's edited crates and the tree's HEAD on develop; why each build with only a built-on crate edited found no kept build (the tools' build log); and the kept-build runs the transcripts carry (499 T79, 497 T17's count.py, classify.py and kept.py; the method: docs/records/measurements/2026-12-20/497-t17-kept-tool-build-day/results.md)   [FROM=<ISO UTC>, default TO less 24 h] [TO=<ISO UTC>, default now] [TSV=<file>, one row a D or E build]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure tool-builds --common "$$(git rev-parse --path-format=absolute --git-common-dir)" $(if $(FROM),--from "$(FROM)",) $(if $(TO),--to "$(TO)",) $(if $(TSV),--tsv "$(TSV)",)

.PHONY: docs-audit
docs-audit:     ## [project] the per-file docs audit: one keep / delete verdict for every docs/ path, or each measurement unit and process ident folder, a TSV to stdout (path, files, verdict, evidence) - live where code, the Makefile, an agent, a reviewed doc or an open task's line names it; a closed task's files and docs/records/ are history (484 T30, 484 T29's t29-audit.sh promoted)
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure docs-audit

.PHONY: spent
spent:          ## [project] a pass's spent tokens: its transcripts' assistant records folded by message id, input + cache creation + cache read + output summed, one JSON line to stdout (calls, fresh, cache_read, output, total) - the figure a budgeted pass checks against its budget (477 T165, first built as 484 T09; 484 T01's spent.sh); with TASK= a conversion's builders and close-out dispatches in tables, their transcripts found by it   TRANSCRIPT="<transcript.jsonl> ..." | TASK="<feature> T<n>"
	@if [ -z "$(TRANSCRIPT)$(TASK)" ]; then printf 'make spent: TRANSCRIPT="<transcript.jsonl> ..." or TASK="<feature> T<n>" is required\n' >&2; exit 2; fi
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure spent $(if $(TASK),--task $(TASK),$(TRANSCRIPT))

.PHONY: prompt-head
prompt-head:    ## [project] each transcript's task head, one line a transcript: its path and the first two non-empty lines of its task, tab-separated, read past the workflow harness's frame and a relay of the user's request - the close-out's figures step finds its dispatches by it (495 T51)   TRANSCRIPT="<transcript.jsonl> ..."
	@if [ -z "$(TRANSCRIPT)" ]; then printf 'make prompt-head: TRANSCRIPT="<transcript.jsonl> ..." is required\n' >&2; exit 2; fi
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure prompt-head $(TRANSCRIPT)

.PHONY: usage-fill
# PROCESS: TASK_USAGE_LOGGED.filled_and_marked
usage-fill:     ## [project] the usage log's lines for the tasks that have none, or none of what their work went on, and for the finished hours that have none: written from the transcripts that still stand (kept 10 days), each marked filled; it names the tasks briefed with no finished hand-in, and a second run adds nothing (494 T87)
	@root="$$(git rev-parse --show-toplevel)" && "$$root/scripts/gates/l7r-gate.sh" measure usage-fill --root "$$root"

.PHONY: pre-review-figures
# PROCESS: BUILDER_PRE_REVIEW.five_figures
pre-review-figures: ## [project] the builder pre-review trial's five figures (ident BUILDER_PRE_REVIEW): follow-up tasks filed and tier-review findings a landed change, changes reaching main an hour, builder wall minutes and tokens a task - over the HOURS before UNTIL and the last N changes landed before it, START the sample's start (only tasks first briefed at or after it); OUT writes the tables (477 T296, 477 T289's baseline.sh ported)   [UNTIL=<ISO UTC>, default now] [HOURS=168] [N=60] [START=<ISO UTC>] [OUT=<dir>]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure pre-review --common "$$(git rev-parse --path-format=absolute --git-common-dir)" --until "$(or $(UNTIL),now)" $(if $(HOURS),--hours "$(HOURS)",) $(if $(N),--last "$(N)",) $(if $(START),--start "$(START)",) $(if $(OUT),--out "$(OUT)",)

.PHONY: fixup-reruns
fixup-reruns:   ## [project] the partial re-run's table, one lane batch with a fix-up in the window at a time (468 T223's method): the reds its fix-up answered, the runner build's ancestry of 468 T203 and T222, the red attempt's and the re-run's minutes, the re-run's hooks-test suites kept/run/unchanged and its shards' summed and longest seconds, the kept suites priced at the red attempt, each rust check's crates run/unchanged/kept, rust cover's build, test and whole seconds, and whether the next batch's first gate went red in a kept crate or suite (468 T251)   [SINCE=<ISO UTC>, default 2026-12-05T21:00:00Z] [UNTIL=<ISO UTC>, default now]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure fixup-reruns --lane "$$(git rev-parse --path-format=absolute --git-common-dir)/l7r-lane" --repo "$$(git rev-parse --show-toplevel)" $(if $(SINCE),--since "$(SINCE)",) $(if $(UNTIL),--until "$(UNTIL)",)

.PHONY: fixup-builders
fixup-builders:   ## [project] each lane fix-up builder dispatched in the window (468 T252's hand reading made a tool): its repair, batch, tree and pid, its briefed, dispatched and fixed times, its make runs from its transcript (start, end, how each ended - killed, moved to the background), each run's steps from its Phase lines (lint --fix whole and by crate, wait, build, test, cover-build, cover-run), minutes by make target, the model's rest, and runs killed or repeated (468 T264); each crate a run lint-fixed marked first, changed or UNCHANGED since the builder's last clean lint --fix of it, from the transcript's edits and the crates it builds on (468 T266)   [SINCE=<ISO UTC>, default a day before UNTIL] [UNTIL=<ISO UTC>, default now]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure fixup-builders --common "$$(git rev-parse --path-format=absolute --git-common-dir)" --root "$$(git rev-parse --show-toplevel)" $(if $(SINCE),--since "$(SINCE)",) $(if $(UNTIL),--until "$(UNTIL)",)

events-refile:  ## [project] re-file the event-log lines written before 451 T26 under the feature of the task each carries (its dispatch's brief, else its task id), idempotent, its counts printed (feature 451 T26); FROM=<events dir> refiles another directory's logs into this repository's (451 T76); RETASK="<session id> ..." re-books those page sessions' lines, within their log, to the task their brief names (451 T168); BY_BUILDER=1 alone re-books, within their log, an agent's lines booked to the mark whose description names no task to its builder's task, as 451 T161's writer does, and moves none between logs (471 T01)   [DRY=1] [FROM=<dir>] [RETASK="<session id> ..."] [BY_BUILDER=1]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure event-log refile --root "$$(git rev-parse --show-toplevel)" $(if $(DRY),--dry-run,) $(foreach s,$(RETASK),--retask $(s)) $(if $(BY_BUILDER),--by-builder,) $(if $(FROM),--dir "$$(git rev-parse --show-toplevel)/.git/l7r-events" --from "$(FROM)",)

task-time:      ## [project] the task time breakdown: each task landed in the window, across features, by category and by make target or program - minutes and blocking minutes, each % of the task and of the window; a landed task's tables carry its whole time, read BACK hours before the window (451 T243); it opens with the window's one table, a line a landed task and the second tier's section, a batch landing booked to no task; SINCE=last runs from the end of the last report SINCE=last made and moves that marker, a plain SINCE= does not (451 T298)   [SINCE=24h|<N>h|last|<ISO UTC>] [UNTIL=<ISO UTC>] [F=<feature>] [BACK=48h]
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure task-time --root "$$(git rev-parse --show-toplevel)" --since "$(or $(SINCE),24h)" $(if $(UNTIL),--until "$(UNTIL)",) $(if $(F),--feature "$(F)",) $(if $(BACK),--back "$(BACK)",)

.PHONY: task-time-turns-and-tokens
# PROCESS: TASK_USAGE_LOGGED.reported_from_log_alone
task-time-turns-and-tokens:  ## [project] what the tasks done on develop in the window took, time first, then tokens, then turns, read from the usage log alone: a row a task (kind, minutes, tokens, turns, builds, build minutes), what they went on together by category, agent and activity, the same for the 10th percentile, median and 90th percentile task by minutes, and what used the week - every token of the window weighted by price, by the hour and by source, beside the weekly percentage and its account; a task or an hour with no logged line is named (make usage-fill); make task-time stays the report of time alone (494 T84)   [SINCE=24h|<N>h|last|<ISO UTC>, last: where the last make task-time SINCE=last ended, its marker not moved] [UNTIL=<ISO UTC>]
	@root="$$(git rev-parse --show-toplevel)" && "$$root/scripts/gates/l7r-gate.sh" measure task-time-turns-and-tokens --root "$$root" --since "$(or $(SINCE),24h)" $(if $(UNTIL),--until "$(UNTIL)",)

callgrind:      ## [project] a gate tool under valgrind --tool=callgrind (472 T21): the l7r-gate develop's refresh keeps of REF, or the one at BIN that your tree has built (it compiles none; with no build of REF kept it names the nearest), runs CMD against this tree's data, writing run.txt (total instructions), self.txt and inclusive.txt (callgrind_annotate's top TOP functions) and callgrind.out.gz under docs/records/measurements/<date>/callgrind-<SLUG>/<ref>/; the before by REF=, the after by BIN=   CMD="measure task-time --root . --since <ISO> --until <ISO> --back 6h" REF=<commit> | BIN=<l7r-gate> [SLUG=<name>] [TOP=40]
	@CMD='$(CMD)' REF='$(REF)' BIN='$(BIN)' SLUG='$(SLUG)' TOP='$(TOP)' bash "$$(git rev-parse --show-toplevel)/scripts/gates/callgrind.sh"

measure-compare: ## [project] two windows of the task time breakdown side by side (461 T210): tasks landed per pool tree-hour, each side's minutes and blocking, the cross-blocking with its two sources, and each side's blocking by category as a share of its side, each window read as make task-time SINCE= UNTIL= reads it; a window is <from>[..<to>], each end <N>h or an ISO UTC time   A=<window> B=<window> [F=<feature>] [BACK=48h]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure compare --root "$$(git rev-parse --show-toplevel)" --a "$(A)" --b "$(B)" $(if $(F),--feature "$(F)",) $(if $(BACK),--back "$(BACK)",)

how-sure:       ## [project] how sure a comparison is, asked before anything is decided on it (S1861): two periods of the pool's hand-ins, or two lists of figures - each side's count and middle, the difference with its range (blocks of half an hour drawn again, and how far stretches as long differed over the week before), and BETTER, WORSE, THE SAME (the whole range inside MATTERS=) or CANNOT TELL, with how much longer a run would need; then whether the work was alike and which settings moved meanwhile. With no BEFORE= and AFTER= it is asked before a trial: the smallest difference a run of each length can show. A side of several periods is a trial by turns; COUNTS= names the two values of a limit, of which CANNOT TELL keeps the higher   MATTERS=<n>|<n>% (the smallest difference that would matter, named before the trial) [BEFORE="<from>..<to> ..."|"<figures>"|<file> AFTER=<the same>] [FIGURE=all|compiled|documentation|minutes] [SCATTER=<from>..<to>: the hours the known scatter is read from, default the week before] [COUNTS="8 12"] [LESS=1: of figures given, less is better]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure how-sure --root "$$(git rev-parse --show-toplevel)" --matters "$(MATTERS)" $(if $(BEFORE),--before "$(BEFORE)",) $(if $(AFTER),--after "$(AFTER)",) $(if $(FIGURE),--figure "$(FIGURE)",) $(if $(SCATTER),--scatter "$(SCATTER)",) $(if $(COUNTS),--counts "$(COUNTS)",) $(if $(LESS),--less,)

census:       ## [project] a live census of every compiler process for SECONDS (461 T162's sampler, made a tool by 461 T210): a look every EVERY seconds from /proc - each rustc and clippy-driver's tree, profile, crate, build slot and origin (guard or tool rebuild, a checks run, the lane), every l7r-gate lane process and any l7r-* over 200 MB - written to OUT (default the git common dir's l7r-census/), its tables printed at the window's end; run it with run_in_background, which wakes you at its end; REPORT=<file> prints an earlier census's tables   SECONDS=<n> [EVERY=2] [OUT=<file>] | REPORT=<file>
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure census --common "$$(git rev-parse --path-format=absolute --git-common-dir)" $(if $(REPORT),--report "$(REPORT)",--seconds "$(SECONDS)") $(if $(EVERY),--every "$(EVERY)",) $(if $(OUT),--out "$(OUT)",)

tier-counts:    ## [project] the counts 461 US7 names under both settings of the hand-in-base knob (feature 464 T04, FR-012; 461 plan D23): the window cut at every knob line, a column a setting headed by its hours, pool trees held (time-weighted) and median load (FR-010) - hand-in to develop, develop to main, hand-in to main, make task-time's cross-blocking figure computed for each piece (464 T14), conflicts met at hand-in, conflicts returned later, what broke on work a later tier refused, the minutes main waited behind a hold, handouts refused on main not merging onto develop (episodes: count, minutes blocked, refusals; 468 T221); the review's findings are make tier-findings'   [SINCE=24h|<N>h|<ISO UTC>] [UNTIL=<ISO UTC>] [BACK=48h, task-time's]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure tier-counts --common "$$(git rev-parse --path-format=absolute --git-common-dir)" --since "$(or $(SINCE),24h)" $(if $(UNTIL),--until "$(UNTIL)",) $(if $(BACK),--back "$(BACK)",)

task-progress:  ## [project] the tasks in flight NOW: a block each pool tree's builders - task, tree, minutes since dispatch, context against the 300k cap, the step open at this moment (the open make run and its last finished phase, else a model turn) and their minutes so far by the task time breakdown's categories - a block each landing in flight, a line each page session, free tree and task carried but not landed; reads only (451 T293)   [BACK=<N>h] [AT=<ISO UTC>]
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure task-progress --root "$$(git rev-parse --show-toplevel)" $(if $(BACK),--back "$(BACK)",) $(if $(AT),--at "$(AT)",)

# PROCESS: COORDINATOR_HANDOVER_NOTE.handover_by_hand
.PHONY: coordinator-handover
coordinator-handover:  ## [project] THE COORDINATOR'S HANDOVER (470 T59): writes <git common dir>/l7r-handover/<utc>.md - the owed items, what waits on the GM, the builders in flight with their briefs, the pool, the lane's batches and repairs, the queues, the knobs and the GM's messages since the session's last handover - and logs it, run by hand: a record that outlives a compaction (its Stop hold past handover-at and the /clear hand-off retired, 477 T269)   [TRANSCRIPT=<path>] [SESSION=<id>]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure handover --root "$$(git rev-parse --show-toplevel)" $(if $(TRANSCRIPT),--transcript "$(TRANSCRIPT)",) $(if $(SESSION),--session "$(SESSION)",)

where-time:     ## [project] where a feature's time went, by task: the time by bucket and the agents by kind (feature 385 T77); BY=tick books each tick-to-tick window (T115); feeds the task time breakdown (make task-time)   F=<feature> [SINCE=<ISO UTC>] [UNTIL=<ISO UTC>] [BY=tick]
	@if [ -z "$(F)" ]; then printf 'make where-time: F=<feature> is required\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure where-time "$(F)" $(if $(SINCE),--since "$(SINCE)",) $(if $(UNTIL),--until "$(UNTIL)",) $(if $(filter tick,$(BY)),--by-tick,)

set-down: export SET_DOWN_WHY = $(WHY)
# PROCESS: TASK_APPROACH_ANSWERED.set_down_waits_ruling
set-down:       ## [project] set a feature's work down, so a turn may end with tasks open (feature 385 T70); refused while an open task's part B has no arbiter ruling since (405), or while the 7-day usage is under the weekly soft cap (a goal's, where one is still armed) unless the arbiter ruled a set-down ask (GM 2026-10-23, 10-24): F=385 WHY="awaiting the GM on the cohort trend" [SET_DOWN_OK="<reason>"]
	@if [ -z "$(F)" ]; then printf 'make set-down: F=<feature> is required\n' >&2; exit 2; fi
	$(if $(SET_DOWN_OK),$(LOGESCAPE) SET_DOWN_OK "$$SET_DOWN_OK",@:)
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" set-down "$(F)"

found-list:     ## [project] a feature's open findings (found.jsonl), numbered - what is not yet filed as a task or settled (405 T29)   F=405
	@d=$$("$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" find "$(F)") && $(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record found list --feature "$$d"
found-close:    ## [project] close found.jsonl rows: FILED as a task, or SETTLED with a reason (405 T29)   F=405 ROWS=3,7 TASK=T61 | WHY="..."
	@d=$$("$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" find "$(F)") && $(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record found close --feature "$$d" --rows "$(ROWS)" $(if $(TASK),--task "$(TASK)",) $(if $(WHY),--why "$$WHY",)

task-add: export TASK_TITLE = $(TITLE)
task-add: export TASK_BENEFIT = $(BENEFIT)
task-add: export TASK_REGRESSES = $(REGRESSES)
task-add: export TASK_FILES = $(FILES)
task-add: export TASK_FOLD_INTO = $(FOLD_INTO)
# PROCESS: BUILDER_PRE_REVIEW.kind_tagged
task-add: export TASK_KIND = $(KIND)
# PROCESS: BUILDER_SCHEDULING_POLICY.priority_asked
task-add: export TASK_PRIORITY = $(PRIORITY)
task-add: export TASK_BLOCKING = $(BLOCKING)
task-add: export TASK_PROCEDURE = $(PROCEDURE)
task-add: export TASK_WAITS = $(WAITS)
# PROCESS: PLAN_REVIEWED_BEFORE_TICK.blocks_judged
task-add: export TASK_FIGURES = $(FIGURES)
task-add: export TASK_POPULATION = $(POPULATION)
task-add: export TASK_BEFORE = $(BEFORE)
task-add: export TASK_LANDS_CODE = $(LANDS_CODE)
# PROCESS: TASK_IS_ITS_OWN_FILE.long_docs_apart
task-add: export TASK_DOCS_MINUTES = $(DOCS_MINUTES)
task-add: export TASK_CLOSE_OUT = $(CLOSE_OUT)
task-add: export TASK_TYPE = $(TYPE)
task-add: export TASK_RESEARCH = $(RESEARCH)
task-add: export TASK_SORT = $(SORT)
# PROCESS: TASK_IS_ITS_OWN_FILE.speed_up_asked
task-add: export TASK_SPEEDUP = $(SPEEDUP)
# PROCESS: TASK_IS_ITS_OWN_FILE.tokens_asked
task-add: export TASK_TOKENS = $(TOKENS)
# PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.rule_named_at_filing
task-add: export TASK_RULE = $(RULE)
# PROCESS: TASK_IS_ITS_OWN_FILE.one_file_a_task
task-add:       ## [project] file a task with the next free id, as a file of its own, tasks/F385.T07.md in the feature: F=385 KIND=<kind>/<domain> TITLE="..." (its header takes TYPE="<what the work is on: Hook, Lane, ...>", asked once specs/ has its open/features/ and refused where missing, 498 T37, SORT="<the sort of work, as: changed>", by which the questions of its types' lists in docs/process/question-lists/ are written into the file, refused where missing with the sorts there are, none asked of a Speed-up or a Token-efficiency, 502 T04, S1090, SPEEDUP=no:"<why>", asked where its title or BENEFIT= speaks of time, processor or memory and TYPE= has no Speed-up, S1576, TOKENS=no:"<why>", asked where they speak of tokens or context and TYPE= has no Token-efficiency, S1816,WAITS="S118 F123.T118" and FILES=, its text SECTION=, whose own header's fields are added, a likely misspelled one warned of; make task-files lists them, 498 T06, T33) [FORM=file with no F=: a standalone task, $$(scripts/gates/l7r-gate.sh find S12)] (KIND: the kind of change it makes - structural, mechanism, local, speed or docs - and tooling or map, written [kind: <kind>/<domain>] after its leading tags; asked of every box, refused where missing, a FOLD_INTO= note excepted; make pre-review-figures counts a landed change's follow-ups by it, 477 T343) [FIGURES="<each figure the line asks for>" POPULATION="<how many there are, the share read>" BEFORE="<what waits for it>": the filing checklist that stands in place of the plan review where no code lands, asked of every measurement and KIND=docs filing, its last item (what is left) the builder's, 489 T89; one that names code in LANDS_CODE= refused] [LANDS_CODE="<what of it needs a compiler>"|none, asked of any other filing, or answered by FILES=: none files it as docs, for a builder that compiles nothing; DOCS_MINUTES=<n>: how long the part that needs none would take as a task of its own, filed apart from docs-apart-min (make tiers) on, S1539] [CLOSE_OUT=T<n>: a close-out's fix round of T<n>, held from the run list until make builder-brief CLOSE_OUT=T<n> takes it, 490 T62] [PROCEDURE=<name>: the procedure its builder runs, written [procedure: <name>] after the kind tag; a name with a docs/process/procedures/<name>.md, or one of research, implementation, tooling, documentation with none (the default runs), refused otherwise, 485 T02; process-decision-conversion's filing also names the ident's directory in its header's touches, 485 T18] [SECTION=<file with {T} for the id>] RESEARCH=sources|physical|"physical, sources"|rendering (what research the task's own work does, asked of every filing: it searches the internet for new sources, and waits while research is put off; it decides something drawn and owes the boxes; neither, work on the record and the sources it holds, S1565) [PERF=1: a performance task, its box tagged [perf] and the questions of docs/process/question-lists/speed-ups.md written into it, as TYPE="Speed-up" writes them, no SORT= asked, S1528] [BUGFIX=1: a process bugfix, its box tagged [bugfix], the scheduling policy's class, 461 FR-011] [BLOCKING=1: a defect blocking the lane, a runner or the tools every session runs, its box tagged [blocking], ranked above every class, 461 T228; a KIND=local/ or BUGFIX=1 filing is asked it, PERF=1 or BLOCKING=0 (neither), and a KIND=speed/ one is tagged [perf], 501 T23] [DETECTION=1: a task closing a gap the session found by hand, its box tagged [detection], held by no filing hold (the pause, FILINGS=on, a run list's end: it joins the run list after make prioritize's names) and ranked first after an owed repair, its filing time kept for make lane, 477 T626] PRIORITY=first|"last: <reason>"|no (whether the GM's words call it a priority, asked of every box and FOLD_INTO= note but a close-out's: first puts it at the head of make prioritize's list, last at its end, no gives no place and is refused where the title quotes him saying so, 511 T22) [BENEFIT="<n> min/day|turns/day, <source>": a performance task's expected benefit, asked of every [perf] or PERF=1 filing, its rank within the class, 461 T220; BENEFIT_OK="<reason>" for an unknown, written [benefit: unknown, GUESS]] [REGRESSES=<commit sha>|"<feature> T<n>": a defect a change caused, written [regresses: <ref>], the mark make task-time's and make feature-report's regression rate counts, 471 T18] [FILES="<paths>": the files it touches beside its title's; the feature's open tasks whose line or queue entry names the same files or crate are told as ones it could fold into, never refused, 477 T25] [FOLD_INTO=T<n>: a small finding written as a note in open task T<n>'s file, in place of a task of its own - no id, no plan section; make plan-section prints it with T<n>'s; refused only where T<n> is no open task of the feature, 477 T26; a T<n> another pool tree holds, or whose hand-in waits on its landing, is told and its note marked late, which T<n>'s tick keeps open as a box of its own, T<n><letter>, 477 T37]; make quick's checks run over what it wrote and a line they newly fail withdrawn and refused (451 T19), escape QUICK_OK="<reason>"; a title naming a lane batch's finding a task already carries refused naming that task (468 T117), escape DUPLICATE_OK="<reason>"; a title read as a trivial finding (a lint, a wording, a doc line) refused, fixed in the filer's own commit (468 T152), escape TRIVIAL_TASK_OK="<why>"
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" task-add $(if $(F),"$(F)",) $(if $(FORM),--form "$(FORM)",) $(if $(SECTION),--section "$(abspath $(SECTION))",) $(if $(findstring physical,$(RESEARCH)),--physical,) $(if $(PERF),--performance,) $(if $(BUGFIX),--bugfix,) $(if $(filter-out 0,$(BLOCKING)),--blocking,) $(if $(DETECTION),--detection,)

task-files:     ## [project] every task that is a file of its own, a line each: its id, open or closed, its title - a malformed file in its place, MALFORMED with its path and what is wrong (498 T06)   [F=<feature>, else the standalone ones and every feature's]
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" find --tasks $(if $(F),"$(F)",)

.PHONY: found-by
# PROCESS: CLOSE_OUT_RUN_BY_SCRIPT.faults_filed_not_fixed
found-by:       ## [project] the open tasks that may hold a code fault of a conversion, a line each, for its close-out: those NAMED= names and those whose line says the conversion found them, in its feature, that feature's successors or the standalone tasks, each a line of a tasks.md or a file of its own (498 T43)   F=<feature> T=T<n> [NAMED="T65,486 T3,S12"]
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" find --found-by "$(F)" "$(T)" "$(NAMED)"

# PROCESS: PLAN_REVIEWED_BEFORE_TICK.tick_held
# PROCESS: PLAN_REVIEWED_BEFORE_TICK.escape_when_held
# PROCESS: TASK_TICK_BRANCH.tick_filed_to_staging
tick: export TICK_NOTE = $(NOTE)
tick: export PLAN_REVIEW_OK := $(PLAN_REVIEW_OK)
tick:           ## [project] tick a task: F=188 T=T03 NOTE="what was verified" [BOXES=1 ticks the research boxes]; at hand-in-base staged, in the coordinator's tree, the tick and its archive move committed and filed onto staging by make file-staged's by-ref door (l7r-gate tick is l7r-gate land --tick), main and develop unmoved; refused in a builder's pool tree, naming make builder-done (486 T03)
##  F=<feature>  the feature number or slug - e.g. `188`
##  T=<task>     the task id - e.g. `T03`
##  NOTE=<text>  what was VERIFIED, which is what the tick is asserting
##  BOXES=1      also tick the three physical-research boxes (only legitimate on a `research: physical` task)
##  PLAN_REVIEW_OK=<reason>  tick although the plan has no current CLEAR review (feature 243) - recorded
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" tick "$(F)" "$(T)" --note-from-env $(if $(BOXES),--boxes,)

# PROCESS: PLAN_REVIEWED_BEFORE_TICK.reviewer_records
plan-verdict:   ## [project] {internal} record a plan review - the spec-fidelity SUBAGENT runs this; ARBITER=<trigger> applies the round arbiter's accept past the plan-round cap   F=243 FILE=<json> AS=spec-fidelity | F=<n> ARBITER=<trigger>
##  F=<feature>        the feature number or slug whose plan.md was reviewed
##  FILE=<json>        the reviewer's JSON: plan_sha256, decisions, verdict (feature 243 plan P3)
##  AS=spec-fidelity   who is recording - only the subagent may pass this, and nothing else distinguishes the shells
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" plan $(if $(ARBITER),arbiter-accept "$(F)" "$(ARBITER)",$(if $(BLOCKS),record-blocks "$(F)",$(if $(TASK),record-task "$(F)" "$(TASK)",record "$(F)")) "$(abspath $(FILE))" --as "$(or $(AS),main)")

plan-delta:     ## [project] the review a plan owes since amendment 11: only its blocks changed since their CLEAR verdict, on a lean bundle (feature 375 FR-043); a found-and-left deferral without its form refused, escape DEFER_FORM_OK="<reason>" (451 T17); the push's spec lint over the feature's every changed file beside it (451 T527)   F=<feature>
	@if [ -z "$(F)" ]; then printf 'make plan-delta: F=<feature> is required\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" plan delta "$(F)"

plan-section:   ## [project] print exactly a task's plan sections (its every own heading, a bundle heading naming it) from plan.md, or plan-done.md for an archived task; CITED=1 adds the sections they name by task id, one level - what a builder reads in place of grep or sed over the plan (451 T501)   T=<task[,task]> or T=D<n> for a plan decision's section (461 T181), or STEP=<n> (a plan's "### Step <n>" unit) or HEADING="<a heading's opening text>" for that heading's section (474 T22) [F=<feature>, default SPECIFY_FEATURE] [CITED=1]
	@if [ -z "$(or $(F),$(SPECIFY_FEATURE))" ] || [ -z "$(or $(T),$(STEP),$(HEADING))" ]; then printf 'make plan-section: T=<task[,task]> (or STEP=<n>, HEADING="<a heading'"'"'s opening text>") and F=<feature> (or SPECIFY_FEATURE) are required\n' >&2; exit 2; fi
	@: "READ UNBUILT (470 T83): a section is read, never judged, so it runs develop's shared tools build (L7R_GATE_TOOLS) where the tools are on, else the tree's own binary stale or not (L7R_GATE_STALE_OK), building only where the tree has none - its build waited ~3 min on a build slot pre-warm and make done held (474 T21's and 472 T19's builders, 2026-12-03)"
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" plan section "$(or $(F),$(SPECIFY_FEATURE))" "$(or $(T),$(if $(STEP),Step $(STEP),$(HEADING)))" $(if $(CITED),--cited,)

plan-archive:   ## [project] move a plan's finished sections (every task ticked, no review asked: the tick is the gate, 464 T141) into plan-done.md, which no review reads (feature 375 FR-044), and the ticked tasks into tasks-done.md (449 T142) - the tick does both; this runs it by hand   F=<feature>
	@if [ -z "$(F)" ]; then printf 'make plan-archive: F=<feature> is required\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" plan archive "$(F)"

archive-split:  ## [project] cut a feature's finished records into parts under specs/open/features/<feature>/archive/, with index.json and the reader's note INDEX.md: plan-done.md and tasks-done.md in parts of at most 20,000 bytes, whole task by whole task (a longer task cut at line breaks); rerunnable, a flat tail written since folded in; the tick folds plan-done.md and tasks-done.md on its own once archive/ stands or either is past 20,000 bytes   F=<feature>
	@if [ -z "$(F)" ]; then printf 'make archive-split: F=<feature> is required\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" plan split "$(F)"

request-split:  ## [project] cut a feature's request.md past the md-size bar into request/<nn>-<heading>.md parts, whole dated sections each, the GM's words never cut, request.md left the index the session appends after (477 T294); rerunnable, what was appended since moved into the next parts, staged   F=<feature>
	@if [ -z "$(F)" ]; then printf 'make request-split: F=<feature> is required\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" plan request-split "$(F)"

plan-split:     ## [project] roll a feature's plan.md past the md-size bar over: its oldest open task sections moved whole into specs/open/features/<feature>/plan/<nn>-<heading>.md parts, listed in plan.md where they stood, every plan reader (plan-section, plan-delta, decide, the tick, the push) reading them there (477 T238); rerunnable, staged   F=<feature>
	@if [ -z "$(F)" ]; then printf 'make plan-split: F=<feature> is required\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" plan plan-split "$(F)"

# PROCESS: CHECKS_DECIDE_THEN_FREEZE.silent_check_closed
check-closed:   ## [project] close the checks in flight on a page or pop-up whose agent went silent (the freeze names it)   SUBJECT=q:0105|modal:sheet/bath REASON="<why>" [AGENT=<id> a check you stopped yourself, closed though not silent]
	@if [ -z "$$SUBJECT" ] || [ -z "$$REASON" ]; then printf 'make check-closed: SUBJECT=<q:NNNN or modal:<registry>/<slug>> and REASON="<why>" are required\n' >&2; exit 2; fi
	@cd "$$(git rev-parse --show-toplevel)" && scripts/gates/l7r-gate.sh checks-close "$$SUBJECT" "$$REASON" $(if $(AGENT),"$(AGENT)",)

arbiter-bundle: ## [project] what the round arbiter reads to rule on a tripwire or a round cap: the rounds marked new/repeated/reversing, the edits, the cascade, the oscillation (feature 375)   TRIGGER=<id the guard named> [OUT=<dir>]
	@if [ -z "$(TRIGGER)" ] && [ -z "$(BATCH)" ]; then printf 'make arbiter-bundle: TRIGGER=<the trigger the refusal named>, or BATCH=1 for every owed round trigger of this feature at once (TRIGGERS=<one of them> for another feature)\n' >&2; exit 2; fi
	$(if $(MISSING_OK),$(LOGESCAPE) MISSING_OK "$$MISSING_OK",@:)
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" arbiter bundle $(if $(BATCH),--batch $(if $(TRIGGERS),--triggers "$(TRIGGERS)",),"$(TRIGGER)") --root "$$(git rev-parse --show-toplevel)" $(if $(OUT),--out "$(OUT)",) $(if $(MISSING_OK),--missing-ok "$$MISSING_OK",)

arbiter-ruled:  ## [project] {internal} record the round arbiter's ruling - the round-arbiter SUBAGENT runs this   TRIGGER=<id> FILE=<json> AS=round-arbiter  (or BATCH=1 FILE=<json> for a batch)
	@if [ -z "$(FILE)" ] || { [ -z "$(TRIGGER)" ] && [ -z "$(BATCH)" ]; }; then printf 'make arbiter-ruled: FILE= and TRIGGER= (or BATCH=1) are required\n' >&2; exit 2; fi
	@cd "$$(git rev-parse --show-toplevel)" && $(UNBUILT) scripts/gates/l7r-gate.sh arbiter $(if $(BATCH),ruled-batch,ruled "$(TRIGGER)") "$(abspath $(FILE))" --as "$(or $(AS),main)"

arbiter-nit:  ## [project] answer an accepted unit again after the wording fix its ruling asked for   TRIGGER=<id> OLD="<words>" NEW="<words>"
	@if [ -z "$(TRIGGER)" ] || [ -z "$$OLD" ] || [ -z "$$NEW" ]; then printf 'make arbiter-nit: TRIGGER=, OLD= and NEW= are required\n' >&2; exit 2; fi
	@cd "$$(git rev-parse --show-toplevel)" && $(UNBUILT) scripts/gates/l7r-gate.sh arbiter nit "$(TRIGGER)" "$$OLD" "$$NEW"

arbiter-fix-done:  ## [project] the round arbiter's tooling fix is MADE: what was built and its test (feature 379); LAND= lands its files first, TICK= ticks the task after; a fix in rust/ committed with its task takes LANDING= instead, settled as make land of that task pushes (451 T182), the task's feature named by F= or LANDING=<feature>:<Txx> (never the ruling's, unless the task is its), a task already ticked settling the fix at once, its done row naming the tick (477 T250) - a builder, who commits nothing by hand, hands it in with make builder-done ARBITER_FIX= (461 T144)   ID="<trigger> [<trigger> ...]" NOTE="<what was built>" TEST=<its test> [LAND="<the fix's files>"] [F=<feature> TICK=<Txx>] | [LANDING=<Txx>|<feature>:<Txx> FILES="<the fix's files>" F=<the task's feature>]
	@if [ -z "$(ID)" ] || [ -z "$$NOTE" ] || [ -z "$(TEST)" ]; then printf 'make arbiter-fix-done: ID=, NOTE= and TEST= are required\n' >&2; exit 2; fi
	@if [ -n "$(TICK)" ] && [ -z "$(F)" ]; then printf 'make arbiter-fix-done: TICK= ticks a task of F=<feature> - name the feature\n' >&2; exit 2; fi
	@if [ -n "$(LANDING)" ] && [ -n "$$LAND$(TICK)" ]; then printf 'make arbiter-fix-done: LANDING= settles the fix as make land F=<feature> T=$(LANDING) pushes - drop LAND= and TICK=\n' >&2; exit 2; fi
	@cd "$$(git rev-parse --show-toplevel)" && $(if $(LAND),set -f && scripts/land-tooling.sh $$LAND $(TEST) && set +f && git fetch -q origin &&,) $(UNBUILT) scripts/gates/l7r-gate.sh arbiter fix done "$(ID)" "$$NOTE" "$(TEST)"$(if $(LANDING), --landing "$(LANDING)" --files "$$FILES"$(if $(F), --feature "$(F)",),)$(if $(TICK), && $(MAKE) --no-print-directory tick F="$(F)" T="$(TICK)",)

use-feature:  ## [project] make F this tree's active feature for the hooks (.tooling/feature.json) - instead of writing the file by hand (the round arbiter on hour:396@1)   F=<feature number>
	@if [ -z "$(F)" ]; then printf 'make use-feature: F=<feature number> is required - e.g. make use-feature F=396\n' >&2; exit 2; fi
	@cd "$$(git rev-parse --show-toplevel)" && d=$$(scripts/gates/l7r-gate.sh find "$(F)") || exit 2; mkdir -p .tooling && printf '{\n  "feature_directory": "%s"\n}\n' "$$d" > .tooling/feature.json && printf 'use-feature: .tooling/feature.json names %s; export SPECIFY_FEATURE=%s\n' "$$d" "$${d##*/}"

# PROCESS: SESSION_STEPS_BACK_HOURLY.opened_past_hour
step-back:  ## [project] the feature's hourly checkpoint: open it and build the round arbiter's step-back bundle (feature 383)   [TRIGGER=hour:<f>@<n> TRANSCRIPT=<jsonl> SINCE=<ISO> UNTIL=<ISO>: replay an hour]
	@cd "$$(git rev-parse --show-toplevel)" && if [ -n "$(TRIGGER)" ]; then scripts/gates/l7r-gate.sh measure step-back "$(TRIGGER)" --root "$$(pwd)" $(if $(TRANSCRIPT),--transcript "$(TRANSCRIPT)",) $(if $(SINCE),--since "$(SINCE)",) $(if $(UNTIL),--until "$(UNTIL)",) $(if $(OUT),--out "$(OUT)",); else t=$$(scripts/gates/l7r-gate.sh reviews checkpoint open) && scripts/gates/l7r-gate.sh measure step-back "$$t" --root "$$(pwd)"; fi

# PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.asked_first
arbiter-ask: export ARBITER_WHY = $(WHY)
arbiter-ask: export ARBITER_REVIEW = $(REVIEW)
arbiter-ask:  ## [project] put a PROCESS question (a cap, a waiver, a stuck choice of route) to the round arbiter before the GM (feature 379)   SUBJECT=<short id> WHY="<the question>" [FILES="<the measurements it cites>"] [REVIEW=spec|plan|claims:<key>;<key>: an accept then stands as that review's verdict, 409; claims' since 2026-10-24] [F=<feature>: the feature it is filed and ruled under, its open fix holding that feature's ticks, where SUBJECT names none (477 T379)]
	@if [ -z "$$SUBJECT" ] || [ -z "$$ARBITER_WHY" ]; then printf 'make arbiter-ask: SUBJECT= and WHY= are required\n' >&2; exit 2; fi
	@cd "$$(git rev-parse --show-toplevel)" && $(UNBUILT) scripts/gates/l7r-gate.sh arbiter bundle --check-ask "$$ARBITER_WHY" --evidence "$(FILES)" && $(UNBUILT) scripts/gates/l7r-gate.sh arbiter ask "$$SUBJECT" "$$ARBITER_WHY" "$$ARBITER_REVIEW"$(if $(F), --feature "$(F)",) && $(UNBUILT) scripts/gates/l7r-gate.sh arbiter bundle "ask:$$SUBJECT" --root "$$(pwd)" --evidence "$(FILES)"

land-tooling:  ## [project] land the named TOOLING files on main by themselves, mid-feature (feature 379)   FILES="scripts/x.py tests/tooling/test_x.py"
	@"$$(git rev-parse --show-toplevel)/scripts/land-tooling.sh" $(FILES); rc=$$?; \
	  if [ $$rc = 0 ]; then "$$(git rev-parse --show-toplevel)/scripts/state-sync.sh" push --detach || :; fi; exit $$rc

# THE TOOLING STATE (feature 451 T258): a landing's own push made, this repository's check answers and event logs follow it to the private
# tooling-state repository, detached - the landing's exit is its own, and a failed state push is one line at the next landing.
state-push:     ## [project] push this repository's check answers, event logs and run records (.git/record-checks, .git/l7r-events, .git/l7r-records, 462 T595) to the private tooling-state repository, on the coordinator's tree's branch (coordinator, 463 T87) - what make land and make land-tooling run, detached, after their own push; never a refusal (feature 451 T258)
	@"$$(git rev-parse --show-toplevel)/scripts/state-sync.sh" push
state-restore:  ## [project] bring the check answers, event logs and run records back from the private tooling-state repository into this repository (a fresh clone, a lost container's replacement): merged, an answer by its record's utc, a log by the lines it lacks and a run record the store lacks added, nothing newer here overwritten (feature 451 T258)   [FROM=<another container's branch name>]
	@"$$(git rev-parse --show-toplevel)/scripts/state-sync.sh" restore $(FROM)
git-settings:   ## [project] set this repository's git settings once, in the config every tree shares: the committer's identity, the push setting, the merge drivers; an origin that is not GitHub's is said, never re-pointed (494 T93)
	@"$$(git rev-parse --show-toplevel)/scripts/container/setup-dev-env.sh" --git-config

arbiter-fix-declined:  ## [project] the round arbiter's tooling fix OVERHAULS a process: declined, never filed - a question for the GM owed escalation-check (features 379, 432)   ID=<trigger> REASON="<why>"
	@if [ -z "$(ID)" ] || [ -z "$$REASON" ]; then printf 'make arbiter-fix-declined: ID= and REASON= are required\n' >&2; exit 2; fi
	@cd "$$(git rev-parse --show-toplevel)" && $(UNBUILT) scripts/gates/l7r-gate.sh arbiter fix declined "$(ID)" "$$REASON"

# the switch's file as git knows it, in $f: git adds nothing past the link that docs/settings becomes once the folder is .settings/ (503 T101)
STEP_BACK_FILE = if [ -L docs/settings ]; then f=.settings/step-back.json; else f=docs/settings/step-back.json; fi
# PROCESS: SESSION_STEPS_BACK_HOURLY.switch_suspends
step-back-off:  ## [project] suspend the hourly step-back, not remove it: the hour comes due for nothing until step-back-on; the tripwire rulings stay (feature 405 T43)   REASON="..."
	@cd "$$(git rev-parse --show-toplevel)" && scripts/gates/l7r-gate.sh reviews checkpoint switch off --why "$$REASON" && $(STEP_BACK_FILE) && git add "$$f" && git commit -q -m "chore: the hourly step-back suspended - $$REASON" -- "$$f" && echo "committed $$f"
# PROCESS: SESSION_STEPS_BACK_HOURLY.switch_suspends
step-back-on:   ## [project] resume the hourly step-back (feature 405 T43)   REASON="..."
	@cd "$$(git rev-parse --show-toplevel)" && scripts/gates/l7r-gate.sh reviews checkpoint switch on --why "$$REASON" && $(STEP_BACK_FILE) && git add "$$f" && git commit -q -m "chore: the hourly step-back resumed - $$REASON" -- "$$f" && echo "committed $$f"
# THE LANDING (feature 449 T121, `ask:449-T83-scope`): `l7r-gate land`, the Rust port of `scripts/land.py`, the same in `make land`,
# `make land-batch` and `make land-stop`. The commit deleting `land.py` was the last the Python landed, run from its saved copy.
# PROCESS: LANDING_ONLY_IN_LANE.lane_tree_only
LAND_RUN = "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" land
# A LANDING'S STEPS AFTER ITS PUSH, A FEATURE AT A TIME (461 T101): the scratch sweep and the pool trees' release each take one
# feature and its tasks, and `make land` takes several features' (F="461 462" T="461:T01 462:T05"). `land_features` prints each
# feature F= names; `land_tasks <feature>` its tasks by their plain ids - of one feature, T= as written, as before.
LAND_EACH = land_features() { printf '%s' "$(F)" | tr ',' ' '; }; \
	  land_tasks() { case "$(strip $(F))" in *[\ ,]*) for t in $$(printf '%s' "$(T)" | tr ',' ' '); do case $$t in "$$1":*) printf '%s ' "$${t\#*:}";; esac; done;; *) printf '%s' "$(T)";; esac; }
# PROCESS: DISK_SWEPT_BY_AGE.landed_scratch
land: export LAND_NOTE = $(NOTE)
land: export LAND_BOXES = $(BOXES)
# PROCESS: WORK_COMPARED_WITH_DEVELOP.landing_from_main
# a landing's checks read their delta from main, and an empty base says so (rust/gate/crates/core/src/delta_base.rs)
land: export L7R_DELTA_BASE :=
# PROCESS: GATE_ASKS_FREE_DISK.asked_first
land:           ## [project] land one task or several (it ticks nothing since 486 T07: a box ticks inside its hand-in): each task's done commit carried first (make builder-done's, 451 T397; make carry kept for a carry by hand or a stopped one), then every cheap refusal together, then make done and make cohort-landing where needed (neither cohort on a counter-only delta, feature 446; no coverage run beside them, gone with the Python tests, 449 FR-001b), the push (feature 405 T33); T= takes commas or spaces (451 T18); refused before anything runs outside the landing lane's tree (the pool's lane entry), naming make builder-done and make lane-start, escape LAND_HERE_OK="<reason>" for the lane's own failure, recorded (461 T29); several features' tasks land from one gate and one push, each feature's rows and hold its own (461 T101)   F=405 T="T12 [T13]" (or T=T12,T13; several features: F="461 462" T="461:T01 462:T05") NOTE="what was verified" [BOXES=1 ticks a physical task's research boxes] [LAND_HERE_OK="<why the lane cannot>"]
	@if [ -z "$(F)" ] || { [ -z "$(T)" ] && [ -z "$$L7R_LANE_BATCH" ]; }; then printf 'make land: F=<feature> and T="<task ids>" are required (an empty T= only for a lane batch that completes nothing, 461 T262)\n' >&2; exit 2; fi
	$(DISK_FLOOR)
	@$(LAND_RUN) "$(F)" "$(T)"; rc=$$?; $(LAND_EACH); \
	  if [ $$rc = 0 ]; then for f in $$(land_features); do [ -n "$$(land_tasks "$$f")" ] || continue; "$$(git rev-parse --show-toplevel)/scripts/hooks/l7r-guard.sh" --scratch-sweep landed "$$f" "$$(git rev-parse --path-format=absolute --git-common-dir)/task-starts.jsonl" $$(land_tasks "$$f") </dev/null; done; fi; \
	  if [ $$rc = 0 ] || [ $$rc = 3 ]; then "$$(git rev-parse --show-toplevel)/scripts/state-sync.sh" push --detach || :; fi; \
	  if [ $$rc = 0 ] || [ $$rc = 3 ]; then for f in $$(land_features); do [ -n "$$(land_tasks "$$f")" ] || continue; $(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" builder-tree landed "$$f" $$(land_tasks "$$f") || printf 'make land: the landed task'"'"'s pool tree was not released (the landing stands) - make builder-tree-release T="%s"\n' "$$(land_tasks "$$f")" >&2; done; fi; \
	  $(SCRATCH_TREES); exit $$rc

# PROCESS: BUILDER_TREES_FROM_POOL.made_by_pool
# PROCESS: BUILDER_TREES_FROM_POOL.removed_by_pool
# PROCESS: WHO_MAY_WRITE_WHERE.pool_trees
# THE BUILDER POOL (feature 451 T285, the GM 2026-11-26: "whatever tooling we use to create worktrees automatically enforces and
# performs the correct behavior"): a builder's worktree is one of the repository's standing pool (.worktrees/b1..b6), so its build cache is warm (a cold
# tree's first closing checks: 14-30 minutes against about one, 2026-11-26). `rust/gate/crates/task_tree/src/builder_tree.rs`; a hand
# `git worktree add` under the main checkout's .worktrees/ (or the old shape's clones directory), and the removal of a pool tree or its cache, are refused by `builder_pool_hooks`.
.PHONY: builder-tree builder-trees builder-tree-release builder-tree-adopt builder-tree-drop
builder-tree: export DISCARD := $(DISCARD)
builder-tree:   ## [project] a builder's worktree from the repository's standing pool: a free tree brought to the coordinator's tree's HEAD and held by the task, its path printed; none free, ONE more made up to the cap (the recorded builder count, make builders-set, default 4, plus the tiers' knob tree-spare, default 3, 499 T89), said to be cold, its guard built; make land releases it (feature 451 T285); a task whose own make builder-done commit is not yet carried has it applied onto the tree uncommitted, its next done superseding the ref (461 T09), and is refused, the make carry to run printed, only where that apply does not end verified (451 T398); every handout starts the repository's memory sampler where none runs, L7R_SAMPLER=0 for none (451 T274); from phase 2's base (HAND_IN_BASE origin, the default) refused while the coordinator's tree's HEAD holds commits origin/main lacks, naming scripts/sync-with-main.sh done (461 T22, plan D13)   T=<task(s)> [F=<feature>] [DISCARD="<why a free tree's uncommitted work may go>"]
	@if [ -z "$(T)" ]; then printf 'make builder-tree: T=<task> is required\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" builder-tree take "$(T)" "$(or $(F),$(SPECIFY_FEATURE))"
builder-trees:  ## [project] the builder pool: each tree, the task holding it, since when, its build cache's size (feature 451 T285), LANDED beside a held tree whose work develop holds, with its release - scripts/sync-with-main.sh done releases such a tree after its push (461 T174) - and the lane's tree, held by lane, apart from the cap (461 T13); then each commit make builder-done kept that the coordinator's tree's HEAD does not hold yet, with its make carry (451 T394) - from phase 2's base (HAND_IN_BASE origin, the default) each that origin/main does not hold, waiting on the lane (461 T22, plan D8)
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" builder-tree list
builder-tree-release: export RELEASE_OK := $(RELEASE_OK)
builder-tree-release:  ## [project] free the pool tree a task holds, the tree and its build cache left in place - what make land does for a landed task (feature 451 T285); refused while its builder reads as at work there - a process standing in it, or a running agent's brief of the session naming it - and a tree so freed with its work still in it is held again by its own tasks past the memory and count gates (477 T554)   T=<task(s)> [F=<feature>] [RELEASE_OK="<why its builder is gone though it reads as at work>"]
	@if [ -z "$(T)" ]; then printf 'make builder-tree-release: T=<task> is required\n' >&2; exit 2; fi
	$(if $(RELEASE_OK),$(LOGESCAPE) RELEASE_OK "$$RELEASE_OK",@:)
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" builder-tree release "$(T)" "$(F)"
builder-tree-adopt:  ## [project] a builder's worktree made before the pool joins it under its own name, its build cache as warm as it was (a rename chills it: 0.1 s to 66 s, 2026-11-26; feature 451 T285); the lane's tree (L7R_LANE_TREE, else the worktree .worktrees/land under the checkout, 463) joins as the lane's, held by the reserved holder lane - no handout takes it, the cap does not count it, a T= or a second lane refused - and the runner's l7r-gate builder-tree lane brings it to origin/main at each batch's start, making it again at its path, its cache kept, when it is gone from disk (461 T13, T50)   TREE=<path> [T=<task holding it>] [F=<feature>]
	@if [ -z "$(TREE)" ]; then printf 'make builder-tree-adopt: TREE=<path> is required\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" builder-tree adopt "$(TREE)" "$(T)" "$(or $(F),$(SPECIFY_FEATURE))"
paperwork-tree:  ## [project] a paperwork dispatch's own tree (477 T656; the GM 2026-12-16: "shouldn't the orchestrator's work be able to always move forward immediately if what we're doing is just, like, filing stuff"): .worktrees/paperwork-<dispatch> made off staging's tip for ONE spec-cycle, spec-amend, verdict-apply or close-out dispatch - no pool entry, no build cache (its gate runs the kept shared build, the coordinator's tree's only where none is kept), marked in its own git directory - its path printed for the dispatch's brief as its TREE; the dispatch commits there and files by make file-staged from there, so the coordinator's tree is never shared; refused outside the develop branch layout, with no staging, for a name not one path segment, or where it stands already   FOR=<dispatch>
	@if [ -z "$(FOR)" ]; then printf 'make paperwork-tree: FOR=<dispatch> is required, e.g. FOR=spec-cycle-481\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" paperwork-tree make "$(FOR)"
paperwork-tree-drop: export REASON := $(REASON)
paperwork-tree-drop:  ## [project] a paperwork dispatch's tree removed once the dispatch has reported (477 T656): refused while it holds work staging lacks - an uncommitted path, a commit staging lacks by content, a held filing's kept ref - naming make file-staged there; REASON="<two words or more>" drops it anyway   FOR=<dispatch> [REASON="<why>"]
	@if [ -z "$(FOR)" ]; then printf 'make paperwork-tree-drop: FOR=<dispatch> is required\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" paperwork-tree drop "$(FOR)" $$REASON
paperwork-trees:  ## [project] the paperwork dispatches' trees standing (477 T656): each dispatch, its tree and since when
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" paperwork-tree list
layout-check:  ## [project] THE MIGRATION'S CHECK, which writes nothing (feature 463 T115, plan D6): for the next step of the develop branch layout's migration (STEP=trees, step 7, the default; STEP=cutover, step 8, 463 T118; STEP=park, step 12, 463 T120) every precondition with its state and, where it does not stand, its fix; every action make layout-move would take; and FR-007's four places as they stand (the lane's log by rows and SHA-256, the pool's trees, their build caches, the hand-ins in flight); exit 0 where every precondition stands, 1 where one does not   [STEP=trees|cutover|park]
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" builder-tree layout check "$(STEP)"
layout-pause:  ## [project] THE CUTOVER'S HANDOUT PAUSE (feature 463 T117, plan D7): make builder-tree refuses a new tree, naming the cutover, until make layout-unpause, so the held trees drain to free; a tree a task already holds is still handed back; a second pause keeps the first's start; a line on the pool's log
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" builder-tree pause
layout-unpause:  ## [project] the handout pause ended (feature 463 T117, plan D7; step 8's "handouts unpaused" runs it at the cutover's end): the minutes no tree was handed out said and written on the pool's log, the drain's cost; with no pause, said, exit 0
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" builder-tree unpause
builder-tree-drop: export REASON := $(REASON)
builder-tree-drop:  ## [project] the ONE way a pool tree and its build cache are removed but for the pool's own drop of a free, clean tree past the builder count (494 T61) and the layout migration's rollback (the trees step of make layout-restore), the reason on the pool's log (feature 451 T285); the lane's tree too, refused while the lane's runner lives (make lane-stop first) or a batch of its log is open (make lane-start runs it to its landing or its stop) (461 T49)   TREE=<path or bare name, b9> REASON="<two words or more>"
	@if [ -z "$(TREE)" ]; then printf 'make builder-tree-drop: TREE=<path> and REASON="<why>" are required\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" builder-tree drop "$(TREE)"
layout-move:  ## [project] THE MIGRATION'S MOVE (feature 463 T116, plan D6): refused, nothing written, while any precondition make layout-check lists does not stand; STEP=trees (step 7) makes the trees .worktrees/{coordinator,b1..b6,check,land,review,pages} off the main checkout, detached at its origin/main, a tree made already left, each named FREE in the checkout's registry (no reserved holder: the cutover's, 463 T118), and writes a layout line on the lane's log; STEP=cutover (step 8, 463 T118), run from the session clone, carries its refs and state into the main checkout, checks out .worktrees/coordinator at the clone's HEAD, reserves the registry's coordinator, lane and check and marks the clone parked-pending; STEP=park (step 12, 463 T120), run from a tree of the main checkout, parks the clone's .git and old trees under .worktrees/.parked and removes the clone   [STEP=trees|cutover|park]
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" builder-tree layout move "$(STEP)"
layout-restore:  ## [project] THE MOVE UNDONE (feature 463 T116, plan D6; step 7's rollback): STEP=trees removes the new trees, their build caches and their registry entries - refused, nothing removed, while a tree holds any path, an entry is held or the cutover's coordinator entry stands - and writes a layout line on the lane's log; STEP=cutover (step 8's rollback, 463 T119), from the clone or a tree of the main checkout, fetches back the refs the checkout moved, carries the state back, frees the reserved trees, removes the parked-pending marker and restarts the runners in the old trees; STEP=park (step 12's rollback, 463 T120) puts the parked clone and its old trees back from their record   [STEP=trees|cutover|park]
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" builder-tree layout restore "$(STEP)"

# THE MEMORY AND LOAD SAMPLER (feature 451 T274): the builder count is certified against the container's 10 GiB limit from samples,
# and on 2026-11-26 those were a shell loop the session started by hand, so the three- and four-at-once batches ran unsampled. One
# detached sampler a repository, started by every make builder-tree; `rust/gate/crates/measure_sampler/src/measure/sampler.rs`,
# `docs/process/audits/memory-sampler.md`.
.PHONY: sampler sampler-start sampler-stop sampler-report
sampler:        ## [project] the repository's memory and load sampler: running or not, its samples file's lines and size, its log's last line (feature 451 T274)
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure sampler status
sampler-start:  ## [project] start the repository's memory and load sampler, detached, where none is running (make builder-tree does at every handout): a JSON line every L7R_SAMPLE_S seconds (10) to <git common dir>/l7r-events/samples/mem-samples.jsonl - cgroup anon, memory.current, memory.peak, memory.max, memory and CPU stall, load, OOM kills, rustc processes, who holds each pool tree, the host's pressure beside this container's own and every other container's load through host-diag (461 T230; unknown, never a hang, where it cannot); after each sample the builder count make builder-next and the pool-idle guard keep filled steps itself down one while another container is busy and back up once none is, within the tiers' builders setting and two, each step on the lane's log (461 T231, docs/process/audits/builder-count-auto.md); it ends after L7R_SAMPLE_MAX_H hours (12) or past 4 MiB, and a start past that bound begins a new file (feature 451 T274)
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure sampler start
sampler-stop:   ## [project] stop the repository's memory and load sampler, its samples left in place (feature 451 T274)
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure sampler stop
sampler-report: ## [project] the samples of a window as a table, a row for each count of pool trees held and of the code builders among them (a measurement's tree compiles nothing; 461 T163): its hours, anonymous memory median / 90th / 95th / peak against memory.max, samples within 1 GiB of it and over the margin (L7R_MEM_MARGIN_GIB, 7: a GUESS knob), memory and CPU stall seconds, load against the cores, rustc max, OOM kills, hand-ins a clock hour, the pool trees' slot-wait minutes a tree-hour, the largest process outside the builds; beneath it the host's pressure against this container's own, each other container's load read through host-diag and the samples that could not read them, and the builder count's own steps (461 T230, T231); LOG= reads sample logs instead, the hand logs of 2026-11-26 too (docs/records/measurements/2026-11-26/builder-count/mem-samples-*.log), a table a file (feature 451 T274)   [SINCE=<ISO UTC>] [UNTIL=<ISO UTC>] [LOG="<file> ..."]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure sampler report $(if $(SINCE),--since "$(SINCE)",) $(if $(UNTIL),--until "$(UNTIL)",) $(if $(LOG),--log "$(LOG)",)

# THE STANDING PART OF A BUILDER'S BRIEF COMES FROM THE TOOLING (feature 451 T334, the GM 2026-11-26: "I just want to make sure that
# we're putting the instructions in the right place"): the sizing rules of scripts/container/builder-brief.md were broken five times
# on 2026-11-26 with nothing refusing. `rust/gate/crates/task_brief/src/builder_brief.rs` sizes the brief, takes the pool tree and prints the
# block; `builder_brief_hooks` refuses a builder's dispatch without the block's marker.
# PROCESS: BUILDER_BRIEF_FROM_TOOLING.sized_first
# PROCESS: BUILDER_BRIEF_FROM_TOOLING.mechanism_split
.PHONY: builder-brief
builder-brief: export SIZING_OK := $(SIZING_OK)
# PROCESS: BUILDER_SCHEDULING_POLICY.departure_refused
builder-brief: export SCHED_OK := $(SCHED_OK)
builder-brief: export REPAIR_HAND_OK := $(REPAIR_HAND_OK)
builder-brief: export HOLDER_OK := $(HOLDER_OK)
builder-brief: export BUILT_OK := $(BUILT_OK)
builder-brief: export WAITS := $(WAITS)
builder-brief: export SWEEP := $(SWEEP)
builder-brief:  ## [project] the standing block of a builder's brief, printed to paste at the brief's head: sized first (JOBS at most 3, a measurement's MEASURES at most 6, a new mechanism never one fix - each refusal naming the commands to run instead), then the task's pool tree taken as make builder-tree takes it, a bundle T=a,b briefed as one builder on the one tree held for it; its first line is the marker the builder-brief guard holds a dispatch to (feature 451 T334)   T=<task(s)> KIND=fix|measurement|build-half|closing-half [F=<feature>] [JOBS=<n>] [MEASURES=<things measured>] [CRATE="<crate dirs>"] [BLOCKS="<feature> T<n>"] [LOAD=1] [SWEEP=1, the coordinator's hint that the task reads as a sweep, printed under the block's SHAPE line (462 T599)] [ENTRY=<k>, the queue entry it serves as make builder-next prints it, logged for make builder-done (451 T313)] [REPAIR=<r>, the lane's repair entry it serves, logged for make builder-done's repair_of (461 T16); given alone, no T=, the entry's task, feature and kind are taken (477 T108)] [SIZING_OK="<why a fix whose line names a mechanism is one builder>"] [SCHED_OK="<F> T<n> past <the pick, F T<n>>: <why the pick cannot run now>", a brief that departs from docs/settings/builder-policy.txt's pick is refused naming it (461 T82)] [BUILT_OK="<why a task whose own line names its standing evidence of being built - a repair r<n> a done commit on a branch answers, a guard message key recorded PASS - is briefed anyway>", refused otherwise naming its withdrawal (477 T159)] [HOLDER_OK="<why a tree a live builder of this session holds is briefed again>", refused otherwise naming that builder (477 T489)] [WAITS="<the tasks its tasks wait on, T<n> or <feature> T<n>>", read beside a queue entry's waits= where the tree starts: a waited task only staging holds starts it at staging's tip, for a task with no queue entry (477 T169)] [CLOSE_OUT=<T<n>>, the procedure task whose close-out briefs this fix round: one task KIND=fix whose line names a round of T<n>, briefed past the scheduling policy's pick and the builder count, any other brief of it refused while its tree is held (485 T129)]
	@if [ -z "$(REPAIR)" ] && { [ -z "$(T)" ] || [ -z "$$KIND" ]; }; then printf 'make builder-brief: T=<task(s)> and KIND=fix|measurement|build-half|closing-half are required (a lane repair: REPAIR=<r<n>> alone)   [F=<feature>] [JOBS=<n>] [MEASURES=<n>] [CRATE="<crate dirs>"] [BLOCKS="<feature> T<n>"] [LOAD=1]\n' >&2; exit 2; fi
	$(if $(SIZING_OK),$(LOGESCAPE) SIZING_OK "$$SIZING_OK",@:)
	$(if $(SCHED_OK),$(LOGESCAPE) SCHED_OK "$$SCHED_OK",@:)
	$(if $(BUILT_OK),$(LOGESCAPE) BUILT_OK "$$BUILT_OK",@:)
	$(if $(HOLDER_OK),$(LOGESCAPE) HOLDER_OK "$$HOLDER_OK",@:)
	@[ -z "$${L7R_LANE_AGENT:-}" ] || export L7R_GATE_TOOLS=1; "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" builder-brief "$(T)" "$(or $(F),$(SPECIFY_FEATURE))" "$$KIND" "$(JOBS)" "$(MEASURES)" "$(CRATE)" "$(BLOCKS)" "$(LOAD)" "$(ENTRY)" "$(REPAIR)" "$(CLOSE_OUT)"

# A POOL TREE GOES TO ITS NEXT TASK AS SOON AS ITS BUILDER'S WORK IS COMMITTED (451 T394; the GM, 2026-11-27: "if our tooling
# indicates that we have spent over 2 hours blocking on the second tier then that's a HUGE problem"): the three warm trees stood
# idle 23% of an eight-hour window with the queue never short, the session working a builder's end as commit, carry, resolve,
# check, land and only then the next brief (docs/records/measurements/2026-11-27/tree-idle/results.md). MSG and GUARD are free text: the
# binary reads them from the environment, never from the recipe. `rust/gate/crates/task_brief/src/builder_done.rs`.
# A MULTI-LINE MSG ARRIVES WHOLE AS AN ARGUMENT OR EXPORTED (464 T122): 461 T194's builder ran `MSG="$(printf ...)" make
# builder-done ... MSG="$MSG"`, the shell expanding $MSG before its prefix assignment held, so make was handed an EMPTY MSG= that
# masked the environment's and refused "MSG required"; the refusal names that trap (an empty MSG= in MAKEOVERRIDES) and the export.
# PROCESS: CHECK_OUTLIVES_ITS_CALL.hand_in_followed
# HELD HOWEVER IT IS ASKED (500 T89): a hand-in run from a script file, which the last-run guard does not read, was killed with its call
# (498 T06, 500 T58, T59, 2026-12-22). The recipe puts itself under scripts/gates/last-run.sh, whose own make says it is held; the
# mark is dropped at once, since a hand-in can start the lane's runner, whose builders would inherit it.
HELD_HAND_IN = [ -n "$$L7R_HAND_IN_HELD" ] || exec bash "$$(git rev-parse --show-toplevel)/scripts/gates/last-run.sh" --from-make; unset L7R_HAND_IN_HELD
.PHONY: builder-done
builder-done:   ## [project] a builder's end in one command, the HAND-IN (feature 461 T08, l7r-gate land --hand-in): the task's pool tree (found in the registry) applied onto where work lands (the knob hand-in-base of make tiers, read from the coordinator's tree's docs/settings/switches.json by every tree since 461 T130 - origin, origin/main after a fetch, phase 2 and the default since 461 T22; clone, the coordinator's tree's HEAD, phase 1; staged, staging's tip, 461 T133, where no first pass is asked and the hand-in runs on develop's shared build, through the COORDINATOR'S TREE's launcher (L7R_GATE_TOOLS, 511 T76; that tree's own built tool where there is none), its L7R_GATE_STALE_OK; it compiles, tests and checks nothing itself: it confirms that make builder-checks answered green on exactly what the tree holds, and refuses at once, naming the command, where none did (516 T01); a HAND_IN_BASE= given here is refused, naming make tiers) by the carry's rules, uncommitted - a conflict no rule resolves left in the tree with its files named, resolved and resumed by running this again, a resume whose base moved meanwhile (other work landed) applied again onto the base as it is now before anything is committed, only what is new left to resolve (461 T146) - then the landing's first pass in its hand-in mode at origin and clone, at staged only the commit's own: the message's Decisions list, a measurement's record and its Completes: / Leaves open: account (464 T69), a repair's review again at review-tier builder (461 T136) (each refusal printed with its fixing command, nothing committed; no coverage, no gate), then committed on that base - MSG the subject, the guard-edit reason's line from GUARD=, the co-author trailer - kept on the handout's task branch task/<feature>-<tasks> (the knob hand-in-ref of make tiers at branch since 463 T159; at done-ref, the rollback, a private ref per task) and on the pool's log, the tree released, the next dispatch printed and "handed in to the lane"; refused with nothing done on an unfinished cherry-pick or merge, an unmerged path, a conflict's markers, nothing to commit, a guard file changed with no GUARD= (the re-run printed), or the task's earlier done commit not yet carried; it never lands or pushes (feature 451 T394, 461 T07); ALREADY_BUILT="<commit or evidence>" in place of MSG= closes a task its builder found already built from its own tree (468 T104): refused, nothing done, where the tree carries any change (a path or a commit since its start) or the hand-in base is off staging (the three commands by hand named), else the withdrawal written as make task-withdraw writes it (WHY the evidence) on staging's tip, committed, staging moved by the swap, no done ref, the tree freed and one line printed - the feature's last open boxes, which a withdrawal refuses, ticked in its place with the feature report written first, and a lane repair's tree (briefed REPAIR=) answered as make repair-moot answers it, nothing committed (468 T143); WAITS="<T<n> or <feature>:T<n>, a list>" in place of MSG= ends a task that must wait on another (501 T81): the wait written on its queue line on staging, moved by the swap, its work kept for its next tree, the tree freed last; refused, nothing done, for a lane repair, a base off staging, an unfinished merge or a wait on no filed task; ARBITER_FIX= hands in the round arbiter's tooling fix made inside the task - kept pending on the task as make arbiter-fix-done LANDING= keeps one, nothing asked committed, the lane's landing settling it in its tick commit (461 T144); ALSO="<T<n> ...>" names each task the hand-in built in full beside the held ones - a `Built here: T<n>` line written into the message, its own done ref on the commit and the done line's also list, so make builder-next and the pool-idle Stop pass it over, its box open until its tick (468 T161); MOVED="<file>=<the file it moved to> ..." on a resume names each file whose conflict its resolver took at the base's side whole, the change laid into the file the base moved that code to - held as a rule-resolved one, else read as the change dropped (477 T90); RULED="<trigger>" on a resume names the round arbiter's ruling (a continue or accept of the feature's, the tree's or the coordinator's) whose what names each file whose change was dropped because the base already holds it - held at the verified end, the ruling named in the message, every other check asked, so no ruled hand-in is committed by hand (477 T537); REVERTED="<sha> ..." on a resume names each revert on the base that took out the code a file's change edits, as the refusal names it - that file held at the verified end, the reverts named in the message (494 T56); ONTO_STAGING=1 in place of MSG= only brings the tree's work onto staging's tip and stops: uncommitted there, the tree still held, nothing handed in, a conflict named and left (run it again once resolved), the crates to check named (494 T56)   T=<task(s)> MSG="<the commit's subject>" [F=<feature>] [GUARD="<guard-edit reason>"] [ALSO="<T<n> ...>"] [MOVED="<file>=<to> ..."] [RULED="<trigger>"] [REVERTED="<sha> ..."] [ARBITER_FIX="<trigger(s)>" NOTE="<what was built>" TEST=<its test>] | T=<task> ALREADY_BUILT="<commit or evidence>" [F=<feature>] | T=<task(s)> WAITS="<T<n> or <feature>:T<n>>" [F=<feature>] | T=<task(s)> ONTO_STAGING=1 [F=<feature>]
	@if [ -z "$(T)" ] || { [ -z "$$MSG" ] && [ -z "$$ALREADY_BUILT" ] && [ -z "$$WAITS" ] && [ -z "$$ONTO_STAGING" ]; }; then printf 'make builder-done: T=<task(s)> and MSG="<the commit'"'"'s subject>" are required   [F=<feature>] [GUARD="<guard-edit reason>"]; a task found already built: ALREADY_BUILT="<commit or evidence>" in place of MSG=; one that must wait on another: WAITS="T<n>" in place of MSG=; only brought onto staging, nothing handed in: ONTO_STAGING=1 in place of MSG=\n' >&2; $(if $(filter MSG=,$(MAKEOVERRIDES)),printf '  MSG= was given EMPTY on make'"'"'s command line and masks an exported MSG: in MSG="$$(...)" make builder-done ... MSG="$$MSG" the shell expands $$MSG before its prefix assignment holds\n' >&2;) printf '  a multi-line MSG (the subject, a blank line, the Decisions list): export MSG="$$(printf '"'"'<subject>\\n\\nDecisions: none'"'"')", then make builder-done T=<task(s)> F=<feature> with no MSG= argument\n' >&2; exit 2; fi
	@$(HELD_HAND_IN); : "THE SWITCH RECORD'S HOME AND THE COORDINATOR FROM THE LAYOUT RESOLVER (463 T069, plan D2): l7r-gate layout, asked unbuilt (a hand-in compiles nothing) of develop's shared tools build where the tools are on (L7R_GATE_TOOLS), else of the tree's own binary (STALE_OK, NO_BUILD); no answer (no binary, or an empty one) is refused naming the build, where the old shape's answer, the common directory's parent, once stood - in the new shape that is the main checkout, whose switch record is main's, not the coordinator's (476 T54, step 11)"; \
	g="$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh"; \
	  home=$$(L7R_GATE_TOOLS=1 L7R_GATE_STALE_OK=1 L7R_GATE_NO_BUILD=1 "$$g" layout switch-home 2>/dev/null) && coord=$$(L7R_GATE_TOOLS=1 L7R_GATE_STALE_OK=1 L7R_GATE_NO_BUILD=1 "$$g" layout coordinator 2>/dev/null) && [ -n "$$home" ] && [ -n "$$coord" ] \
	    || { echo "make builder-done: the layout resolver gave no answer to 'layout switch-home' or 'layout coordinator' (asked unbuilt) - build this tree's tool with scripts/gates/l7r-gate.sh layout switch-home, then run this again; nothing was handed in" >&2; exit 1; }; \
	  if [ "$$(jq -r '."hand-in-base".state // empty' "$$home/docs/settings/switches.json" 2>/dev/null)" = staged ]; then g="$$coord/scripts/gates/l7r-gate.sh"; export L7R_GATE_STALE_OK=1 L7R_GATE_TOOLS=1; fi; : "develop's shared build (511 T76), the coordinator's own only where there is none: that one is rebuilt by nobody, so a fix to the hand-in reached no builder for hours (2026-12-23); the checks of the tree's own tools strip both"; \
	  if [ -n "$$ONTO_STAGING" ]; then MSG=; export MSG; fi; : "with no MSG a coordinator's tool older than ONTO_STAGING refuses where it would hand in"; \
	  "$$g" land --hand-in "$(T)" "$(or $(F),$(SPECIFY_FEATURE))"

# THE BUILDERS' QUEUE IS A FILE CODE READS, AND THE TOOLING NAMES THE NEXT TASK (451 T313, T395, T297; the GM, 2026-11-26: "what
# you are doing sounds like something that we want our tooling to actually enforce. Because otherwise you just have to remember to
# keep our tasks in flight"): specs/<feature>/queue.txt, one entry a line, each state computed and never typed. The format, the
# states and the overlap rule: rust/guard/shared/queue/src/builder_queue.rs; the commands: rust/gate/crates/task_brief/src/builder_queue.rs;
# the Stop refusal over them: rust/guard/builders/src/guards/pool_idle_hooks.rs. NOTE, CRATE, FILES and WAITS are free text or word
# lists: the binary reads NOTE from the environment, and the lists reach the recipe as "$$NAME".
.PHONY: queue queue-add builder-next
# PROCESS: `POOL_TREES_KEPT_BUSY.queue_file`
queue:          ## [project] the builders' queue, specs/open/features/<feature>/queue.txt (every queue of the coordinator's tree with no F=), each entry with its state computed: landed (its box ticked), built (its make builder-done commit made - the carry or the landing owed), in flight (a pool tree held for it), waiting on what, READY; a malformed line is an error naming the line (feature 451 T313, T395)   [F=<feature>]
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" queue "$(or $(F),$(SPECIFY_FEATURE))"
# PROCESS: `POOL_TREES_KEPT_BUSY.queue_file`
queue-add:      ## [project] append one entry to the feature's queue, read back through the queue's own parser before it is written, refused for a task with no box; WAITS= on an entry already open (its own tasks and kind) adds those waits to its line in place, a wait on the GM, the lane or the session going to make pool-hold ON= and to no file git tracks (498 T08), and FILES="+<path> -<path>" there adds and drops paths of its files=, the coordinator guard refusing a plain edit of queue.txt (feature 451 T313, 477 T604, 490 T60)   T=<task(s)> KIND=fix|measurement|build-half [F=<feature>] [JOBS=<1-3>] [MEASURES=<things measured>] [LOAD=1] [CRATE="<crate dirs>"] [FILES="<paths or prefixes>"] [WAITS="<T<n> <feature>:T<n> GM:<f>#<row> lane:<batch|repair> alone session>"] [NOTE="<a note>"] [PROCEDURE=<name>: the task line's [procedure: <name>], copied as procedure=<name> with none given, refused where it differs, 485 T02]
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" queue-add "$(T)" "$(or $(F),$(SPECIFY_FEATURE))" "$$KIND" "$(JOBS)" "$(MEASURES)" "$$CRATE" "$$FILES" "$$WAITS" "$(LOAD)" "$(PROCEDURE)"
# PROCESS: `POOL_TREES_KEPT_BUSY.decision_clears`
pool-hold: export POOL_HOLD_TASKS = $(TASKS)
pool-hold: export POOL_HOLD_REASON = $(REASON)
pool-hold: export POOL_HOLD_CLEAR = $(CLEAR)
pool-hold: export POOL_HOLD_UNTIL = $(UNTIL)
pool-hold: export POOL_HOLD_ON = $(ON)
pool-hold: export POOL_HOLD_FILINGS = $(FILINGS)
pool-hold: export POOL_HOLD_CATEGORY = $(CATEGORY)
pool-hold: export POOL_HOLD_RUNNING = $(RUNNING)
pool-hold:      ## [project] HOLD PICKS FOR THE GM'S GO, recorded once (pool-hold.json in the git common directory): the scheduling policy passes each held task over - make builder-next, the pool-idle Stop - said as passed with its reason, until CLEAR=1 lifts it (the named tasks, or every one) or a builder's tree is taken for it (its go given); a lane repair is held by its id, TASKS=r<n>, which also frees the memory and count room kept for it (468 T163); each pick a Stop's SCHED_OK line names is kept here too, until the pick changes (468 T163); bare, it lists the hold (feature 468 T130); FILINGS=on holds each task make task-add files as it is filed while handouts run - the pause's filing rule without the pause, so no mid-run filing blocks a Stop - until FILINGS=off (468 T146); every hold names its end, one refused with neither UNTIL= nor ON= (527 T63): UNTIL= holds the tasks until that UTC time, when the hold lifts itself (501 T51); ON= lifts it once each condition is met - the GM's question answered, the lane batch landed, the feature closed, the run list, the pause or FILINGS=on over; session ends by CLEAR=1 alone; make builder-next says each hold lifted so - and a feature named with no task, TASKS="384", is held whole (498 T08)   TASKS="<F> T<n> [T<n> ...] [<F> T<n> ...]" REASON="<why it waits, two words or more>" UNTIL=2026-12-25T00:00Z | ON="GM:<f>#<row> lane:<batch|repair> F<n> run pause filings session" | CLEAR=1 [TASKS=...] | FILINGS=on REASON="<why>" | FILINGS=off | CATEGORY="type:<type> /<domain> F<n>" REASON="<why>" [RUNNING=goes-on] | CLEAR=1 CATEGORY=... (every open task of a type, a domain or a feature, one filed later too; a builder at work hands in and is not started again, RUNNING=goes-on starts it again, S1565)
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" pool-hold
# PROCESS: BUILDER_SCHEDULING_POLICY.category_held
.PHONY: open-tasks
open-tasks:     ## [project] the open tasks counted, and a line for each category of them on hold (research while make research-deferred stands, the map's while map-work is off, those of make pool-hold CATEGORY=): how many wait, why, what lifts it, what is at work (S1565)
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" open-tasks
# PROCESS: BUILDER_SCHEDULING_POLICY.policy_record
.PHONY: feature-rank
feature-rank: export FEATURE_RANK_F = $(F)
feature-rank: export FEATURE_RANK_FORM = $(FORM)
feature-rank: export FEATURE_RANK_WORDS = $(WORDS)
feature-rank: export FEATURE_RANK_CLEAR = $(CLEAR)
feature-rank:   ## [project] WHICH FEATURE RANKS OVER THE OTHERS, kept in pool-features.txt of the git common directory and never committed: first (its every task after what blocks everything), all, floor <n> or share, on the GM's words, which its request.md keeps; CLEAR=1 takes it away; bare, it lists them (feature 498 T08)   F=<feature> FORM="first|all|floor <n>|share" WORDS="<the GM's words, dated>" | F=<feature> CLEAR=1
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" feature-rank
# PROCESS: `POOL_TREES_KEPT_BUSY.pause_silences`
pool-pause: export POOL_PAUSE_REASON = $(REASON)
pool-pause: export POOL_PAUSE_SOFT_CAP = $(SOFT_CAP)
pool-pause:     ## [project] PAUSE THE POOL while the GM has stopped the run (pool-hold.json's paused field): the pool-idle Stop says nothing, and each task make task-add files is held as it is filed (make pool-hold's hold, its reason "filed under the pool's pause"), so no filing blocks a Stop; make pool-resume ends it (feature 468 T140); SOFT_CAP=1 is the weekly soft cap's pause, its account, 7-day figure and cap read from this session's usage reading and recorded, so it lifts itself once that account's cap is raised above the figure (477 T401)   REASON="<why the run is stopped, two words or more>" | SOFT_CAP=1 [REASON=]
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" pool-pause
# PROCESS: `POOL_TREES_KEPT_BUSY.pause_silences`
pool-resume:    ## [project] END THE POOL'S PAUSE (make pool-pause) and any run list (make pool-run): the pool-idle Stop judges again by the scheduling policy; the tasks filed under either go back to the ranking, named (527 T63) (feature 468 T140, 477 T344)
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" pool-resume
# PROCESS: `POOL_TREES_KEPT_BUSY.run_list`
# PROCESS: `POOL_TREES_KEPT_BUSY.runner_dispatches`
# PROCESS: BUILDER_SCHEDULING_POLICY.follow_by_kind
pool-run: export POOL_RUN_TASKS = $(TASKS)
pool-run: export POOL_RUN_REASON = $(REASON)
pool-run: export POOL_RUN_CLEAR = $(CLEAR)
pool-run: export POOL_RUN_FOLLOW = $(FOLLOW)
pool-run:       ## [project] THE POOL'S RUN LIST (pool-hold.json's run field): make builder-next and the pool-idle Stop offer only the tasks named, in the order given (memory, overlap and owed-repair checks as ever; a listed task's own lane repairs with them), a task ticked or handed in skipped; each task filed meanwhile held as under make pool-pause but the session's own tooling or bug filing (KIND=<kind>/tooling, KIND=local/<domain>), which joins its end (477 T464); once every one is done nothing else is handed out, said, until a new list, CLEAR=1 or make pool-resume; setting it lifts a pause and the listed tasks' holds; FOLLOW=1 lets a listed task's follow-ups (filed from its builder's tree) join its end, a task's own :<n> or make tiers' run-follow-depth levels, at most run-follow-cap joined, the next one held and the run going on; at make tiers' run-dispatch=runner a list set starts the lane's runner where none lives, which takes its tasks (477 T420); bare, it lists the run; set or listed, it names each listed task passed over above the pick with why, the held tree and the path it overlaps at (494 T67) (feature 477 T344)   TASKS="<F> T<n>[:<depth>] [T<n> ...] [<F> T<n> ...]" [FOLLOW=1] [REASON="<why>"] | CLEAR=1
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" pool-run
prioritize: export PRIORITIZE_T = $(T)
prioritize: export PRIORITIZE_F = $(or $(F),$(SPECIFY_FEATURE))
prioritize: export PRIORITIZE_CLEAR = $(CLEAR)
prioritize: export PRIORITIZE_NAMED = $(NAMED)
prioritize:     ## [project] A PRIORITY THE TOOLS CARRY: the task put first with what it waits on pulled ahead of it - its line's (waits: ...), after T<n> and once T<n> lands (another feature's as <F> T<n>), its queue entry's waits=, an open line that lands before it, each with its own waits ahead, a wait with no open box said - and its open follow-ups (<task>'s follow-up) beside it; under a run list (make pool-run) at its head, the rest in order, its follow-ups filed under FOLLOW=1 joining beside it and make pool-run TASKS= keeping it at the head; with none, the scheduling policy ranks it first after an owed repair, nothing passed over, until CLEAR=1 (feature 477 T436); the list's first 8 names go first at every other wait too: their trees start at staging's tip, waiting for no promotion of their filing, and their builds take the next compiler place (511 T22); NAMED= marks a task the GM called a priority in words, moving nothing: make watchdog says it once it has neither landed nor moved for an hour, on the list or off it, held or not (511 T21)   T=<task> F=<feature> [NAMED="<the GM's words>" | CLEAR=1, its mark off and its name off the list] | CLEAR=1
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" prioritize
# PROCESS: `POOL_TREES_KEPT_BUSY.next_named`
# PROCESS: BUILDER_SCHEDULING_POLICY.one_ranking
builder-next:   ## [project] the next task to hand a pool tree, the scheduling policy's pick (docs/settings/builder-policy.txt, 461 T82: its classes, then each feature's form, over every queue, lane repair and unlisted task) among the queues' READY entries whose crates and files overlap no task holding a tree, the work no queue line names that it ranks first named before it with its make queue-add (a shared crate or path, or one under the other by whole path components; waits=alone only with no tree held), with its exact make builder-brief command (its ENTRY=, which names the entry on the done line), each READY entry passed over and why, each run list task passed over above the pick and why (494 T67), and the pool's count against the builder count (the recorded one, make builders-set, else 4, builder_queue::BUILDERS); with none, why - what make builder-done prints as its first step and the pool-idle Stop guard refuses a turn's end over (feature 451 T313, T297)   [F=<feature>]
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" builder-next "$(or $(F),$(SPECIFY_FEATURE))"
lane:           ## [project] the landing lane as it stands, computed from the pool's log, the done refs, origin/main and the lane's log (l7r-lane/lane.jsonl in the git common directory): each hand-in on the lane with its state (waiting, in batch, ejected -> repair), each open batch with its state, the last landed batch and the repairs open; reads only, no fetch (feature 461 T11); and, where they differ, the commit the running runner was built from beside origin/main's - a runner whose tree's tool moved starts again on that build before its next batch (461 T153)
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" lane status

status-line:    ## [project] the line a draft of the status line's format would give now (502 T02), nothing changed, each error named with exit 1: a misspelt field, or a fault in a state the lane is not in now; with no DRAFT the format in force, docs/settings/status-line.jinja in the coordinator's tree, which the coordinating session edits directly   [DRAFT=<file>]
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" lane segment --draft $(if $(DRAFT),"$(DRAFT)",)

lane-start:     ## [project] start the landing lane's runner, detached (l7r-gate lane --work, a session and process group of its own), one a repository by its flock on l7r-lane/lane.lock in the git common directory - a second start says the first's pid; it resumes the log's last open batch, and ends after LANE_IDLE_S (3600, a GUESS knob) with no hand-in; every hand-in starts it from phase 2's base (HAND_IN_BASE=origin) (feature 461 T12); and beside it the correctness tier's runner (l7r-gate lane --work --tier check, its lock l7r-lane/check.lock), where make tiers-init's staging and develop stand - each poll main taken into staging in its tree .worktrees/check, staging's tip frozen as a snapshot, check-tier-checks run there, develop moved to it on green, one owed line on red (461 T135); TIER=lane (validation's runner) or TIER=check (promotion's) starts that one alone (497 T86)   [TIER=lane|check] [LANE_IDLE_S=<seconds>] [LANE_POLL_S=<seconds>]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" lane start $(if $(TIER),--tier "$(TIER)",)

# PROCESS: LANE_STOPPED_BY_COMMAND.stopped_by_command
# PROCESS: LANE_STOPPED_BY_COMMAND.tier_named
lane-stop:      ## [project] stop the landing lane's runner: after the batch in flight (waited for up to 10 s, then left asked), or with NOW=1 at once - its process group ended and its stop line written, its open batch resumed at the next make lane-start (feature 461 T12); the correctness tier's runner beside it, after its snapshot in flight (461 T135); TIER=lane (validation's runner) or TIER=check (promotion's) stops that one alone, the other's check or batch untouched, and NOW=1 with no TIER stops neither: it says what each would lose and asks for the one (497 T86)   [NOW=1] [TIER=lane|check]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" lane stop $(if $(NOW),--now,) $(if $(TIER),--tier "$(TIER)",)

# PROCESS: BUILDER_STEP_WEIGHED.asked_at_promotion
# Never add this to builder-checks, builder-done or the brief: it is the check of what those cost. Develop's shared tools run it, and no
# build of the promotion tree's own stands behind them: making one held a promotion 12 minutes.
builder-steps:  ## [project] the steps every builder pays for against docs/settings/builder-steps.json, refusing one with no row, one no reader has adopted and one the GM had taken out (docs/process/builder-step-checklist.md); once a day it also tells the coordinating session each step past twice its stated minutes or memory; the correctness tier runs it at each promotion, a builder never
	@top="$$(git rev-parse --show-toplevel)"; $(UNBUILT) "$$top/scripts/gates/l7r-gate.sh" check builder-steps "$$top" --daily

builder-steps-cost: ## [project] what each step of a builder took on a day, all builders together, waits included, longest first: its minutes, the minutes its row states, the gigabyte-minutes its trees held and the ones its row states, how many times it ran   DAY=YYYY-MM-DD
	@if [ -z "$(DAY)" ]; then printf 'make builder-steps-cost: DAY=YYYY-MM-DD is required\n' >&2; exit 2; fi
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check builder-steps "$$(git rev-parse --show-toplevel)" --cost "$(DAY)"

builder-step-judged: ## [project] record the builder-step-check agent's verdict on one step's row of docs/settings/builder-steps.json, on the answers it holds now   STEP="<step>" VERDICT=adopt|refuse BY=<the agent's id>
	@if [ -z "$(STEP)" ] || [ -z "$(VERDICT)" ] || [ -z "$$BY" ]; then printf 'make builder-step-judged: STEP="<step>" VERDICT=adopt|refuse BY=<the agent id> are required\n' >&2; exit 2; fi
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check builder-steps "$$(git rev-parse --show-toplevel)" --judge "$(STEP)" "$(VERDICT)" "$$BY"

check-tier:     ## [project] the correctness tier's goal, which does nothing: its runner runs each of check-tier-checks as make check-tier <target> in its tree, so the checks' Phase lines carry make=check-tier, booked apart from blocking time (feature 461 T135, plan D20)
	@:

# PROCESS: `COORDINATOR_KEPT_AWAKE.lane_wait_running`
lane-wait:      ## [project] the coordinator's wake-up, run with run_in_background: true: SINCE 477 T548 THE WATCHDOG STEPS THIS SAME WAIT (make watchdog), the session's one wake-up, and a lane-wait beside a running watchdog is refused; blocks until the lane owes a line past l7r-lane/read-mark that asks an action (a repair entry naming the agent to dispatch, an arbiter owed, the runner dead over an open batch - said once a death, after LANE_DEAD_GRACE_S, 30, a GUESS knob), prints those lines, moves the mark and exits 0 - a landed batch, a fast-forward or a heartbeat while the lane's log moves owes nothing, wakes nothing and is said in no wake (468 T129, S1509); it also wakes, once each, when an owed item comes due since it started (470 T114), and once when a pick or next pick make builder-next offers with no builder in flight, not offered as it started, has stood LANE_OFFER_GRACE_S (600, a GUESS knob; 468 T184, T185), and once when the lane drains - no builder tree held, no batch open, staging and develop held by origin/main, no hand-in waiting, no repair open, make builder-next offering nothing - over an origin/main it was not idle over as it started, so each batch landed that empties the lane wakes it once (468 T275); no ceiling of its own; QUIET at run-dispatch=runner with a run list standing (477 T446): a line naming a repair a builder takes is held, a heartbeat or frozen-tier line held while a runner or run-list builder works the lane, each printed ahead of the next line that wakes, and no offer, served or drain wake; the prompt hook prints and marks any unread line too (feature 461 T20, D9)   [LANE_WAIT_POLL_S=<seconds>] [LANE_DEAD_GRACE_S=<seconds>]
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" lane wait

# PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`
# PROCESS: `COORDINATOR_KEPT_AWAKE.lane_wait_running`
watchdog:       ## [project] the coordinator watchdog, run with run_in_background: true (477 T398, RN-188): the session's ONE wake-up (477 T548): every LANE_WAIT_POLL_S it steps make lane-wait's own wait, the lines it wakes on said at once, and checks every LANE_WATCHDOG_S (60, a GUESS knob) the conditions the Stop hooks hold a stop over - an owed item due, a free builder tree with work offered, a tier dispatch the lane owes, origin/main stalled with no runner, open owed items with no builder, agent or task running - and the status line's own faults (511 T21: builders past their count, a tree empty or a stage with no process 10 minutes, a priority an hour unmoved; LANE_WATCHDOG_LINE_S, LANE_WATCHDOG_PRIORITY_S) - and exits naming those that hold, waking the session, only once the session's transcript has been quiet LANE_WATCHDOG_IDLE_S (60, a GUESS knob); each start, wake and stop a line of l7r-lane/watchdog.jsonl; one a clone (l7r-lane/watchdog.lock), which the pool-idle Stop reads as a wake source   [LANE_WATCHDOG_S=<seconds>] [LANE_WATCHDOG_IDLE_S=<seconds>]
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" lane watchdog

# PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`
watchdog-stop:  ## [project] the session rightly idle says why, recorded in l7r-lane/watchdog.jsonl; a running make watchdog ends at its next check, and the Stop's restart (l7r-hook Watchdog) starts none, naming the stop, until make watchdog or a soft cap set in caps.json since lifts it (477 T398, T597); the watchdog's guard (l7r-hook WatchdogGuard) is quiet for FOR minutes (10, at most 120), then wakes the session every 10 until a watchdog runs - to take up new code run make watchdog-restart instead   REASON="<why, two words or more>" [FOR=<minutes>]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" lane watchdog stop

# PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_guarded`
watchdog-restart: ## [project] the running watchdog onto the kept tools' current build in one step: it ends its watch and runs the current one in its own place, so the hook or background command that started it is still woken by it; waits until the new one holds the lock (90 s at most), and says so where none runs or none came
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" lane watchdog restart

# PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`
watchdog-report: ## [project] the coordinator watchdog's wakes judged: the share the session acted on within LANE_WATCHDOG_ACT_S (600, a GUESS knob) - an owed item closed, a builder briefed, a filing (an open box added to a tasks.md on develop or staging), or the owed dispatch made - by kind, the wakes pending and the stops recorded (477 T398)   [LANE_WATCHDOG_ACT_S=<seconds>]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" lane watchdog report

# PROCESS: `COORDINATOR_KEPT_AWAKE.slow_run_answered`
slow-run:       ## [project] a slow run's flag gone through: a figure for each question of docs/process/question-lists/slow-run.md, and with CAUSE= the flag answered (big-change refused while a crate was compiled twice), with MARK= marked later as right, a false alarm or a miss; make watchdog says an open flag again every 10 minutes and make watchdog-report counts the marks (S1639)   [RUN=<check-4027 | b2-3548992; default the last open flag>] [CAUSE=compiled-twice|big-change|mixed|waited|failed|other WHY="<what the figures show>" TASK=<id>|NO_TASK="<why none>"] [MARK=right|false-alarm|miss WHY="<how it was seen>"]
	@SLOW_RUN="$(RUN)" "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" lane watchdog slow-run

# PROCESS: STATUS_LINE_SAYS_EACH_ONCE.busy_day_said
session-turns:  ## [project] the coordinating session's turns, a row a day: what started each (the GM, a command's end, an agent's, a hook, the watchdog, another session, its own check), the tokens read and the words and lines written to the GM in turns they did not start, a day past the bar marked; then those of these turns that ended with nothing to tell, by what woke them, and how many ended in a lone mark   [DAYS=<n>, 14]
	@DAYS="$(DAYS)" "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" lane watchdog turns

# PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
screen-turns:  ## [project] the coordinating session's turns that the GM did not start and that drew a line on their screen with no news in it, one a line, then `NUMBER <so many an hour> WORK <jobs and agents that ended>`: the number of the complaint that the session is chatty (S1842)   SINCE=<utc> [UNTIL=<utc>, now]
	@SINCE="$(SINCE)" UNTIL="$(UNTIL)" "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" lane watchdog screen-turns

lane-hold:      ## [project] HOLD the landing lane for a landing by hand, recorded (l7r-lane/hold.json in the git common directory: utc, reason, who; a hold line of the lane's log): while it stands a builder's hand-in still commits and queues but starts no runner (it prints one line saying so), make lane-start starts the correctness tier's runner alone (the hold does not hold it) and says the lane's is not started (461 T184), a running runner ends after its batch in flight - the hold asks that stop itself, no make lane-stop beside it (NOW=1 there still ends the batch at once) - make lane shows it first, make lane-wait calls nothing of it a fault and wakes once where a hand-in or an open batch has waited under it LANE_HOLD_STALE_S, the coordinator's next prompt names it in one line, once until another hold stands, it is released or the context is compacted (clone-sync, 468 T107), and the pool-idle Stop guard holds the coordinator's first Stop once the hold is due - hand-ins waiting under it LANE_HOLD_STALE_S (1800) or it DELIBERATE_STOP_REMIND_S old (7200), both GUESS knobs - said once a hold, no escape (477 T750); a second hold is refused and the first stands (feature 461 T152); WIND_DOWN=1 WINDS THE LANE DOWN (477 T751), as does any hold standing under make pool-pause: the runner parks its batch in flight before its next gate attempt (a park line, the batch left open, its stop the hold's) and starts no fix-up or run-list builder (the fix-up's owed line names the brief to run after the release), and make lane-release resumes it   REASON="<why, two words or more>" [WHO="<who holds it; default the tree it is run in>"] [WIND_DOWN=1]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" lane hold

repair-moot:    ## [project] CLOSE A LANE REPAIR WHOSE CHANGE IS ALREADY ON origin/main, nothing built (feature 464 T97): each change of the entry found on origin/main as the repository last fetched it, else on staging alone (468 T53: a change put back there by hand, the evidence's `on` saying which) - itself or a commit of its git patch-id (464 T73's matching) - with at least 0.75 of the code lines it adds outside the record (specs/, the review ledger) standing in main's copy of their files (SURVIVES, a GUESS knob: under the staged setting an ejected change and its revert are both in main's ancestry, so the patch alone passes a change only reverted); a why-main entry by the commits it names being ancestors of origin/main (the bisection's red merge by a green correctness run holding it after the filing alone, on main or not, 470 T71); then one moot line of the pool's log (repair_of, the reason, the evidence), which the queue reads as the entry answered and make tick reads as its ejected tasks free to tick; refused, nothing written, without a reason of two words, for an entry not open, a batch's fix-up while its batch runs (one whose batch ended is moot on that alone, its done refs parked at refs/l7r/fixup-ended/<batch>, 468 T62), an arbiter's repair whose ruling is not every unit accept: or a continue: saying no repair or no code change (a process-fault, a continue asking work of the change, or none; 468 T52), or a change not on main - naming what is missing; C=<an ejected change> in place of R= answers the correctness tier's wait on that change itself (a moot line naming it, change_of; 470 T64: a change the tripwire held names no repair), closing no repair entry, refused for a change the lane has not ejected or one already so answered; BY=<a hand-in's commit> beside R= closes a round arbiter's repair whose ruling's route that named hand-in carried out (477 T166, r359) - one hand-in done line naming it, not an ejected change, handed in after the change's first eject, on origin/main or staging by patch-id - its moot line carried_by that commit, refused naming what is missing; RULING=ask:<trigger> beside R= closes a repair the round arbiter ruled moot (477 T532, r521: its rule on staging in other code, no patch-id) - the ruling read in this tree and the coordinator's, a continue or accept whose why or what names the repair and the word moot - its moot line naming the ruling, refused naming what is missing   R=<repair id> [BY=<hand-in commit> | RULING=ask:<trigger>] | C=<change sha> REASON="<why it is moot>"
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" lane moot

lane-release:   ## [project] lift make lane-hold's hold (a release line of the lane's log) and, from phase 2's base, start the runner where a hand-in waits or a batch is open - the hand-ins queued under the hold started none; with no hold it says so (feature 461 T152)
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" lane release

lane-end:       ## [project] END AN OPEN BATCH of the landing lane on the round arbiter's ruling, nothing landed and nothing ejected (feature 464 T44): its landed line written as the runner's own end writes one (landed empty, its runs and minutes, ended: by, reason, ruling) and one owed line, refs/l7r/batch/<id> deleted, the done refs kept, its fix-up (one that arrived) carried onto staging by its delta alone at hand-in-base staged, else kept at refs/l7r/fixup-ended/<id> and named with why in the owed line (464 T69) - every reader of the lane's log then reads the batch ended and its hand-ins waiting, its fix-up's repair entry closed, and develop's next snapshot forms a new batch; refused, nothing written, without a REASON naming an ask:<trigger> that a feature's ruling (this tree's or the coordinator's tree's) rules on and that names the batch, while the lane's runner lives (make lane-stop NOW=1 TIER=lane first), or for a batch not open   BATCH=<id> REASON="<why, naming the ruling: ask:<trigger>>"
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" lane end

lane-eject:     ## [project] EJECT ONE CHANGE OF AN OPEN SNAPSHOT BATCH on the round arbiter's ruling (feature 477 T146; lane-292, 2026-12-07, ended and formed again by hand for want of it): one eject-asked line of the lane's log, and at the runner's next run of the batch, before its gate, the change reverted on staging and the candidate and filed as the ruling's repair (fix, why arbiter, its units the ruling's, its attempt the trigger), the rest run; refused, nothing written, without a REASON naming an ask:<trigger> that a feature's ruling (this tree's or the coordinator's tree's) rules on and that names the batch and one of the change's tasks, while the lane's runner lives (make lane-stop NOW=1 first), for a batch not open or not a snapshot's, or a change it does not hold, already ejected or already asked   BATCH=<id> C=<change> REASON="<why, naming the ruling: ask:<trigger>>"
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" lane eject

# PROCESS: `POOL_TREES_KEPT_BUSY.runner_dispatches`
restart-override: ## [project] RESTART A RUN-LIST TASK OVER ITS RESTART REVIEW (feature 489 T98): past the runner's own two restarts a fresh restart-review agent says CONTINUE, SPLIT or STOP, and any but a CONTINUE wakes the session with its tree held; this records the session's reason and the lane's runner briefs the task again in that tree at its next sweep; refused, nothing written, with no review of the task, its review still running, the task restarted since or its tree no longer its own   T=<task, or its repair's r<n>> F=<feature> REASON="<why it should go on>"
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" lane restart-override

run-stop:       ## [project] STOP THE RUNNER'S BUILDER OF A RUN-LIST TASK (feature 494 T49): its task held for REASON until what ON= or UNTIL= names (make pool-hold's hold), its processes ended, the stop logged as the session's (the runner wakes no one for it, never resumes it and counts no attempt to a restart review), and its tree freed where git status lists no change, else left held with the command that frees it; refused, nothing written, where no run-list builder of the task is at work, its hand-in is under way or its tree is no longer its task's   T=<task, or its repair's r<n>> F=<feature> REASON="<why it is stopped>" ON="<conditions>" | UNTIL=<UTC time>
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" lane run-stop

restart-reviews: ## [project] COUNT THE RESTART REVIEWS (feature 489 T98): how many gave each verdict (CONTINUE, SPLIT, STOP, none) and how many the session overrode, then each with its reasons, oldest first
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" lane restart-reviews

tier-carry:     ## [project] CARRY THE CORRECTNESS TIER PAST A COMMIT on the round arbiter's ruling (feature 477 T500; ask:tier-dcd61d460b-stuck said carry the tier on dcd61d460b's head and no target did, check-2527 to check-2536 re-running the same cut): one carried-past line of the tier's, and from its next step a snapshot a waiting hand-in would cut at or before that commit runs whole, to staging's tip; refused, nothing written, without a REASON naming an ask:<trigger> that a feature's ruling (this tree's or the coordinator's tree's) rules on and that names the commit's short sha, for a commit not on staging over develop, or one already carried past   C=<commit> REASON="<why, naming the ruling: ask:<trigger>>"
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" lane tier-carry

develop-fix:    ## [project] PUT A FIX THAT STANDS ON STAGING ONTO DEVELOP AT ONCE where its fault turns promotion's batches red for no change's fault, a chance test above all (feature 526 T42; the GM 2026-12-24: "can we expedite getting the changes actually on to develop when they are critical showstopper bugs"): the fix picked alone onto develop in a scratch tree, the tests of CRATE= run there afresh and then promotion's own checks, all at the critical compile place, promotion going on meanwhile; then promotion's runner stopped at once, staging and develop moved, and the runner started again; one develop-fix line of the lane's log; refused, nothing moved, where a check is red, BATCH= names a snapshot with no red run, or the commit is not on staging, was ejected there, is on develop already or does not apply without changes ahead of it   C=<the fix's commit on staging> BATCH="<check-n> ..." CRATE="<crate dir> ..." REASON="<why the red is no change's fault>"
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" lane develop-fix

tier-review:    ## [project] the tier review of a batch at the tier review-tier names (feature 464 T06; FR-012 as amended 2026-11-28): DO=bundle writes l7r-lane/reviews/<batch>.md in the git common directory - the class rubric and the reply's form, then each change's feature and tasks, its Decisions: list and its diff - and names the ONE spec-fidelity dispatch over it; DO=record records the reply's findings in l7r-lane/findings.jsonl, each with its class (edge, redo, interface, scope, prose), dependent and occurred, a reply with any finding unclassified refused whole, and an edge finding carried there as a task tied to its commit, holding nothing (468 T165, a trial), a prose finding fixed in place while the trial's guard reads tripped (review f239); DO=fixed COMMIT= bundles the fix-up check (l7r-lane/reviews/<batch>-fixup.md: the open findings, then the fix-up's Decisions list and diff) and names its ONE dispatch, exit 3, and with REPLY= records that check - each open finding ANSWERED or OPEN, an OPEN one still red (feature 464 T28), and each finding on the fix-up's own commit stops: yes|no - yes only for a wrong outcome on main, red; the batch green where every such finding is stops: no, each then filed as a task (464 T64, the round arbiter's ask:lane-24-fixup); DO=state says owed (exit 3), red with its units (exit 1) or green (exit 0) - main moves only on green; DO=reply OUTPUT=<the reviewer's output_file> REPLY=<file> waits up to 160 s a call for the reviewer's final reply and saves it whole, exit 3 while owed - the tier-cycle's wait in its own turn (468 T26); the commits are the batch line's changes unless COMMITS= names them   DO=bundle|record|fixed|state|reply BATCH=<id> [REPLY=<file>] [COMMIT=<sha>] [COMMITS="<sha> ..."] [OUTPUT=<file>]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" lane review $(DO) $(if $(filter reply,$(DO)),$(OUTPUT) $(REPLY),$(BATCH)) $(if $(filter record,$(DO)),$(REPLY),) $(if $(filter fixed,$(DO)),$(COMMIT) $(REPLY),) $(if $(filter bundle record,$(DO)),$(COMMITS),)

tier-findings:  ## [project] the tier review's findings a class at a time - findings, how many a dependent had to change for, how many had occurred before the fix - over l7r-lane/findings.jsonl, the process reviewer's figures, never a bare count (feature 464 T06)
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure tier-findings

# PROCESS: SPEC_AMENDMENT_ONE_CYCLE.earlier_reply_skipped
wait-reply:     ## [project] a dispatching agent's wait for its agent's reply in its own turn (468 T33): a nested Agent dispatch is always asynchronous, so the dispatcher (spec-cycle) runs this in the same turn - it waits up to 160 s a call for the agent's FINAL message in FORM (verdict: a VERDICT: line; spec-fidelity: a line opening FAITHFUL, CHANGES REQUIRED or NOT-REVIEWABLE; spec-amend: a COMMIT: or NOT SETTLED: line; plan-review, a builder's plan review, 477 T407: a line opening CLEAR or BLOCKED; the close-out cycle's, 485 T56: process-format, process-drift, claims-triage, round-arbiter, decision-quiz, builder - each its agent's own reply line), an interim stop never counted, saves it whole to REPLY, exit 0; exit 3 while owed - run it again; PRIOR, for an agent resumed by SendMessage (477 T390), the reply saved for its previous prompt, which is then no reply   FORM=verdict|spec-fidelity|spec-amend|plan-review|process-format|process-drift|claims-triage|round-arbiter|decision-quiz|builder OUTPUT=<the launch's output_file> REPLY=<file> [PRIOR=<file>]
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" reviews wait-reply "$(FORM)" "$(OUTPUT)" "$(REPLY)" $(if $(PRIOR),"$(PRIOR)",)

# PROCESS: REVIEWER_NOTE_NEVER_LOST.coverage_judged_when_asked
coverage-bundle: ## [project] the process reviewer's adversarial coverage check, its bundles (479 T04, plan D7): for each COVERED item of docs/process/coverage.jsonl (or those IDS names, each COVERED; a split passage judged through its children), its original words whole - a passage's block and the session's text kept with it - and every file of each ident directory its by names (docs/process/<IDENT>/, each once a bundle), 8 items a bundle under l7r-coverage/<stamp>/ of the git common directory, one coverage-check dispatch line a bundle, dispatched at once as a wave; informal, read by no gate; "0 COVERED items" while none is   [IDS="RN-001,RN-002"]
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" reviews coverage-bundle $(if $(IDS),--ids "$(IDS)",)

coverage-checked: ## [project] record a coverage-check reply (479 T04, plan D7): each ruling one line of docs/process/coverage-rulings.jsonl - id CR-<n> (one past the file's highest, never reused), item, idents, ruling, why, concerns, date, ledger_commit - against the bundle its BUNDLE line names; a reply missing an item or naming one not asked, a ruling outside CAPTURED, PARTIAL and MISSED, a PARTIAL saying neither SPLIT: DISTINCT nor SPLIT: ONE, or a concern not quoted from the item's words refused whole, nothing written   FILE=<the agent's reply, saved whole>
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" reviews coverage-checked "$(FILE)"

# PROCESS: COVERAGE_FLOOR_FULL.exempt_record
coverage-exempt: ## [tests] the engine files the Rust port replaces, exempt from the coverage floor (docs/settings/coverage-exempt.json; feature 448, the GM 2026-11-02); PRUNE=1 drops the stale entries   [PRUNE=1]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" coverage-exempt list $(if $(PRUNE),--prune,)


# THE TWO BRANCHES OF THE TOOLS (461 T131, plan D16): refs/heads/staging and refs/heads/develop, never checked out, moved only forward
# and only by the tools' compare-and-swap (rust/gate/crates/land_base/src/branches.rs); the local refs are the truth.
tiers-init:      ## [project] make the two branches of the tools, refs/heads/staging and refs/heads/develop, at origin/main after a fetch - a no-op where they stand, one line a ref saying which (feature 461 T131, FR-012); refused where the fetch fails or origin holds no main
	@$(LAND_RUN) --tiers-init

file-staged:     ## [project] the coordinator's filing under the tiers (feature 464 T61; the GM 2026-11-29, evening: "Why not file tasks in develop?"): at hand-in-base staged, in the coordinator's tree, its tracked changes to the coordinator's own files (tasks.md, request.md, the reviewer notes, the review ledger, a feature's report.md and its report/ parts new or changed, 462 T630) and the paths FILES names committed on its HEAD as MSG, any other changed path - another agent's draft - left alone and named (462 T626), then that HEAD brought under refs/heads/staging BY REF in a scratch tree by the swap - a fast-forward, or merged onto the tip a hand-in moved by the taking of main's rules, a lost swap done again - the coordinator's tree never checked out, merged or reset (477 T355: a spec-cycle committing there is never moved off its commit; a held filing's place beside the tip kept as the tree's ref refs/worktree/l7r-file-staged-kept), main never touched; the correctness tier promotes it to develop, its runner started by the filing as a hand-in starts it (468 T184). Refused, nothing done, at origin or clone (scripts/sync-with-main.sh done, as before), in a linked tree but a paperwork dispatch's (make paperwork-tree, 477 T656), on unfinished work, with changes and no MSG, or while a check pass tied to no open task and older than a day has no ledger row (502 T71; LEDGER_ROWS_OK="<reason>"); a merge no rule finishes stops, staging unmoved, naming the hand merge; COMMITTED=1 files the coordinator's tree's HEAD alone, committing nothing and leaving every uncommitted change as it stands (the tier-cycle's own commits, 468 T117)   MSG="<the commit's subject>" [FILES="<paths>"] | COMMITTED=1
	@MSG="$$MSG" FILES="$(FILES)" COMMITTED="$(COMMITTED)" $(LAND_RUN) --file-staged

# PROCESS: PAGES_TREE_FILED_AT_QUEUE_END.own_door
file-pages:     ## [project] each pages tree with no queue running (pages, pages2, pages3; 501 T97) filed onto staging by hand, its page-session queue's end run again (477 T147): l7r-gate land --file-pages in that tree, wherever this is run - its HEAD filed, nothing committed, the tree synced to staging's tip; a tree whose runner's mark (page-queue.running in the tree's own git directory) names a live queue is named and left, its queue's own end filing it (477 T154), and with no tree idle nothing is done, exit 2 - as after a stopped filing merged by hand there, which make file-staged refuses
	@gate="$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh"; idle=$$("$$gate" page-session --idle) || exit 2; rc=0; for t in $$idle; do echo "file-pages: $$t"; (cd "$$t" && "$$gate" land --file-pages) || rc=$$?; done; exit $$rc

# PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.carried_by_command
# A BUILDER'S WORK REACHES THIS TREE BY ONE COMMAND (451 T292): three landings ran over a hand cherry-pick left unfinished on a
# conflict (451 T235, T262, T270), which `make land` now refuses; this carries the commit, keeps both sides of the conflicts every
# parallel carry-over met (a tasks.md list line each side added), stops on any other, and verifies its end.
carry:           ## [project] carry a builder worktree's HEAD commit (or COMMIT=) into this tree by cherry-pick: both sides kept where each only added a specs/?*/features/*/tasks.md list line (a filed task's box whole, 451 T289; a bare open box given back the lines a side holds under it), a specs/?*/features/*/plan.md whose only conflicts are sections one side archived (the other's edit put into the archive part), a file a tool writes under keys by its keys, and a file of git's `union` merge with both sides' rows; any other conflict stopped (527 T57; a hand-in and a filing resolve more kinds, listed at the head of rust/gate/crates/land_carry/src/carry.rs) with the files and the next command; ends verified - nothing in progress, unmerged or staged, the commit's non-spec files in HEAD - its last line naming each file resolved and its rule (451 T292); COMMIT= alone carries a commit this repository's own objects hold, as make builder-done keeps one, and the ref it was kept under is deleted at the carry's verified end, an empty pick's too (451 T397), where the carry runs in the coordinator's tree - in any other tree it is kept (451 T404)   FROM=<builder's worktree> [COMMIT=<sha>] | COMMIT=<sha>
	@if [ -z "$(FROM)" ] && [ -z "$(COMMIT)" ]; then printf 'make carry: FROM=<the builder worktree> is required   [COMMIT=<sha>; its HEAD otherwise] - or COMMIT=<sha> alone, a commit this repository holds (make builder-trees lists the done commits)\n' >&2; exit 2; fi
	@$(LAND_RUN) --carry "$(if $(FROM),$(abspath $(FROM)))" $(COMMIT)

carry-stacked:   ## [project] apply one change onto this tree uncommitted and stacked over what an earlier apply left staged (the no-commit carry, `land --carry --no-commit --stacked`) - each line of an integrate repair's rest file (461 T102), through make so the make-only guard lets it run   COMMIT=<sha>
	@if [ -z "$(COMMIT)" ]; then printf 'make carry-stacked: COMMIT=<sha> is required - the change to apply stacked (a line of the rest file the repair brief names)\n' >&2; exit 2; fi
	@$(LAND_RUN) --carry --no-commit --stacked "" $(COMMIT)

land-stop:       ## [project] stop this tree's running `make land` cleanly - its gate and cohort stop with it (405 T90)
	@$(LAND_RUN) --stop

land-batch: export LAND_NOTE = $(NOTE)
land-batch:     ## [project] the same command as make land (feature 385 T117's name, kept), refused outside the landing lane's tree as it is (461 T29)   F=385 T="T106 T108" NOTE="what was verified"
	@if [ -z "$(F)" ] || [ -z "$(T)" ]; then printf 'make land-batch: F=<feature> and T="<task ids>" are required\n' >&2; exit 2; fi
	@$(LAND_RUN) "$(F)" "$(T)"; rc=$$?; \
	  if [ $$rc = 0 ] || [ $$rc = 3 ]; then $(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" builder-tree landed "$(F)" $(T) || printf 'make land-batch: the landed tasks'"'"' pool trees were not released (the landing stands) - make builder-tree-release T="$(T)"\n' >&2; fi; \
	  exit $$rc

phase-read:     ## [project] let ONE of a started phase task's held old-code files be read for ten minutes (to replace the stage's thin Python function, say), the reason logged - the phase-source guard's escape for the Read tool (feature 444)   FILE=<path> WHY="<reason>"
	@if [ -z "$(FILE)" ] || [ -z "$$WHY" ]; then printf 'make phase-read: FILE=<path> and WHY="<reason>" are required\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" phase-read allow "$(FILE)" "$$WHY"

# PROCESS: BUILDER_SCHEDULING_POLICY.departure_refused
task-start: export SCHED_OK := $(SCHED_OK)
task-start:     ## [project] name the task you are starting, so its checks wait for its decisions' verdict; a phase task's old code is held from reading until it is ticked (features 375, 444); refused while the scheduling policy's class pick (docs/settings/builder-policy.txt: open performance or [bugfix] work of any feature, 461 T104) ranks above the task, naming it, escape SCHED_OK="<F> T<n> past <the pick>: <why it cannot run now>" (or its older name PERF_LATER_OK), recorded by the tool; T=a,b,c starts a bundle under its first task (451 T141)   F=375 T=T13 (or T=T13,T14,T15)
	@if [ -z "$(F)" ] || [ -z "$(T)" ]; then printf 'make task-start: F=<feature> and T=<task id> are required\n' >&2; exit 2; fi
	$(if $(HOLD_OK),$(LOGESCAPE) HOLD_OK "$$HOLD_OK",@:)
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" task-start "$(F)" "$(T)"

task-unstart:   ## [project] undo a make task-start made by mistake in THIS tree: its mark removed and an unstart row logged, which every reader of the start log takes with its start as no start; another tree's mark refused, naming the command to run there; a bundle goes whole under its first task (451 T359)   F=451 T=T13
	@if [ -z "$(F)" ] || [ -z "$(T)" ]; then printf 'make task-unstart: F=<feature> and T=<task id> are required\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" task-unstart "$(F)" "$(T)"

task-withdraw: export TASK_WHY = $(WHY)
task-withdraw:  ## [project] close a filed task found to be a duplicate or no defect, with no landing: its box ticked with ' Withdrawn <date>: <why>' appended, its UNFILLED plan stub removed, who and why in the feature's event log; nothing committed, the changed paths printed; refused, all reasons together, for a task started in any tree, already ticked, with a filled or reviewed plan section, with a commit of its own since origin/main, or the feature's last open box (451 T359)   F=451 T="T322 T323" WHY="<two words or more>"
	@if [ -z "$(F)" ] || [ -z "$(T)" ]; then printf 'make task-withdraw: F=<feature>, T=<task id(s)> and WHY="<reason>" are required\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" task-withdraw "$(F)" "$(T)"

specs-move:    ## [project] the one move of specs/ to open/ and closed/ (498 T12): each feature to the folder of its state, each open task a file of its own, the lane follow-ups' and task procedures' open tasks standalone ones, references by path made numbers, the refs.json of each process ident that a moved file touches written again (498 T40), as the page of make targets is; left staged, nothing committed; DRY=1 makes it in a throwaway clone and prints the counts, each old reference that finds no file, and what would stop it, which a real run asks first; TYPES=<file> gives the types no sign fits, `<feature> T<n><tab><types>` a line; QUIET=1 says whether this is a quiet moment for it, each condition with the command that brings it about; PUT=1 puts the commit made of it onto staging and develop at once, refused where the moment is not quiet or staging went on; UNDO=1 takes the features back to specs/, every task left as it stands, to be committed and put the same way (498 T20)
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" $(if $(QUIET),lane specs-move quiet,$(if $(PUT),lane specs-move put,specs-move $(if $(UNDO),--undo,$(if $(DRY),--dry-run,) $(if $(TYPES),--types "$(TYPES)",))))
	$(if $(DRY)$(QUIET)$(PUT),,@top="$$(git rev-parse --show-toplevel)"; "$$top/scripts/gates/l7r-gate.sh" check process-idents --refresh-work HEAD "$$top" && "$$top/scripts/gates/l7r-gate.sh" make-docs "$$top" --write && git -C "$$top" add -- docs/process docs/generated)

# PROCESS: FEATURE_TASK_CAP.moved_only_at_close, FEATURE_TASK_CAP.one_task_moved
task-move:      ## [project] with T=, one named task moved from a feature to the standalone tasks, from them into a feature, or between two features, none closed: its file, reviews, holds, queue entry and run-list place carried, the waits that name it renamed, specs/task-map.tsv written, nothing committed (S1522)   T=T07 F=483 TO=standalone, T=S12 TO=483; without T=, close out a feature the GM asks to close (one at its cap stays open, 494 T99): its open tasks carried into its successors in the lane's order, each renumbered with its line and plan section or its own file, its review record, queue entry, run-list place and holds, each successor filled to min(TASK_FILL, TASK_CAP - 1) and further ones claimed, every old box ticked 'Withdrawn <date>: moved to <new>', specs/task-map.tsv written; nothing committed (489 T05)   F=477 [TO="489 ..."]
	@if [ -n "$(T)" ] && [ -z "$(TO)" ]; then printf 'make task-move: T=<task> wants TO=<feature or standalone>, and F=<its feature> unless it is a standalone task\n' >&2; exit 2; fi
	@if [ -z "$(F)$(T)" ]; then printf 'make task-move: F=<closing feature> is required, and TO="<successor> ..." (TO=standalone, a general feature after make specs-move) where its spec names no **Successors**: line\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" task-move $(if $(T),--one "$(T)" "$(or $(F),standalone)" "$(TO)","$(F)" $(if $(TO),"$(TO)",))

# PROCESS: BUILDER_SCHEDULING_POLICY.ruled_priority_given_unasked
task-tag:       ## [project] rank an EXISTING open box in the scheduling policy's class: its `[blocking]` (ranked above every class, its hand-in landed by the direct route) or `[bugfix]` tag written among its leading tags, as make task-add's BLOCKING=1 and BUGFIX=1 write a new one; an already tagged box left alone; a ticked or missing box refused, naming make task-add; nothing committed (461 T236)   F=461 T=T236 TAG=blocking|bugfix
	@if [ -z "$(F)" ] || [ -z "$(T)" ] || [ -z "$(TAG)" ]; then printf 'make task-tag: F=<feature>, T=<task id> and TAG=blocking|bugfix are required\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" task-tag "$(F)" "$(T)" "$(TAG)"

approach-withdraw: export APPROACH_WHY = $(WHY)
# PROCESS: TASK_APPROACH_ANSWERED.misfiled_withdrawn
approach-withdraw: ## [project] withdraw a part B owing a misfiled round arbiter's ruling charged: the one row of approach-owed.json in the repository's common git directory named by feature, task and trigger removed, the reason recorded in the guard log and .git/l7r-records/bypass-log/; refused for no such row, a trigger no ruling owes, or a ruling that still stands for the task (its tasks name it, or an hour ruling of that feature) (461 T87)   F=462 T=T22 TRIGGER="red-gate@2026-11-28T03:47:58Z" WHY="<two words or more>"
	@if [ -z "$(F)" ] || [ -z "$(T)" ] || [ -z "$(TRIGGER)" ]; then printf 'make approach-withdraw: F=<feature>, T=<task id>, TRIGGER="<trigger>" and WHY="<reason>" are required\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" plan approach withdraw "$(F)" "$(T)" "$(TRIGGER)"

decide:         ## [project] the spec-fidelity dispatch that rules on one task's plan section before its checks (feature 375); a found-and-left deferral without its reason, filed task and order, or naming no open task, refused, escape DEFER_FORM_OK="<reason>" (451 T17); T=a,b,c decides a bundle's one section in one dispatch (451 T141); the push's spec lint over the feature's every changed file beside it (451 T527)   F=375 T=T13 (or T=T13,T14,T15)
	@if [ -z "$(F)" ] || [ -z "$(T)" ]; then printf 'make decide: F=<feature> and T=<task id> are required\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" plan decide "$(F)" "$(T)"

# PROCESS: PLAN_REVIEWED_BEFORE_TICK.reviewer_records
procedure-close: ## [project] record a procedure task's close-out as the plan review's verdict is (485 T04, plan D6): its process-format verdict and claims triage checked (no decision quiz, 485 T130), its row written into the plan review's record, outside git; no escape but a round arbiter's accept naming the task, which waives the scope refusals of the files it names (485 T31)   F=485 T=T12 FORMAT=<verdict file> TRIAGE=<claims-triaged reply> [RULED=<trigger>]
	@if [ -z "$(F)" ] || [ -z "$(T)" ] || [ -z "$(FORMAT)" ] || [ -z "$(TRIAGE)" ]; then printf 'make procedure-close: F=, T=, FORMAT= and TRIAGE= are required\n' >&2; exit 2; fi
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" plan procedure-close "$(F)" "$(T)" "$(abspath $(FORMAT))" "$(abspath $(TRIAGE))" $(if $(RULED),"$(RULED)")

procedure-take: ## [project] the close-out's tree takes the task it closes (485 T76): a pool tree it runs in held first, as make procedure-hold does (500 T06); where the tree (the coordinator's) lacks a commit carrying the task that staging holds, staging's tip taken in by scripts/take-tip.sh, its uncommitted edits kept or the take refused, nothing moved; a commit carrying the task that staging lacks named, not taken - the close-out cycle's first step   F=485 T=T57
	@if [ -z "$(F)" ] || [ -z "$(T)" ]; then printf 'make procedure-take: F= and T= are required\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" builder-tree close-out "$(F)" "$(T)"
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" plan procedure-take "$(F)" "$(T)"

# PROCESS: BUILDER_TREES_FROM_POOL.close_out_holds_tree
procedure-hold: ## [project] a close-out holds the pool tree it runs in from its take to its record (500 T06): kept beside the pool's registry (close-out-holds.json), whoever holds the tree there - a handout passes it over, a release leaves it where it stands, the shed keeps it; a tool's tree or one no pool entry names holds nothing, said; a second close-out's ask refused   F=500 T=T04
	@if [ -z "$(F)" ] || [ -z "$(T)" ]; then printf 'make procedure-hold: F= and T= are required\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" builder-tree close-out "$(F)" "$(T)"

procedure-free: ## [project] the close-out's hold of its tree dropped (500 T06), the close-out workflow's last step after its filing; the pool's own hold of the tree, if any, stands   F=500 T=T04
	@if [ -z "$(F)" ] || [ -z "$(T)" ]; then printf 'make procedure-free: F= and T= are required\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" builder-tree close-out-free "$(F)" "$(T)"

procedure-apply: ## [project] the verdict-apply kind's opening check (485 T132, docs/process/procedures/verdict-apply.md): the process-format verdict names the ident with a rule BROKEN and docs/process/<IDENT>/ is in the new layout, else refused naming a fix-round builder; prints the directory's files, the apply's scope, and each finding with where it was placed and the code file its FIX asks a rule's citation in, where one PROCESS: comment line may be added (495 T34) - the verdict-apply agent's first step   IDENT=<the ident> VERDICT=<verdict file>
	@if [ -z "$(IDENT)" ] || [ -z "$(VERDICT)" ]; then printf 'make procedure-apply: IDENT= and VERDICT= are required\n' >&2; exit 2; fi
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" plan procedure-apply "$(IDENT)" "$(abspath $(VERDICT))"

# THE SHARED DIFFERENTIAL RUNNER (feature 449 T161; the GM 2026-11-16 and 2026-11-11): every port's comparison runs here, not through a
# hand-written driver loop. The default reruns only the sides whose key moved; VERIFY=1 reruns every new side and writes the report a
# plan's case count cites (`make decide` refuses an uncited one); ALL=1 takes a REASON, which the runner itself refuses short and records
# in the guard log, so a direct `l7r-gate diff-run --all` is held the same (docs/process/diff-run.md). JOBS=n runs the owed sides on n workers,
# each in its own world (feature 449 T173: T170's verify spent 381 of its 392.6 s building and removing worlds, one after another).
diff-run:       ## [project] run a differential's cases on both sides, rerunning only what a fix touched (feature 449 T161; docs/process/diff-run.md)   CASES=<cases file> [ONLY=<case name>] [VERIFY=1] [TWICE=1] [ALL=1 REASON="..."] [JOBS=n]
	@if [ -z "$(CASES)" ]; then printf 'make diff-run: CASES=<cases file> is required (docs/process/diff-run.md has the format)\n' >&2; exit 2; fi
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" diff-run "$(CASES)" $(if $(ONLY),--only "$(ONLY)",) $(if $(VERIFY),--verify,) $(if $(TWICE),--twice,) $(if $(ALL),--all --reason "$$REASON",) $(if $(JOBS),--jobs "$(JOBS)",)

section-sha:    ## [project] {internal} the digest of one task's plan section, which a decision preflight records   F=375 T=T13
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" plan section-sha "$(F)" "$(T)"

# PROCESS: HOUSE_STYLE_CORRECTED.exemption_replayed
hookbench:      ## [project] replay the frozen command window through a guard decision, in process   GUARD=house-style [AGAINST=<ref>] | REFRESH=1
##  GUARD=<name>         any guard of the l7r-guard binary, with or without its -hooks
##  AGAINST=<ref>        also print the verdict diff against the guard develop's refresh keeps of <ref> (none is built; with none kept it names the nearest) - what an exemption change owes
##  REFRESH=1            freeze a new dated window of real commands into tests/hooks/fixtures/ instead
	@"$$(git rev-parse --show-toplevel)/scripts/hooks/l7r-guard.sh" bench $(if $(REFRESH),--refresh,$(GUARD) $(if $(AGAINST),--against $(AGAINST),))

figures:        ## [project] re-run every recorded measurement and report what moved   [SPEC=specs/open/features/NNN-slug; default every spec with a measurements.json]
##  a moved COUNT fails; a timing outside its band is reported and never fails; the file is restored after
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure figures $(SPEC)

claim:          ## [project] claim the next feature number under the host-wide lock   SLUG=kebab-slug | RENUMBER=specs/open/features/NNN-slug [PEEK=1: look, claim nothing]
##  SLUG=<slug>          lower-case kebab; the directory becomes specs/open/features/NNN-<slug>/ in THIS tree
##  RENUMBER=<specs/dir> instead of a slug: MOVE that existing directory to the next number (a deduplication, GM 2026-09-07)
##  PEEK=1               print what the claim would be and create or move nothing
	@if [ -z "$(SLUG)$(RENUMBER)" ]; then printf 'make claim: SLUG=<kebab-slug> is required (or RENUMBER=specs/open/features/NNN-slug to move an existing directory) - e.g. make claim SLUG=cheaper-widgets\n' >&2; exit 2; fi
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" claim $(if $(PEEK),--dry-run,) $(if $(RENUMBER),--renumber "$(RENUMBER)",-- "$(SLUG)")

open-features:   ## [project] list the features not yet closed - filed, planned, in progress - by the stage each is owed at   [ALL=1: also the closed; BY=affects: by tag; CHECK=1: refuse missing or unknown tags and a wrong folder; SETTLE=1: move what is in the wrong folder]
##  ALL=1   also list the closed features and the reason each is closed
##  BY=affects  group the open features by their `**Affects**:` tags (.tooling/affects.json) instead of by stage
##  AFFECTS=tooling  only the features carrying that tag, same layout (several: AFFECTS="tooling, magistracy")
##  CHECK=1 exit 1, with the line to add, when an open feature's spec has no `**Affects**:` tag or an unknown one,
##          or a feature or a task stands in the wrong folder for its state (specs/open/, specs/closed/)
##  SETTLE=1 move each of those to the folder of its state, the move staged
	@$(if $(SETTLE),,$(UNBUILT)) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" open-features --root "$$(git rev-parse --show-toplevel)" $(if $(ALL),--all,) $(if $(filter affects,$(BY)),--by-affects,) $(if $(AFFECTS),--affects "$(AFFECTS)",) $(if $(CHECK),--check,) $(if $(SETTLE),--settle,)

# PROCESS: GATE_PREFLIGHT_FIRST.cheap_first
preflight:      ## [tests] the gate's first phase, in seconds: a probe test left in the tree refused, the derived files regenerated (docs, building-programs, glossary), the record built and its pointers resolved, make quick - the first failure stops it (feature 375; GATE_PREFLIGHT_FIRST cheap_first)
	@$(call TIMED,preflight,preflight,"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" preflight --root "$$(git rev-parse --show-toplevel)")

# PROCESS: GM_REVIEW_AFTER_LANDING.decisions_listed_first
gm-review:      ## [project] what waits on the GM: his questions, each with its level, when it was last said to him and how often - those escalation-check KEPT, then those OWED it (the session's) -, rows waiting on other work, and per feature the TO REVIEW rows (he may overturn) - feature 375   [F=<NNN> that feature's rows] [EXPLAIN=1 what needs the GM, or with F= each row in full] [ROW=<n>]
	@cd "$$(git rev-parse --show-toplevel)" && $(UNBUILT) scripts/gates/l7r-gate.sh gm-review $(if $(EXPLAIN),explain $(F) $(ROW),list $(F))

# PROCESS: GM_REVIEW_AFTER_LANDING.question_judged
# PROCESS: GM_REVIEW_AFTER_LANDING.level_given
gm-question:    ## [project] put a question to the GM, on the one list that stands outside git: written OWED escalation-check (S1530)   Q="<the question>" SOURCE="<what raised it>" LEVEL=urgent|normal|know (something is lost while it waits; something waits on his answer; decided already, he need only have seen it) [ABOUT=<the task, feature or subject>] [WAITS="<what waits on it>"]
	@if [ -z "$$Q" ] || [ -z "$$SOURCE" ] || [ -z "$$LEVEL" ]; then printf 'make gm-question: Q=, SOURCE= and LEVEL= are required\n' >&2; exit 2; fi
	@cd "$$(git rev-parse --show-toplevel)" && $(UNBUILT) scripts/gates/l7r-gate.sh gm-review question "$$Q" "$$SOURCE" "$$LEVEL" "$$ABOUT" "$$WAITS"

# PROCESS: GM_REVIEW_AFTER_LANDING.question_judged
gm-escalated:   ## [project] record escalation-check's verdict on an owed question: KEEP holds it for the GM (name it in the turn's final message) at the level the check gives, CUT closes it with the reason (feature 432)   ID=Q<n> VERDICT=KEEP|CUT REASON="<escalation-check's reason>" [LEVEL=urgent|normal|know]
	@if [ -z "$$ID" ] || [ -z "$$VERDICT" ] || [ -z "$$REASON" ]; then printf 'make gm-escalated: ID=, VERDICT= and REASON= are required\n' >&2; exit 2; fi
	@cd "$$(git rev-parse --show-toplevel)" && $(UNBUILT) scripts/gates/l7r-gate.sh gm-review escalated "$$ID" "$$VERDICT" "$$REASON" "$$LEVEL"

# PROCESS: GM_REVIEW_AFTER_LANDING.answer_closes
gm-answered:    ## [project] the GM answered a question: closed once his words stand where they do their work (S1530)   ID=Q<n> WORDS="<his words, a cut marked [...]>" WHERE=<the task or the file that holds them>
	@if [ -z "$$ID" ] || [ -z "$$WORDS" ] || [ -z "$$WHERE" ]; then printf 'make gm-answered: ID=, WORDS= and WHERE= are required\n' >&2; exit 2; fi
	@cd "$$(git rev-parse --show-toplevel)" && $(UNBUILT) scripts/gates/l7r-gate.sh gm-review answered "$$ID" "$$WORDS" "$$WHERE"

# PROCESS: GM_REVIEW_AFTER_LANDING.seen_by_his_word
gm-seen:        ## [project] the GM said that he has seen these `know` questions: closed, and one of another level never is (S1530)   IDS="Q<n> [Q<n> ...]"|all (every one said to him) WORDS="<his words>"
	@if [ -z "$$IDS" ] || [ -z "$$WORDS" ]; then printf 'make gm-seen: IDS= and WORDS= are required\n' >&2; exit 2; fi
	@cd "$$(git rev-parse --show-toplevel)" && $(UNBUILT) scripts/gates/l7r-gate.sh gm-review seen "$$IDS" "$$WORDS"

# PROCESS: GM_REVIEW_AFTER_LANDING.answer_closes
gm-overtaken:   ## [project] events have settled a question to the GM: closed with the reason (S1530)   ID=Q<n> REASON="<what settled it>"
	@if [ -z "$$ID" ] || [ -z "$$REASON" ]; then printf 'make gm-overtaken: ID= and REASON= are required\n' >&2; exit 2; fi
	@cd "$$(git rev-parse --show-toplevel)" && $(UNBUILT) scripts/gates/l7r-gate.sh gm-review overtaken "$$ID" "$$REASON"

# PROCESS: `COORDINATOR_KEPT_AWAKE.wait_for_conditions`
# PROCESS: GM_ESCALATIONS_FILTERED.one_off_owed
owe:            ## [project] write a one-off you have put off onto the owed list, which a Stop hook reads - a file of the repository's common git directory, so it works while a gate runs (461 T143); a WHEN= that is a condition (make wait-for's forms) is read at once, and said where it already holds; the target waits on nothing, so run it in the foreground: make watchdog wakes the session once the condition holds, and the Stop and the prompt name the item as due (477 T397, 526 T20); a filing (make task-add, file-staged or tick) waits on nothing and is refused, its command named, but for a tick on a condition (494 T51)   WHAT="<what is owed>" and/or NOTE="<what is owed, or why>" [FILING_WAITS_OK="<on what>"] WHEN="<YYYY-MM-DD[THH:MM]; or a condition: on-develop:<F> T<n>[,T<n>] | landed:<F> T<n>[,T<n>] | ref:<ref> <commit> | batch:<lane batch>; or its trigger in words: only a date or a condition is reminded, and a task's landing said in words is refused, its condition named (489 T54)>"
	@root="$$(git rev-parse --show-toplevel)" && "$$root/scripts/hooks/l7r-guard.sh" --escalation owe "$$root" "$$NOTE" "$$WHEN" "$$WHAT" "$$FILING_WAITS_OK"
owed:           ## [project] the owed list's open items, each with its id, its trigger and when it was owed (461 T143)
	@root="$$(git rev-parse --show-toplevel)" && "$$root/scripts/hooks/l7r-guard.sh" --escalation owed "$$root"
# PROCESS: `COORDINATOR_KEPT_AWAKE.quiet_job`
quiet-job:      ## [project] run a script apart from the session, for work whose good end asks nothing of it (a landing, a filing, a sweep): it runs detached and the target returns at once; a good end wakes nobody and is said in the lane's log alone, and a failure, or a job that dies without a word, wakes the session; its output is kept under l7r-lane/jobs in the git common directory. Work whose RESULT the session needs next runs with run_in_background as ever (feature 526 T20)   SCRIPT=<a file of shell commands> WHAT="<what it does>"
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" lane quiet-job
# PROCESS: COORDINATOR_KEPT_AWAKE.desk_answers_first
desk:           ## [project] lay an ask for the coordinating session's helper, in place of doing it by hand, starting an agent whose end wakes the session, or writing to the session: a headless helper takes it within the minute and wakes the session only with news for the GM or what the session alone can do; EVERY= keeps one laid each 30 minutes (S1844)   ASK="<what to do or find out>" | EVERY=<file>|none
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" lane desk
# PROCESS: NO_POLLING.waiter_backgrounded
# PROCESS: `COORDINATOR_KEPT_AWAKE.wait_for_conditions`
wait-for:       ## [project] the conditional waiter, run with run_in_background: true - exits 0 (waking the session) the moment its condition holds, AT ONCE where it already holds as it starts; reads git refs and the lane's and pool's logs every L7R_WAIT_FOR_POLL_S (15, a GUESS knob) and gives up, exit 1 naming the wait to arm again, after L7R_WAIT_FOR_CEILING_S (5400, a GUESS knob; 0 none) (477 T397, the GM 2026-12-12, RN-188)   COND="on-develop:<F> T<n>[,T<n>] (each task's line on develop) | landed:<F> T<n>[,T<n>] (each task's hand-in on origin/main) | ref:<ref> <commit> (the ref at or past it) | batch:<lane batch> (the batch landed)" or OWED=<id> (an owed item's own WHEN=)
	@root="$$(git rev-parse --show-toplevel)" && "$$root/scripts/hooks/l7r-guard.sh" --escalation wait-for "$$root" "$${OWED:-$$COND}"
owed-done:      ## [project] close an owed item once it is done (461 T143)   ID=<n> [NOTE="<what was done>"]
	@root="$$(git rev-parse --show-toplevel)" && "$$root/scripts/hooks/l7r-guard.sh" --escalation owed-done "$$root" "$(ID)" "$$NOTE"
# PROCESS: GM_ESCALATIONS_FILTERED.standing_change_ruled
stop-pass:      ## [project] pass the Stop hold standing now, over the lines it named and no others, its reason recorded for the process reviewer and written in no message   RULE=owed|unfiled WHY="<reason>"
	@root="$$(git rev-parse --show-toplevel)" && "$$root/scripts/hooks/l7r-guard.sh" --escalation stop-pass "$$root" "$(RULE)" "$$WHY"

# PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question
question-miss: export MISS_WHY = $(WHY)
question-miss: export MISS_NONE = $(NONE)
question-miss:  ## [project] answer a correction of the GM's, as the runner's daily helper does: the question of docs/process/question-lists/ that should have caught it and why it did not, or the task that adds or rewords it, or the row whose cause it shares, or why his words correct nothing; a question's second miss files the task that rewords it (S1784, S1791)   ID=<n> LIST=<list> Q=<number> WHY="<why>" | ID=<n> TASK=<id> [LIST=<list> Q=<number>] | ID=<n> JOIN=<n> | ID=<n> NONE="<why>"
	@root="$$(git rev-parse --show-toplevel)" && "$$root/scripts/hooks/l7r-guard.sh" --escalation question-miss "$$root" "$(ID)" "$(LIST)" "$$Q" "$$MISS_WHY" "$(TASK)" "$$MISS_NONE" "$(JOIN)"
question-misses: ## [project] the record of what the GM had to correct: his words, the work, the question that missed it and why, and how many were no correction (S1784)
	@root="$$(git rev-parse --show-toplevel)" && "$$root/scripts/hooks/l7r-guard.sh" --escalation question-misses "$$root"
question-day: export MISS_FAILED = $(FAILED)
question-day: ## [project] {internal} the lane's runner closes a day of the GM's corrections: the rows open two days file one task, and the page of what was answered is written and named (S1791)   SINCE=<utc> [FAILED="<why the helper did not finish>"]
	@root="$$(git rev-parse --show-toplevel)" && "$$root/scripts/hooks/l7r-guard.sh" --escalation question-day "$$root" "$(SINCE)" "$$MISS_FAILED"

# PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
COMPLAINT_ASK = @root="$$(git rev-parse --show-toplevel)" && "$$root/scripts/hooks/l7r-guard.sh" --escalation $@ "$$root" "ID=$$ID" "WORDS=$$WORDS" "CALLED=$$CALLED" "GONE=$$GONE" "AT=$$AT" "RUN=$$RUN" "MOST=$$MOST" "LEAST=$$LEAST" "HOURS=$$HOURS" "WORK=$$WORK" "COUNTS=$$COUNTS" "STANDIN=$$STANDIN" "BESIDE=$$BESIDE" "CHEAT=$$CHEAT" "PASSES=$$PASSES" "GOOD=$$GOOD" "NOGOOD=$$NOGOOD" "SOURCES=$$SOURCES" "VERDICT=$$VERDICT" "WHY=$$WHY"
complaint:  ## [project] put a complaint of the GM's on record by hand, in their words, or raise one again (what they write is read for it unasked): it stays open until a number that counts what they see passes after its fixes and a reader who built none of it cannot prove it undone (S1842)   WORDS="<theirs>" CALLED="<the words it goes by, with commas>" GONE="<what they would see if it were gone>" [AT=<utc>] | ID=<n> WORDS="<theirs>" [AT=<utc>]
	$(COMPLAINT_ASK)
complaint-number:  ## [project] the number a complaint is judged by, run over the hours before each moment the GM complained and refused where it calls one good (S1842)   ID=<n> RUN="make <target>" MOST=<bar>|LEAST=<bar> HOURS=<n> WORK=<n> COUNTS="<what of theirs it counts>" [STANDIN="<why the thing itself cannot be counted>"] [BESIDE=1, a second number]
	$(COMPLAINT_ASK)
complaint-tried:  ## [project] a complaint's number tried by one who did not choose it: the cheapest change that would pass it and leave the GM as annoyed, and a stretch they did not mind, which it must pass (S1842)   ID=<n> CHEAT="<the change>" PASSES=yes|no GOOD=<utc>/<utc>|NOGOOD="<why none is on record>"
	$(COMPLAINT_ASK)
complaint-sources:  ## [project] all that makes a complaint up, counted, each with the task that mends it or why it is left; refused before its number was tried (S1842)   ID=<n> SOURCES="<name>=<count> <task>; <name>=<count> left: <why>"
	$(COMPLAINT_ASK)
complaint-verdict:  ## [project] what the reader found who set out to prove a complaint not done: DONE closes it, NOT-DONE sends it back to its sources; DROPPED is the GM's own word (S1842)   ID=<n> VERDICT=DONE|NOT-DONE|DROPPED WHY="<what was seen>"
	$(COMPLAINT_ASK)
complaint-tick:  ## [project] {internal} the lane's runner, each hour: the number of each complaint whose fixes are live taken again, and what stands too long said (S1842)
	$(COMPLAINT_ASK)
complaints:  ## [project] the GM's complaints: their words each time, whose turn each is and why, its numbers, the wrong ones, and its sources (S1842)
	$(COMPLAINT_ASK)

promise-ruled:  ## [project] record escalation-check's ruling (MODE PROMISE) on a standing change in how the session works, counted by make audit (461 T143); a FILE ruling names `<feature> T<n>` and tags its open box [bugfix], the policy's class, a title or a task with no open box refused naming make task-add BUGFIX=1 (461 T224)   RULING=ALREADY-ENFORCED|EXTEND|FILE|NOT-ENFORCED PROMISE="<its words>" NAMED="<the guard, or the task filed>"
	@root="$$(git rev-parse --show-toplevel)" && "$$root/scripts/hooks/l7r-guard.sh" --escalation promise-ruled "$$root" "$(RULING)" "$$PROMISE" "$$NAMED"

# PROCESS: GM_REVIEW_AFTER_LANDING.rows_by_tool
accept:         ## [project] accept a finding with a reason - the work goes on; recorded with its task, or by its words in rulings/ (feature 375, S1526)   F=375 FINDING="<what>" REASON="<why it can stand>"
	@if [ -z "$(F)" ] || [ -z "$$FINDING" ] || [ -z "$$REASON" ]; then printf 'make accept: F=, FINDING= and REASON= are required\n' >&2; exit 2; fi
	@cd "$$(git rev-parse --show-toplevel)" && $(UNBUILT) scripts/gates/l7r-gate.sh gm-review accept "$(F)" "$$FINDING" "$$REASON"

# PROCESS: GM_REVIEW_AFTER_LANDING.review_recorded
# PROCESS: GM_REVIEW_AFTER_LANDING.overturn_moves_row
gm-reviewed: export GM_WORDS = $(WORDS)
gm-reviewed:    ## [project] the GM has reviewed a feature's rows; OVERTURN=<row> TO=<feature> turns one into an open row there (feature 375); ROW=<n> marks that one row alone; WORDS= his words when a session marks a row he discussed   F=375 [OVERTURN=<n> TO=<NNN> | ROW=<n>] [WORDS="<the GM's words>"]
	@if [ -z "$(F)" ]; then printf 'make gm-reviewed: F=<feature> is required\n' >&2; exit 2; fi
	@cd "$$(git rev-parse --show-toplevel)" && $(if $(ROW),$(UNBUILT) scripts/gates/l7r-gate.sh gm-review reviewed-row "$(F)" "$(ROW)",$(UNBUILT) scripts/gates/l7r-gate.sh gm-review reviewed "$(F)" $(if $(OVERTURN),"$(OVERTURN)" "$(TO)",))

filing-labels: ## [project] how rightly new tasks are typed (S1711), a look the promotion's runner files as a task when it is due (make tiers: filing-look-every, filing-look-sample): alone, a sample of the tasks filed since the last look, no label shown, for a reader to type by docs/process/question-lists/types.md; LABELS=<file of "<id>: <type>, <type>"> prints where the filing gave others; RULED=<file of "<id>: wrong | incomplete | reader - <why>"> too writes the rows and the shares   [LABELS=<file>] [RULED=<file>] [COUNT=<n>]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure filing-labels --root "$$(git rev-parse --show-toplevel)" $(if $(LABELS),--labels "$(LABELS)",) $(if $(RULED),--ruled "$(RULED)",) $(if $(COUNT),--count "$(COUNT)",)

feature-report: ## [project] where a feature's time and dispatches went, as a table, from the event log, the run log and git (its timing columns read the lines that feed the task time breakdown, make task-time, 451 T243)   F=375 [TRANSCRIPT="<jsonl> ..."] [SINCE=<ISO>] [UNTIL=<ISO>] [WRITE=1]
##  F=<NNN>            the feature
##  TRANSCRIPT=<files> session transcripts to convert where the event log has no lines (a feature before 375)
##  SINCE= UNTIL=      ISO UTC bounds on the events read (a transcript holding more than this feature)
##  WRITE=1            also write specs/open/features/NNN-*/report.md, which every closing route asks for, and its report/ parts where it is split, every file written said (462 T630)
	@if [ -z "$(F)" ]; then printf 'make feature-report: F=<feature number> is required\n' >&2; exit 2; fi
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure feature-report --root "$$(git rev-parse --show-toplevel)" "$(F)" $(foreach t,$(TRANSCRIPT),--transcript "$(t)") $(if $(SINCE),--since "$(SINCE)",) $(if $(UNTIL),--until "$(UNTIL)",) $(if $(WRITE),--write,)

agent-sync:     ## [project] write into each agent file the text every dispatch of that check shares (the modal guidelines), from its source (feature 383 amendment 6)
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" reviews agent-sync

agent-census:   ## [project] what each subagent check has cost, from the session transcripts   [SINCE=YYYY-MM-DD] [OUT=<json>]
##  SINCE=<date>   only the runs that started on or after it
##  OUT=<json>     also write the rows to this file
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record agent-census $(if $(SINCE),--since "$(SINCE)",) $(if $(OUT),--json "$(abspath $(OUT))",)

quote-verbatim: ## [project] is every quoted passage on the page it cites, character for character - run BEFORE quote-check   Q=0412 | IN=homesteads [NOTES=1-4] [OUT=<json>]
##  Q=<NNNN>       one or more questions, by number (both pages) or a page's file name; its own notes are read beside it
##  IN=<id>        every question of a section (its id in research/contents.json) or carrying a tag
##  NOTES=<n,n-m>  only these notes of each page, by the number its page shows them under
##  OUT=<json>     write the report the quote-check agent is handed (default: the scratch file the run names)
	@if [ -z "$$Q" ] && [ -z "$(IN)" ]; then printf 'make quote-verbatim: Q=<question number> or IN=<section or tag> is required - e.g. make quote-verbatim Q=0041\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record quote-verbatim --root "$$(git rev-parse --show-toplevel)" $(if $(Q),"$$Q",--in "$(IN)") $(if $(NOTES),--notes "$(NOTES)",) $(if $(OUT),--json "$(abspath $(OUT))",)

record-prepass: ## [project] the session notes and vocabulary candidates a pattern can find on a question - run BEFORE record-format   Q=0412 | IN=homesteads | Q=SOURCES
##  Q=<NNNN>       one or more questions, by number (both pages) or a page's file name; `SOURCES` for the registry
##  IN=<id>        every question of a section (its id in research/contents.json) or carrying a tag
	@if [ -z "$$Q" ] && [ -z "$(IN)" ]; then printf 'make record-prepass: Q=<question number> or IN=<section or tag> is required - e.g. make record-prepass Q=0041\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record record-prepass --root "$$(git rev-parse --show-toplevel)" $(if $(Q),"$$Q",--in "$(IN)")

claims-owed: ## [project] every research claim of the engine or the Mode A procedures owed an impl-drift check (no index row, or its code or cited research moved since), and why   [KIND=process: the process claims, PROCESS: citations, in docs/process/claims-index.json - 479 T15]
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" claims --root "$$(git rev-parse --show-toplevel)" owed $(if $(KIND),--kind "$$KIND",)

claims-bundle: ## [project] the bundle impl-drift reads, copied out of the repository - dispatch it on the MANIFEST printed, which names the feature whose claims the round checks - F=, else none (never the active feature; a reply listing notes then refused) - for make claims-checked to read (477 T43)   MODULE=<file> | OWED=1 | UNITS="<key>,<key>"   [F=<feature>] [OUT=<dir>] [REASON="<why>" for claims not owed] [WITH="<path>::<qualname>,..." context] [PAGES="<question file>,..."]   [KIND=process: the process claims, PROCESS: citations, in docs/process/claims-index.json - 479 T15; IDENT=<IDENT> in their place of OWED=1 or UNITS=: every claim citing it owed process-drift, 485 T28; OLD=<IDENT>: beside them, that ident's decision.md and history.md as they stood before its conversion, 500 T98]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" claims --root "$$(git rev-parse --show-toplevel)" bundle $(if $(OWED),--owed,) $(if $(MODULE),--module "$(MODULE)",) $(if $(UNITS),--units "$$UNITS",) $(if $(IDENT),--ident "$(IDENT)",) $(if $(OLD),--old "$$OLD",) $(if $(OUT),--out "$(abspath $(OUT))",) $(if $(REASON),--reason "$$REASON",) $(if $(WITH),--with "$$WITH",) $(if $(PAGES),--pages "$(PAGES)",) $(if $(F),--feature "$(F)",) $(if $(KIND),--kind "$$KIND",)

claims-checked: ## [project] record an impl-drift reply into the claims index, at the fingerprints its bundle read; a finding that says the pages are silent is held, unrecorded and unfiled, until the record's three nearest pages for its words are in the bundle - it names them and the claims-bundle PAGES= call (451 T218); its listed notes kept in the noted.jsonl of F=, the feature whose claims the round checks (477 T36), else of the feature the bundle's MANIFEST names; a reply listing notes refused where neither names one (477 T43)   BUNDLE=<dir> REPLY=<file holding the agent's reply> [F=<feature>]   [KIND=process: the process claims, PROCESS: citations, in docs/process/claims-index.json - 479 T15]
	@if [ -z "$(BUNDLE)" ] || [ -z "$(REPLY)" ]; then printf 'make claims-checked: BUNDLE=<dir> and REPLY=<file> are required\n' >&2; exit 2; fi
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" claims --root "$$(git rev-parse --show-toplevel)" record --bundle "$(abspath $(BUNDLE))" --reply "$(abspath $(REPLY))" $(if $(F),--feature "$(F)",) $(if $(KIND),--kind "$$KIND",)

claims-coverage: ## [project] every unit with no research claim, a malformed claim or a pointer to no question - the gate's coverage test, narrowed   [IN=<part of a file path>]
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" claims --root "$$(git rev-parse --show-toplevel)" coverage $(if $(IN),--path "$(IN)",)

claims-report: ## [project] the claims index: counts by verdict, every finding (drifted, needs research, mislabeled, unclaimed, undecided) and every UNRESEARCHED claim; DEFERRED findings, and a MISLABELED its claim's relabel answered (451 T221), are counted, not listed   [ALL=1 lists them]   [KIND=process: the process claims, PROCESS: citations, in docs/process/claims-index.json - 479 T15]
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" claims --root "$$(git rev-parse --show-toplevel)" report $(if $(filter 1,$(ALL)),--all,) $(if $(KIND),--kind "$$KIND",)

tunables: ## [project] every claim whose value is ours - GUESS (searched, silent), UNRESEARCHED, CONVENTION - with its figure: a goal and a knob a fixing pass may move (feature 417 T28)   [UNDER=<file or dir>] [ALL=1 keeps claims with no figure] [COUNT=1] [INLINE=1 lists the numbers inside functions no claim states]
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" tunables --root "$$(git rev-parse --show-toplevel)" $(if $(UNDER),--path $(UNDER),) $(if $(filter 1,$(ALL)),--all,) $(if $(filter 1,$(COUNT)),--count,) $(if $(filter 1,$(INLINE)),--inline,)

research-backlog: ## [project] the research backlog: every UNRESEARCHED claim and page item (not yet searched, a guess drawn meanwhile - distinct from a GUESS, searched and silent), by the code file it belongs to; a port stage works its own at its end - while the research switch is deferred, lists them and does not search (feature 451 T236, T244, the GM 2026-11-25)   [STAGE=<a hamlet stage, e.g. seat, or a path glob>] [FILE=1 files a standalone Research task for every entry that has none, one a file]
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" research-backlog --root "$$(git rev-parse --show-toplevel)" $(if $(STAGE),--stage "$(STAGE)",) $(if $(filter 1,$(FILE)),--file,)

impl-check: ## [project] a research-record feature's changed questions, each with the claims citing it and their verdicts, and what its close still owes (feature 378)   F=<n>   [FILE=1 files the standalone task that holds what is missing, so that the feature closes without it]
	@if [ -z "$(F)" ]; then printf 'make impl-check: F=<feature number> is required - e.g. make impl-check F=343\n' >&2; exit 2; fi
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" impl-check "$(F)" $(if $(filter 1,$(FILE)),--file,)

claims-triage: ## [project] the claims owed only a TRIAGE (a page they cite moved, the blocks they rest on stand): one bundle of the new or changed blocks for one agent   [OUT=<dir>]   [KIND=process: the process claims, PROCESS: citations, in docs/process/claims-index.json - 479 T15]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" claims --root "$$(git rev-parse --show-toplevel)" triage $(if $(OUT),--out "$(abspath $(OUT))",) $(if $(KIND),--kind "$$KIND",)

claims-triaged: ## [project] record a triage reply: a claim it names (TOUCHES) is owed impl-drift, every other claim of the bundle is cleared   BUNDLE=<dir> REPLY=<file>   [KIND=process: the process claims, PROCESS: citations, in docs/process/claims-index.json - 479 T15]
	@if [ -z "$(BUNDLE)" ] || [ -z "$(REPLY)" ]; then printf 'make claims-triaged: BUNDLE=<dir> and REPLY=<file> are required\n' >&2; exit 2; fi
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" claims --root "$$(git rev-parse --show-toplevel)" triaged --bundle "$(abspath $(BUNDLE))" --reply "$(abspath $(REPLY))" $(if $(KIND),--kind "$$KIND",)

claims-carry: ## [project] file every carried claims finding (a page edit's, on unchanged code) as an open task of the active feature, so the push lands (feature 385 FR-013)   F=<feature> [T=<open task to file into>] [KEYS="<k>;<k>" RULING=<arbiter trigger>: findings a ruling carried]
	@if [ -z "$(F)" ]; then printf 'make claims-carry: F=<feature> is required\n' >&2; exit 2; fi
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" claims --root "$$(git rev-parse --show-toplevel)" carry --feature "$(F)" $(if $(T),--task "$(T)",) $(if $(KEYS),--keys "$$KEYS",) $(if $(RULING),--ruling "$(RULING)",)

claims-known:  ## [project] record every known drift (a DRIFTED claim naming the open task that fixes it) for the GM, in its task's feature's gm-review.jsonl, so the push lands it - make land runs it (feature 430 T06)
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" claims --root "$$(git rev-parse --show-toplevel)" known

claims-backfill: ## [project] give every index row checked at today's research the pages it was checked at, so a later edit to them is triaged, not re-judged in full
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" claims --root "$$(git rev-parse --show-toplevel)" backfill

claims-rekey:   ## [project] carry each claim's index row to the file its unit moved to with its code intact - a file split at the 1,000-line bar (405 T58) - and onto its port where docs/settings/claims-ports.json maps a deleted .py unit to the unit it became, owed a full check (449 T166), and drops the rows of a deleted .py unit its `retired` map names (449 T184) or of a deleted .py file its `rebuilt` map names (449 T152); make land runs it
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" claims --root "$$(git rev-parse --show-toplevel)" rekey

claims-refingerprint: ## [project] carry each claim's index row to the current fingerprint - the star re-exports (417 T54), a Rust unit's constant reads (449 T166) - where its code is otherwise unchanged, recorded in docs/records/claims-refingerprint.jsonl - run once, at the change
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" claims --root "$$(git rev-parse --show-toplevel)" refingerprint

claims-backfill-sections: ## [project] re-key every procedure-section claim to its own line (feature 375), owing nothing that was not owed: run once, at the change
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" claims --root "$$(git rev-parse --show-toplevel)" backfill-sections

translation-owed: ## [project] the translated quotations new or changed since the merge base - each owes a translation-check   [Q=0412]
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record translation-owed --root "$$(git rev-parse --show-toplevel)" $(if $(Q),--q "$$Q",)

guards: ## [project] what is enforced, printed now and written nowhere: each file citing a process ident with PROCESS: and its idents, and under each what its docs/process/<IDENT>/ident.json gives - label, values, triggers, enforcement, self_assessment, retired; GUESS and NONE left out (481 T17, plan D20, docs/process/process-idents.md)
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check process-idents --view "$$(git rev-parse --show-toplevel)"

# PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.earlier_attempts_printed
rule-history: ## [project] what was tried before at a process rule: each history entry's heading and Reopens line, newest first; to read first, those that name the rule or share a reviewer note or a task with one that does, in any decision; near, the decision's others and those naming a rule cited in FILES="<the files the task names>": RULE=<IDENT>.<rule> (529 T01)
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check process-idents --rule-history "$(RULE)" "$$(git rev-parse --show-toplevel)" $(FILES)

process-owed: ## [project] every process ident owed a new measurement - a date or landings trigger due, a figure trigger's make target run and its figure past its line - and each citer of a retired ident; event triggers named, never due (479 T05, docs/process/process-idents.md)
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check process-idents --owed "$$(git rev-parse --show-toplevel)"

process-cite: ## [project] every PROCESS: citation of one ident, or with no IDENT= of every ident with an ident.json summary, rewritten to the bare PROCESS: <IDENT>[.<rule>] - the summary copied after its names stripped, the list kept as written, other words (a reason) left; a second run changes nothing; an ident with no summary exits 2 (483 T02, plan D6; 485 T54; docs/process/process-idents.md)   [IDENT=<the ident>]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check process-idents $(if $(IDENT),--cite "$(IDENT)",--cite-all) "$$(git rev-parse --show-toplevel)"

process-rule: ## [project] process rule citations expanded, read in place of the decision's files whole - per IDENT.rule the decision's title (its card's summary line), its CLAUDE.md bullet and its why.md bullet, each with its run-on lines; a bare IDENT its title alone; an unknown ident or rule refused naming the decision's rules, the rest still printed (485 T53, docs/process/process-idents.md)   RULES="<IDENT>.<rule> ..."
	@test -n "$(RULES)" || { echo 'usage: make process-rule RULES="<IDENT>.<rule> <IDENT> ..."' >&2; exit 2; }
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check process-idents --rule "$(RULES)" "$$(git rev-parse --show-toplevel)"

process-refs: ## [project] a new-layout ident's generated docs/process/<IDENT>/refs.json written: each PROCESS: citation of it (file, the line), each file outside its directory and specs/ naming it, and each path and feature and task id (NNN Tn) its own files name, with the file naming it - and the refs.json of each other ident its references move, until none moves (495 T50); a second run writes the same bytes, and check process-idents refuses it missing or stale (a builder never runs this: its builder-checks and its hand-in write the file, 516 T19); an old-layout ident or one with no directory exits 2 (483 T06, T07, plan D10, docs/process/process-idents.md)   IDENT=<the ident>
	@test -n "$(IDENT)" || { echo "usage: make process-refs IDENT=<the ident>" >&2; exit 2; }
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check process-idents --refs "$(IDENT)" "$$(git rev-parse --show-toplevel)"

process-untested-fold: ## [project] an ident's untested_by_design list in docs/process/<IDENT>/ident.json folded - two or more entries of one why put as one naming their file, where it is the reason of every test there that cites no rule of the ident, or their tests/ directory, where no test cites one - and its refs.json written again; a second run changes nothing (495 T29, docs/process/process-idents.md)   IDENT=<the ident>
	@test -n "$(IDENT)" || { echo "usage: make process-untested-fold IDENT=<the ident>" >&2; exit 2; }
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check process-idents --fold-untested "$(IDENT)" "$$(git rev-parse --show-toplevel)"

process-history-gaps: ## [project] history_on_change's mechanical half for the converting builder: each <feature> T<n> the files a new-layout ident's refs.json lists as citing it (their tests too: <stem>/tests.rs and <stem>/tests/; the Makefile and .md files left out, named) name that its history.md does not, each with the files naming it and its task line - each to weigh in an entry or call no change in the source notes; lists, refuses nothing; an old-layout ident, one with no directory or no refs.json exits 2 (485 T141, docs/process/procedures/process-decision-conversion.md)   IDENT=<the ident>
	@test -n "$(IDENT)" || { echo "usage: make process-history-gaps IDENT=<the ident>" >&2; exit 2; }
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check process-idents --history-gaps "$(IDENT)" "$$(git rev-parse --show-toplevel)"

decision-quiz: ## [project] the decision quiz of one ident - does its directory convey the decision and its rules well enough not to be misunderstood - a step a run (483 T16, T30; spec US7 scenario 6, US8 scenarios 1-4, FR-028, FR-030; plan D14, D15): the question-writer's bundle (about half scenario questions keyed to the rule's exits in its citing code and task lines, the rest history from the task lines, request.md and arbiter rulings; no file of the ident's directory but refs.json), more scenario questions asked beside a stored set short of them, its measurements/quiz/questions.md taken in, a run measurements/quiz/<UTC>Z/ started with the readers READERS= names (a first run: reader and no-history, on the pilot full-source too; a rerun: reader alone) and their bundles, their answers taken in and the grader's bundle, its grades taken in; AGENTS= then records each named agent's tokens and the scores with the bar, none confidently wrong (tokens.tsv, summary.md); a new run once any file of the decision or its questions changes; the bundles under l7r-decision-quiz/ of the git common directory, else OUT=; the agents are the session's dispatches   IDENT=<the ident> [READERS="reader [no-history] [full-source]"] [AGENTS="[writer=<id>] reader=<id> [no-history=<id>] [full-source=<id>] grader=<id>"] [WRITER=<the question-writer's agent id, else the newest decision-quiz-writer transcript naming its bundle: a draft whose writer named or had attached a file of docs/process/<IDENT>/ is refused, 483 T58>] [OUT=<dir>]
	@test -n "$(IDENT)" || { echo "usage: make decision-quiz IDENT=<the ident> [READERS=\"reader [no-history] [full-source]\"] [AGENTS=\"<role>=<agent id> ...\"] [WRITER=<agent id>] [OUT=<dir>]" >&2; exit 2; }
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check decision-quiz "$(IDENT)" "$$(git rev-parse --show-toplevel)" $(if $(READERS),--readers "$(READERS)",) $(if $(AGENTS),--agents "$(AGENTS)",) $(if $(WRITER),--writer "$(WRITER)",) $(if $(OUT),--out "$(OUT)",)

process-format-owed: ## [project] each new-layout process ident the tree's delta adds or changes, owed a process-format review against the GM's format standards (docs/process/process-format.md; 483 T14, plan D13)
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check process-idents --format-owed "$$(git rev-parse --show-toplevel)"

process-format-bundle: ## [project] one process-format bundle a new-layout ident - those IDENTS names, else the owed - under l7r-process-format/<stamp>/ of the git common directory, holding docs/process/process-format.md, the ident's files but its runs and the decision.md a conversion replaced (500 T85), and one dispatch line each, a check-wave at four or more; each pass's findings are review ledger rows (483 T14, plan D13); a later run, PREVIOUS= the last run's verdict file and one ident, carries that verdict, the diff since its bundle and the changed history entries' sources alone, judged on the changed text and the verdict's BROKEN items (485 T131), and with CHANGED=1 writes none where no file but refs.json changed since (495 T22); any other parameter is refused (495 T21)   [IDENTS="<A,B>"] [PREVIOUS=<verdict file> [CHANGED=1]]
	@$(foreach v,$(filter-out IDENTS PREVIOUS CHANGED,$(foreach v,$(.VARIABLES),$(if $(filter command,$(firstword $(origin $v))),$v))),echo "process-format-bundle takes no $v= - name the idents with IDENTS=\"<A,B>\" and the last run's verdict with PREVIOUS=<file>; nothing bundled (495 T21)" >&2; exit 2;)
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check process-idents --format-bundle $(if $(IDENTS),--idents "$(IDENTS)",) $(if $(PREVIOUS),--previous "$(PREVIOUS)",) $(if $(CHANGED),--changed,) "$$(git rev-parse --show-toplevel)"

self-assessment-check: ## [project] a filled self-assessment checklist checked for completeness, never judgment - an item with no verdict or a word outside MET, NOT MET, N/A, NEEDS-MEASUREMENT ("considered" among them), a MET with no evidence after its verdict, a NOT MET with no short or an N/A with no why fails it; an item naming no origin listed as a pruning candidate (479 T08, docs/process/process-idents.md)   FILE=<the filled self-assessment.md>
	@test -n "$(FILE)" || { echo "usage: make self-assessment-check FILE=<the filled self-assessment.md>" >&2; exit 2; }
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check process-self-assessment "$(FILE)"

self-assessment-start: ## [project] start a self-assessment run: docs/process/<IDENT>/assessments/<today>/ made and the checklist copied into its author.md for the author to fill and commit first (479 T09, plan D20, docs/process/process-idents.md)   IDENT=<the ident>
	@test -n "$(IDENT)" || { echo "usage: make self-assessment-start IDENT=<the ident>" >&2; exit 2; }
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check process-self-assessment --start "$(IDENT)" "$$(git rev-parse --show-toplevel)"

self-assessment-bundle: ## [project] a self-assessment run's bundle for one agent (479 T09, plan D20): ROLE=measurer the recorded measurement commands and each item's evidence requirement, never a value or a verdict (only the items the assessor left NEEDS-MEASUREMENT, where it did); ROLE=assessor the checklist, the ident's directory but assessments/ and figures.md, never author.md, refused until author.md is committed and passes make self-assessment-check; the latest run, else DATE=, under l7r-self-assessment/ of the git common directory, else OUT=   IDENT=<the ident> ROLE=measurer|assessor [DATE=<run>] [OUT=<dir>]
	@test -n "$(IDENT)" -a -n "$(ROLE)" || { echo "usage: make self-assessment-bundle IDENT=<the ident> ROLE=measurer|assessor [DATE=<run>] [OUT=<dir>]" >&2; exit 2; }
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check process-self-assessment --bundle "$(IDENT)" "$(ROLE)" "$$(git rev-parse --show-toplevel)" $(if $(DATE),--date "$(DATE)",) $(if $(OUT),--out "$(OUT)",)

self-assessment-close: ## [project] close a self-assessment run (479 T09, plan D20): author.md and assessor.md compared item by item, each verdict they differ on and each answer to the open question (a proposed item) a line of its findings.jsonl; refused while the assessor leaves an item NEEDS-MEASUREMENT, naming the measurer's next bundle   IDENT=<the ident> [DATE=<run>]
	@test -n "$(IDENT)" || { echo "usage: make self-assessment-close IDENT=<the ident> [DATE=<run>]" >&2; exit 2; }
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check process-self-assessment --close "$(IDENT)" "$$(git rev-parse --show-toplevel)" $(if $(DATE),--date "$(DATE)",)

self-assessment-seed: export SA_ITEM = $(ITEM)
self-assessment-seed: export SA_FIGURE = $(FIGURE)
self-assessment-seed: export SA_VALUE = $(VALUE)
self-assessment-seed: ## [project] the seeded-flaw calibration test, run by hand (479 T14, plan D25): the run RUN= copied into a run of docs/process/<IDENT>/assessments/ named by date as any run is (author.md and figures.md), the figure FIGURE= (words of ITEM='s evidence requirement) set to VALUE= there so the item no longer meets it, its key under the git common directory (l7r-seeds/), which no tree, bundle or commit holds, so the assessor cannot tell the run seeded, the run listed by its path's blob id in docs/process/seeded-runs.txt (committed), so another clone still tells it seeded and refuses its close (479 T36), and a bundle or close with no DATE= never reads it; that run's make self-assessment-close then records the assessor's verdict on the item as FOUND, MISSED or NEEDS-MEASUREMENT in docs/process/seeded-flaws.jsonl, writing no finding   IDENT=<the ident> RUN=<the run's date> ITEM="<the item's words>" FIGURE="<the figure's words>" VALUE="<the planted value>"
	@test -n "$(IDENT)" -a -n "$(RUN)" -a -n "$$SA_ITEM" -a -n "$$SA_FIGURE" -a -n "$$SA_VALUE" || { echo 'usage: make self-assessment-seed IDENT=<the ident> RUN=<the run'"'"'s date> ITEM="<the item'"'"'s words>" FIGURE="<the figure'"'"'s words>" VALUE="<the planted value>"' >&2; exit 2; }
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check process-self-assessment --seed "$(IDENT)" "$$(git rev-parse --show-toplevel)" --date "$(RUN)" --item "$$SA_ITEM" --figure "$$SA_FIGURE" --value "$$SA_VALUE"

self-assessment-dispute: export SA_ITEM = $(ITEM)
self-assessment-dispute: export SA_WHY = $(WHY)
self-assessment-dispute: ## [project] an author-assessor dispute over a closed run's finding (479 T10, plan D21): with BY=author|assessor VERDICT= WHY= one side's answer, in turn (the author first each round), a line of findings.jsonl, both verdicts agreeing settling it; with no BY= where it stands, and past 2 rounds (a GUESS) still apart the round arbiter asked through make arbiter-ask with the item, both verdicts, each round and the run's figures - run again once ruled, its ruling recorded (continue the assessor's verdict stands, accept the author's) and the run going on from it   IDENT=<the ident> ITEM="<the item's words>" [DATE=<run>] [BY=author|assessor VERDICT="<verdict>" WHY="<what backs it>"]
	@test -n "$(IDENT)" -a -n "$$SA_ITEM" || { echo 'usage: make self-assessment-dispute IDENT=<the ident> ITEM="<the item'"'"'s words>" [DATE=<run>] [BY=author|assessor VERDICT="<verdict>" WHY="<what backs it>"]' >&2; exit 2; }
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check process-self-assessment --dispute "$(IDENT)" "$$(git rev-parse --show-toplevel)" --item "$$SA_ITEM" $(if $(DATE),--date "$(DATE)",) $(if $(BY),--by "$$BY" --verdict "$(VERDICT)" --why "$$SA_WHY",)

record-owed: ## [project] every record check this delta owes (intro-check, record-format, source-reader, quote-check, source-applicability, translation-check, a pop-up's checks), with the command that answers each   [Q=0412] [UNANSWERED=1] [BETWEEN="<a> <b>"]
##  Q=<NNNN>        only that question's units
##  UNANSWERED=1    only the units with no current answer record (what the push refuses)
##  BETWEEN="a b"   the units revision b owes against revision a (a replay; no pop-up's and no translation's)
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record record-owed --root "$$(git rev-parse --show-toplevel)" $(if $(Q),--q "$$Q",) $(if $(UNANSWERED),--unanswered,) $(if $(BETWEEN),--between $(BETWEEN),)

# PROCESS: QUOTE_CHECK_SETTLED_BY_OTHER_FIX.hand_fix_declared
record-checked: ## [project] record that a record check returned on the units it read - what answers an owed unit at the push   CHECK=<check> RESULT="<counts>" (BUNDLE=<dir> | Q=<NNNN> NOTES=<k,k> for source-reader | ... REASON="<why>")
##  BUNDLE=<dir>    the bundle the check read: its units, at the content it read
##  Q= NOTES= KEY= KIND=  the units the tree owes on that subject, at today's content - source-reader on named notes, or any check with REASON= (written to .git/l7r-records/bypass-log/)
##  REPLY=<file>    the check's reply: its OUTSIDE THE CHANGE findings are filed as open rows of the feature (feature 375), each only where it names the wrong outcome a reader of the map, sheet or page meets, or a tool's user - `| effect: <map|sheet|page|tool> - ...`; the rest, and its NOTED, NOT FILED lines, are printed and kept in the feature's noted.jsonl, never filed (451 T219, T229)
##  FIXED_BY="<check>: <its finding>"  CHECK=quote-check Q= NOTES=: a fix made by hand for ANOTHER check's finding, outside the link, the quotation and its claim - the tool verifies all three unchanged, else refuses (feature 399); no RESULT needed
	@if [ -z "$(CHECK)" ] || { [ -z "$$RESULT" ] && [ -z "$$FIXED_BY" ]; }; then printf 'make record-checked: CHECK=<check> and RESULT="<its counts>" are required\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record record-owed --root "$$(git rev-parse --show-toplevel)" --answer "$(CHECK)" --result "$$RESULT" $(if $(FIXED_BY),--fixed-by "$$FIXED_BY",) $(if $(BUNDLE),--bundle "$(abspath $(BUNDLE))",) $(if $(Q),--q "$$Q",) $(if $(NOTES),--notes "$(NOTES)",) $(if $(KEY),--key "$$KEY",) $(if $(KIND),--kind "$$KIND",) $(if $(REASON),--reason "$$REASON",) $(if $(REPLY),--reply "$(abspath $(REPLY))",)

style-prepass: ## [project] the style guide's mechanical half for one question - metric figures with no feet, and every lead line to rule on - run BEFORE record-style   Q=0412
##  Q=<NNNN>       the question, by number (both pages) or a page's file name
	@if [ -z "$$Q" ]; then printf 'make style-prepass: Q=<question number> is required - e.g. make style-prepass Q=0041\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record style-prepass --root "$$(git rev-parse --show-toplevel)" "$$Q"

question-sizes: ## [project] every research question over the size cap by its prose (no item tag or money mark counted; the measure the size-edit rule reads, 451 T238; feature 250 D14), largest first - make quick fails on one a change touched, make static on any (449 T385)
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check question-size --report

open-questions: ## [project] every guess and every unfound source, read from the record and the tracked files now - the research still owed, with the map features each touches (feature 285)
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record open-questions --root "$$(git rev-parse --show-toplevel)"

notes: ## [project] print the named notes of ONE question and only the blocks of its page that carry them - for editing a few notes without reading the whole file (feature 250)   Q=0041 KEYS=kyuhi-jawiki,kyuhi-jawiki-2
	@if [ -z "$$Q" ] || [ -z "$$KEYS" ]; then printf 'make notes: Q=<question number or page file> KEYS=<key,key> are required\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record check-bundle --root "$$(git rev-parse --show-toplevel)" "$$Q" --notes "$$KEYS" --print-notes

lines: ## [project] print ONLY a coordination file's matching lines - the claims file, a handoff, a checks report - numbered, with how many were shown of how many; never read one whole (feature 274)   FILE=<file> KEY=<regex>
	@if [ -z "$(FILE)" ] || [ -z "$$KEY" ]; then printf 'make lines: FILE=<file> KEY=<regex> are required - e.g. make lines FILE=specs/open/features/<feature>/tasks.md KEY="^- \\[ \\] T12 "\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" coord lines "$(FILE)" "$$KEY"

append: ## [project] append ONE line to a coordination file without reading or printing it (feature 274)   FILE=<file> LINE="<text>"
	@if [ -z "$(FILE)" ]; then printf 'make append: FILE=<file> LINE="<text>" are required\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" coord append "$(FILE)"

# PROCESS: LARGE_FILE_EDITED_BY_TOOL.claimed_under_lock
research-claim: ## [project] claim research questions for this tree, refused when another session holds one; STATUS=done releases (feature 376)   Q="0060 0246" FEATURE=<n> [STATUS="in progress"] [RELEASE=<owner> WHY="<reason>"]
	@if [ -z "$$Q" ] || [ -z "$(FEATURE)" ]; then printf 'make research-claim: Q="<question numbers>" FEATURE=<n> are required - e.g. make research-claim Q="0060 0246" FEATURE=376\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" research-claims claim "$$Q" --feature "$(FEATURE)" $(if $(STATUS),--status "$$STATUS",) $(if $(RELEASE),--release "$(RELEASE)" --why "$$WHY",)

# PROCESS: LARGE_FILE_EDITED_BY_TOOL.live_claims_printed
research-claims: ## [project] the live claims on research questions, and nothing else of the sheet (feature 376)   Q="0060 0246"
	@if [ -z "$$Q" ]; then printf 'make research-claims: Q="<question numbers>" is required - e.g. make research-claims Q="0060 0246"\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" research-claims query "$$Q"

# PROCESS: LARGE_FILE_EDITED_BY_TOOL.moved_under_lock
research-claims-move: ## [project] the claims sheet MOVED the one way that keeps every live claim - its lock taken waiting at most 2 s (still held: a claim mid-write, refused), copied to TO by temp and rename, compared byte for byte, THEN (the registry switch) run inside the hold, the old sealed read-only; a copy there that differs refused, an equal one reused; REOWN moves FROM's live claims to TO under the hold, one release and one reclaim line each (463 T104, T105, step 8 of the develop branch layout)   TO=<dir> [THEN="<switch command>"] [REOWN=<from>=<to>]
	@if [ -z "$(TO)" ]; then printf 'make research-claims-move: TO=<dir> is required - e.g. make research-claims-move TO=/diagram/.worktrees THEN="<the registry write>"\n' >&2; exit 2; fi
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" research-claims move --to "$(TO)" $(if $(THEN),--then "$$THEN",) $(if $(REOWN),--reown "$$REOWN",)

reserve: ## [project] reserve the next glossary, registry-entry or question number under a host-wide lock and write the file's stub - prints its path; fill it in (feature 265 FR-010: parallel queues never collide; feature 274: a write session's 11th registry key is refused; feature 303: a question's stub carries a tags marker to fill)   KIND=glossary|registry|question KEY=<term, key or heading id> [KEY_CAP_OK='<reason>']
	@if [ -z "$$KIND" ] || [ -z "$$KEY" ]; then printf 'make reserve: KIND=glossary|registry|question KEY=<term, key or heading id> are required\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record reserve "$$KIND" "$$KEY" $(if $(URL),--url "$$URL",) $(if $(TAGS),--tags "$(TAGS)",)

canon: ## [project] search the GM's setting canon for EVERY term of a claim in one call - each hit with its file, line and heading (feature 250 D16; a direct read of a canon file is refused)   TERMS="imperial road|merchant share|artisan"
	@if [ -z "$$TERMS" ]; then printf 'make canon: TERMS="<a>|<b>|<c>" is required - every term of the claim at once\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record canon "$$TERMS"

# PROCESS: SHELL_COMMAND_CHECKED_FIRST.whole_history
word-origin: ## [project] the commit that brought a word in, its date and subject, in place of `git log -S`, which reads the whole history from disk: the files that hold it at HEAD searched alone, a moved word followed back, one search at a time over the machine, ended at 60 seconds; a word since taken out needs IN=, the paths it stood in; MESSAGE=1 lists the commits whose message holds it, newest first   WORD="<text, no pattern>" [IN="<paths>"] [MESSAGE=1]
	@test -n "$$WORD" || { echo 'usage: make word-origin WORD="<text>" [IN="<paths>"] [MESSAGE=1]' >&2; exit 2; }
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" word-origin $(if $(MESSAGE),--message) "$$WORD" $(IN)

apply-edits: ## [project] apply a quote-check or record-format report's EDIT and GLOSSARY blocks in one command - each only where its old text occurs once in a record file; the rest are listed REFUSED for you (feature 250 D15)   FROM=<the agent's output_file or a saved reply> [SKIP=2,5: EDIT and GLOSSARY blocks counted together, in reply order] [DRY=1] [RERUN_OK="<reason>": apply a re-run's wording EDITs on a pop-up answered before at its text, else held and listed in noted.jsonl - 451 T232]
	@if [ -z "$(FROM)" ]; then printf 'make apply-edits: FROM=<the output_file the agent dispatch named> is required\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record apply-edits "$(FROM)" --root "$$(git rev-parse --show-toplevel)" $(if $(SKIP),--skip "$(SKIP)",) $(if $(DRY),--dry-run,) $(if $(RERUN_OK),--rerun-ok "$$RERUN_OK",)

page-session: export L7R_PAGE_WORK = $(WORK)
page-session: export L7R_PAGE_BLOCKS = $(BLOCKS)
page-session: ## [project] start ONE page's work in a FRESH headless session, detached, in a pages tree of its own (several queues run at once, as many as make tiers' research-trees; 501 T97), from written briefs, one after another - absolute paths; a then:<script> step queues the briefs it prints (feature 250 D7, R3); a write brief over four questions is refused (feature 274), and one with no line saying which task waits on its result, Blocks: <feature> T<n> or Blocks: none (S1720)   BRIEF="<file> then:<script>" TASKS="<feature> T<n> [T<n> ...], ..." or TASKS="none: <reason>" (what it works on, claimed for its tree so that no other session is given it; a resume: brief may leave it out) [NAME=<session name, default its pages tree's>] [MODEL=<model>] [EFFORT=<level>] [AGENTS=<agents.json>] [TREE=<the pages tree, pages4>] [BLOCKS="<feature> T<n>", or none: said here for a brief that has no such line, the general one] [WORK=documentation: on the record, its archive and the sources cited there, with no internet search for new ones, so it runs while research is put off, S1565] [WRITE_CAP_OK='<reason>']
	@if [ -z "$(BRIEF)" ]; then printf 'make page-session: BRIEF=<file> is required - e.g. make page-session BRIEF=$$(scripts/gates/l7r-gate.sh find F250/briefs/homesteads.md)\n' >&2; exit 2; fi
	@cd "$$(git rev-parse --show-toplevel)" && scripts/pages/page-session.sh "$(BRIEF)" "$$NAME" "$(MODEL)" "$(EFFORT)" "$(AGENTS)" "$(TREE)" "$$TASKS"

modal-bundle: ## [project] the files a modal check reads (modal-form, modal-research or modal-depiction), copied out of the repository with the prepass and, for modal-research, the Entry pages, the candidates and the question record for grep; for modal-depiction, the drawing pages, the claims citing them and a crop of the glyph - feature 319; refused while a check before it in the order (form, research, depiction) is owed - feature 375 amendment 3   KIND=<class or key> FOR=modal-form|modal-research|modal-depiction [OUT=<dir>] [CHECK_ORDER_OK="<why>"]
	@if [ -z "$$KIND" ]; then printf 'make modal-bundle: KIND=<class name or key> is required - e.g. make modal-bundle KIND=Farmhouse FOR=modal-form\n' >&2; exit 2; fi
	@cd "$$(git rev-parse --show-toplevel)" && $(UNBUILT) scripts/gates/l7r-gate.sh record modal-bundle "$$KIND" --for "$(or $(FOR),modal-form)" $(if $(OUT),--out "$(OUT)",) $(if $(REASON),--reason "$$REASON",)

modal-triage: ## [project] the triage bundle for every pop-up owed only because a page it names moved: the changed blocks beside the kinds naming them, for the modal-triage agent (feature 375; its own agent since 383 amendment 6)   [OUT=<dir>]
	@cd "$$(git rev-parse --show-toplevel)" && $(UNBUILT) scripts/gates/l7r-gate.sh record modal-triage --root . bundle $(if $(OUT),--out "$(OUT)",)

modal-triaged: ## [project] record a pop-up triage reply: a kind it names (TOUCHES) is sent on to its checks, every other unit of the bundle answered `triage: untouched`   BUNDLE=<dir> REPLY=<file>
	@if [ -z "$(BUNDLE)" ] || [ -z "$(REPLY)" ]; then printf 'make modal-triaged: BUNDLE=<dir> and REPLY=<file> are required\n' >&2; exit 2; fi
	@cd "$$(git rev-parse --show-toplevel)" && $(UNBUILT) scripts/gates/l7r-gate.sh record modal-triage --root . record --bundle "$(abspath $(BUNDLE))" --reply "$(abspath $(REPLY))"

modal-prepass: ## [project] the mechanical half of the modal checks for one About-form modal - word band, barred phrases, guesses, Entry files - feature 319   KIND=<class or key>
	@if [ -z "$$KIND" ]; then printf 'make modal-prepass: KIND=<class name or key> is required - e.g. make modal-prepass KIND=Farmhouse\n' >&2; exit 2; fi
	@cd "$$(git rev-parse --show-toplevel)" && $(UNBUILT) scripts/gates/l7r-gate.sh record modal-bundle "$$KIND" --prepass

check-bundle: ## [project] the files ONE check agent reads, copied out of the repository with its prepass output - dispatch quote-check, record-format, source-applicability or source-reader with the MANIFEST it prints   Q=0087 | KEY=edo-enwiki
##  Q=<NNNN>         one question (both pages; a page's file name for one): pages, notes, prepass, quote-verbatim, cited registry entries, the variant index
##  KEY=<key>        one source: its registry entry and its saved page
##  OUT=<dir>        default /tmp/l7r-check/q-<question> or /tmp/l7r-check/key-<key>   EXTRA="<path> ..."   NO_QUOTES=1 skips the fetches   NOTES=<key,key> a RE-check of those notes only   FOR=quote-check|record-format only that check's parts   WHOLE=1 with KEY= the whole page in parts, for source-reader (D19)
##  QUESTION=<q>     with KEY= WHOLE=1: the research question the page is read for, on the sources-consulted ledger (feature 288)
##  FEATURE 311 - a bundle for a check nothing owes is REFUSED (`make record-owed` lists what is owed); FOR=quote-check with no NOTES= holds only the owed notes
##  NOT_OWED_OK="<why>"  build it anyway (a backfill, an audit the GM asked for), recorded in the MANIFEST
##  NEW="<the claim>"    with KEY= WHOLE=1: a source-reader read for a claim not yet in the record
##  IMAGES="[<key>=]<file|dir> ..."  with KEY= or Q=: a scanned source's page images, copied into images/ and listed by name, each named <key>-<page> by its source key (KEY='s where none is given; two of one name refused; feature 395, 477 T68)
##  FOR=intro-check [QS="<n> <n> ..."]  the intro-check bundle, one question or a batch
##  KEYS="<k> <k> ..."  several sources in one source-applicability bundle (the uncited write-ups, feature 312)
	@if [ -z "$$KEY" ] && [ -z "$$KEYS" ] && [ -z "$$Q" ] && [ -z "$(QS)" ]; then printf 'make check-bundle: Q=<question number> (or KEY=<registry key>, KEYS="<k> <k>", or QS= with FOR=intro-check) is required\n' >&2; exit 2; fi
	@set -f; $(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record check-bundle --root "$$(git rev-parse --show-toplevel)" $(if $(KEYS),--keys "$$KEYS",) $(if $(KEY),--key "$$KEY",$(if $(Q),"$$Q",)) $(if $(OUT),--out "$(abspath $(OUT))",) $(if $(EXTRA),--extra $$EXTRA,) $(if $(NO_QUOTES),--no-quotes,) $(if $(NOTES),--notes "$(NOTES)",) $(if $(FOR),--for "$(FOR)",) $(if $(WHOLE),--whole,) $(if $(QUESTION),--question "$$QUESTION",) $(if $(QS),--qs "$(QS)",) $(if $(NOT_OWED_OK),--not-owed-ok "$$NOT_OWED_OK",) $(if $(NEW),--new "$$NEW",) $(if $(IMAGES),--images $$IMAGES,)

source-pages: ## [project] save the full visible text of the named pointers, with a manifest - run BEFORE source-reader, which greps the PAGE where a fetch gives an extract   OUT=<dir> URL=<u1>  (several: URLS="<u1> <u2>")
##  OUT=<dir>      where the pages and MANIFEST.txt go (a scratch directory)
##  URL=<u>        one pointer; URLS="<u1> <u2>" for several - make keeps only the LAST of a repeated URL=
##  QUESTION=<q>   the research question the pages are read for (its number, NNNN - feature 303), recorded on the sources-consulted ledger
##  REFRESH=1      fetch again even where the page cache holds a copy younger than seven days
	@if [ -z "$(OUT)" ] || [ -z "$$URL$$URLS" ]; then printf 'make source-pages: OUT=<dir> and URL=<u> (or URLS="<u1> <u2>") are required\n' >&2; exit 2; fi
	@set -f; $(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record source-pages "$(abspath $(OUT))" $(if $(URL),"$$URL",) $$URLS $(if $(or $(QUESTION),$(Q)),--question "$${QUESTION:-$$Q}",) $(if $(SOUGHT),--sought "$$SOUGHT",) $(if $(REREAD),--reread "$$REREAD",)

source-outcome: ## [project] record what came of reading a source page on the host-wide sources-consulted ledger and the attempts log - every page a research pass reads (features 288, 312)   URL=<u> OUTCOME=cited:<key>|rejected:<why>|nothing-found|unreadable|pending [QUESTION=<NNNN>] [SOUGHT=<what was looked for>]
	@if [ -z "$$URL" ] || [ -z "$$OUTCOME" ]; then printf 'make source-outcome: URL=<u> OUTCOME=<cited:key|rejected:why|nothing-found|unreadable|pending> are required\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record sources outcome "$$URL" "$$OUTCOME" $(if $(QUESTION),--question "$$QUESTION",) $(if $(SOUGHT),--sought "$$SOUGHT",)

uncited: ## [project] the uncited pages judged once, and the kept ones written up - DO=set (count; OUT= writes the URLs) | rule | fetch [LIMIT=n] | bundle OUT=<dir> [LIMIT=n] [START=n] | apply DIRS="<bundle> ..." | score DIR=<bundle> ANSWERS=<labels.json> | draft OUT=<dir> [START=n] | install DIRS="<draft> ..." | merge KEY=<dup> INTO=<kept key> | dedupe [DRY=1] | unkeep URL=<u> REASONS=<r,r> NOTE=<why> | requeue URL=<u> | copy-verdicts | stands URL=<u> NOTE=<why> | retire-cited KEY=<k> ACCESS=<state> NOTE=<why> | report (feature 312)   DO=<step>
	@if [ -z "$(DO)" ]; then printf 'make uncited: DO=set|rule|fetch|bundle|apply|score|draft|install|merge|dedupe|unkeep|requeue|copy-verdicts|stands|retire-cited|report is required\n' >&2; exit 2; fi
	@set -f; $(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record uncited $(DO) $(if $(filter set,$(DO)),$(if $(OUT),--write "$(abspath $(OUT))",),) $(if $(filter bundle draft,$(DO)),"$(abspath $(OUT))" $(if $(START),--start $(START),),) $(if $(filter fetch bundle,$(DO)),$(if $(LIMIT),--limit $(LIMIT),),) $(if $(filter apply install,$(DO)),$$DIRS,) $(if $(filter score,$(DO)),"$(DIR)" "$(ANSWERS)",) $(if $(filter merge,$(DO)),"$$KEY" "$(INTO)",) $(if $(filter dedupe,$(DO)),$(if $(DRY),--dry,),) $(if $(filter unkeep,$(DO)),"$$URL" "$(REASONS)" "$$NOTE",) $(if $(filter requeue,$(DO)),"$$URL",) $(if $(filter stands,$(DO)),"$$URL" "$$NOTE",) $(if $(filter retire-cited,$(DO)),"$$KEY" "$(ACCESS)" "$$NOTE",)

cite-uncited: ## [project] an uncited source's entry moved to the works cited, keeping its number, when a footnote first cites it - then write its Used for: line (feature 312)   KEY=<registry key>
	@if [ -z "$$KEY" ]; then printf 'make cite-uncited: KEY=<the uncited entry'"'"'s key> is required\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record uncited cite "$$KEY"

attempts: ## [project] what a source was tried for and what came of it, and the filter's verdict on it - by URL, registry key, or question - BEFORE you read it again (feature 312)   URL=<u> | KEY=<k> | Q=<NNNN>
	@if [ -z "$$URL$$KEY$$Q" ]; then printf 'make attempts: URL=<u>, KEY=<k> or Q=<NNNN> is required\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record attempts show $(if $(URL),--url "$$URL",$(if $(KEY),--key "$$KEY",--q "$$Q"))

archive: ## [project] archive ONE cited URL now into the private source archive - the served bytes, the whole page, its text - and write its manifest row (feature 309; the record build refuses a cited URL with none); FILE=, the file a session downloaded, is archived where the site does not serve the page   URL=<u> [KEY=<registry key not yet written>] [FILE=<path>]
	@if [ -z "$$URL" ]; then printf 'make archive: URL=<u> is required\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record archive url "$$URL" $(if $(KEY),--key "$$KEY",) $(if $(FILE),--file "$$FILE",)

archive-sources: ## [project] archive every cited URL with no copy yet (resumable; run it in the background) - or REPORT=1, the coverage table without fetching; GM=1, the GM's matched files copied in; CONSULTED=1, the uncited pages feature 312's filter KEPT, and no other (features 309, 312)   [WORKERS=4] [KEPT=<table of page pictures downloaded already: viewer URL, tab, file>] [REPORT=1] [GM=1] [CONSULTED=1 [LIMIT=<n>]]
	@if [ -n "$(CONSULTED)" ]; then $(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record archive consulted $(if $(LIMIT),--limit $(LIMIT),) --workers $(or $(WORKERS),4); else $(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record archive $(if $(REPORT),report,$(if $(GM),gm-copies,backfill --workers $(or $(WORKERS),4) $(if $(KEPT),--kept "$$KEPT",))); fi

archive-inbox: ## [project] the GM's downloads in /host-l7r-repo/academic-sources/ archived, the push confirmed, then removed from it - run at the start of every research pass; a NEW download waits until you give its keys (feature 309)   [MATCH="<file>=<key>[,<key>] ..."] [NONE="<file> ..."]
	@set -f; set --; for m in $$MATCH; do set -- "$$@" --match "$$m"; done; for n in $$NONE; do set -- "$$@" --none "$$n"; done; \
	$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record archive inbox "$$@"

semantic-index: ## [project] build or update the semantic index of the record and the archive - only new or changed passages embedded, its shards committed to the archive and pushed (feature 447; BGE-M3, run locally, half the cores; Rust since 449 T138)   [SHARD=<s>] [LIMIT=<n>]
	@set -f; set --; for s in $$SHARD; do set -- "$$@" --shard "$$s"; done; \
	$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record semantic build "$$@" $(if $(LIMIT),--limit "$(LIMIT)",)

semantic-find: ## [project] the passages of the record and the archive nearest a question by meaning, in any language - each with its file, place and opening words; beside archive-find, never in its place (feature 447)   Q="<question>" [K=<n>]
	@if [ -z "$$Q" ]; then printf 'make semantic-find: Q="<question>" is required\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record semantic find "$$Q" $(if $(K),--k "$$K",)

research-search: ## [project] THE local search before the web: the meaning search (a question per language) and the text search (term sets, every term required) over the record and the archive in one call, merged by source, each printed once with its best passage and what found it; a call prints a batch and counts the rest, and under KEY= the next call prints the next batch, never one already shown (feature 447 amendment 3)   Q="<english>" [Q_JA="<日本語>"] [Q_ZH="<中文>"] [Q_KO="<한국어>"] [TERMS="a|b;c|d"] [KEY=<question key>] [LIMIT=<archive sources, 15>] [RECORD_LIMIT=<pages, 5>]
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record search $(if $(Q),--q "$$Q",) $(if $(Q_JA),--q "$$Q_JA",) $(if $(Q_ZH),--q "$$Q_ZH",) $(if $(Q_KO),--q "$$Q_KO",) $(if $(TERMS),--terms "$$TERMS",) $(if $(KEY),--key "$$KEY",) $(if $(LIMIT),--limit "$(LIMIT)",) $(if $(RECORD_LIMIT),--record-limit "$(RECORD_LIMIT)",)

archive-find: ## [project] does the archive already hold it? by URL, registry key, or words in the archived text - names each copy's local path; exit 1 when nothing is held (feature 309: look here BEFORE the web)   URL=<u> | KEY=<k> | TERMS="a|b" (every term required; one term per call to try alternatives)
	@if [ -z "$$URL$$KEY$$TERMS" ]; then printf 'make archive-find: URL=<u>, KEY=<k> or TERMS="a|b" is required\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record archive find $(if $(URL),--url "$$URL",) $(if $(KEY),--key "$$KEY",) $(if $(TERMS),--terms "$$TERMS",)

downloads-ingest: ## [project] on the GM's word "ingest": the marks in the GM's copy of the download list recorded in research/to-download/, then the inbox archived (feature 313)   [KEEP="<ids>"] [DROP="<ids>"] [MARK="<id>=<downloaded|partial|paywalled|not-found> ..."]
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record downloads ingest --keep "$(KEEP)" --drop "$(DROP)" --mark "$$MARK"

# PROCESS: DOWNLOAD_COPY_MARKED_BY_GM.sync_alone_writes
# PROCESS: DOWNLOAD_COPY_MARKED_BY_GM.marks_ingested_first
downloads-sync: ## [project] on the GM's word "sync": the GM's copy of the download list replaced from research/to-download/ - refused while it holds anything not ingested (feature 313)
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record downloads sync

downloads-tag: ## [project] tag every download-list entry [money] or [diagram] after its number, derived from the questions its Rests-on line points at (the GM, 2026-10-20); download-add tags a new entry itself
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record downloads tag

# PROCESS: DOWNLOAD_COPY_MARKED_BY_GM.list_appended
# PROCESS: DOWNLOAD_COPY_MARKED_BY_GM.both_links
download-add: ## [project] append a source only the GM can fetch at the end of the canonical download list, under the next number taken under a host-wide lock (feature 313)   FILE=<draft.md, entries headed "### NEW. <the work>">
	@if [ -z "$(FILE)" ]; then printf 'make download-add: FILE=<draft.md> is required - entries headed "### NEW. <the work>", each with a link line, "- Fallback:", "- **Rests on it:**" naming research/questions/<file>, and "- Blocked by:"\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record downloads add "$(FILE)"

access-tags: ## [project] what can be got of each source - open, gm-full, gm-partial, paywalled, bot-refused, down, gone, never-read - derived from the archive, the registry and the GM's marks (feature 313)   [KEY=<key|download:ID>] [JSON=1] | SET=<state> KEY= DATE=<YYYY-MM-DD> REASON="<what it rests on>"
	@if [ -n "$(SET)" ]; then $(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record access-tags set "$$KEY" "$(SET)" "$(DATE)" "$$REASON"; \
	else $(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record access-tags report $(if $(KEY),--key "$$KEY",) $(if $(JSON),--json,); fi

sources-consulted: ## [project] every earlier read of a source page, with its outcome, from the sources-consulted ledger - by URL, or by registry key (feature 288)   URL=<u> | KEY=<regex>
	@if [ -z "$$URL$$KEY" ]; then printf 'make sources-consulted: URL=<u> or KEY=<regex> is required\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record sources lookup $(if $(URL),--url "$$URL",) $(if $(KEY),--key "$$KEY",)

sources-import: ## [project] ONE TIME, idempotent: seed the sources-consulted ledger from the 2026-09-29 measurement and import the /tmp/l7r-check saves into the page cache (feature 288)
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record sources import

# PROCESS: STALE_TERMS_SEARCHED.searched_by_hand
stale-terms:    ## [project] after a value changed in a feature's spec, where does the OLD value still stand - look BEFORE a later review round   F=253 [AGAINST=<git ref>]
##  F=<feature>    the feature number or directory name under specs/
##  AGAINST=<ref>  compare with the feature directory at this git ref (default: what the previous review round saw)
	@if [ -z "$(F)" ]; then printf 'make stale-terms: F=<feature> is required - e.g. make stale-terms F=253\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record stale-terms "$(F)" --clone "$$(git rev-parse --show-toplevel)" $(if $(AGAINST),--against "$(AGAINST)",); test $$? -le 1

size-table:     ## [project] every drawn rect, wall gap and stroke of a Mode A plan in feet (3 px = 1 ft) - run BEFORE size-audit (Rust since 449 T174, `l7r-mode-a`)   PLAN=pool/<subject>.svg
##  PLAN=<svg>     the plan's SVG, relative to the skill directory or absolute
	@if [ -z "$(PLAN)" ]; then printf 'make size-table: PLAN=<plan svg> is required - e.g. make size-table PLAN=pool/<tier>/<name>/<name>.svg\n' >&2; exit 2; fi
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" mode-a size-table "$(abspath $(PLAN))"

review-accept:  ## [project] record a review finding as deliberately LEFT, with a reason - logged like an escape   MAP=<map> FINDING=<id> REASON="..."
##  MAP=<map>        the pool map whose last settlement-review verdict raised the finding
##  FINDING=<id>     the finding's id, as that verdict record names it
##  REASON="..."     why it is left; at least two words and eight characters
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" reviews prereq accept --clone "$$(git rev-parse --show-toplevel)" --map "$(MAP)" --finding "$$FINDING" --reason "$$REASON" && $(LOGBYPASS) permitted "review-accept $(MAP) $${FINDING}: $$REASON"

review-paired-gate:  ## [project] the settlement-review's paired gate - green, running, red, or probe-failed (the probe of live runs did not run: unknown, never red, its fix on stderr; 474 T02), exit 0 whichever; UNIT= a unit's own, its review tree snapshot's gate where `make verify` took one (451 T164)   [UNIT=<unit>]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" reviews prereq gate-state --clone "$$(git rev-parse --show-toplevel)" $(if $(UNIT),--unit "$(UNIT)",)

ledger-owed:     ## [project] every check pass logged in this repository with no row in the review ledger, each with the row to add (feature 371); WRITE= writes them from each reply, SUBJECT= (a prompt's head) or AGENT= (agent ids) only those passes, the rest left owed (464 T87); BEFORE= only the passes dated before that day, listed or written, a write taking every session's (502 T71); COMMIT= commits the rows written alone, another cycle's uncommitted rows left in the tree (467 T42)   [WRITE="<where you recorded what you did>"] [SUBJECT="<the passes' prompt head>"] [AGENT="<id> ..."] [BEFORE=<YYYY-MM-DD>] [COMMIT="<message>"]
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" reviews ledger-owed --ledger "$$(git rev-parse --show-toplevel)/docs/records/review-ledger" $(if $(BEFORE),--before "$(BEFORE)",) $(if $(WRITE),--write "$$WRITE" --by-hand $(if $(if $(BEFORE),,$(CLAUDE_CODE_SESSION_ID)),--session "$(CLAUDE_CODE_SESSION_ID)",) $(if $(SUBJECT),--subject "$$SUBJECT",) $(if $(AGENT),--agent "$$AGENT",) $(if $(COMMIT),--commit "$$COMMIT",),)

# PROCESS: REVIEW_OWED_ON_OCCASION.dispatch_answered
dispatch-dropped: ## [project] record that a dispatch a guard refused is no longer wanted, so the turn may end (feature 385 T22)   TYPE=<agent type> BUNDLE=<path> WHY="<reason>"
	@"$$(git rev-parse --show-toplevel)/scripts/hooks/l7r-guard.sh" dropped drop --root "$$(git rev-parse --show-toplevel)" --type "$(TYPE)" --bundle "$(BUNDLE)" --why "$$WHY"

review-cost:     ## [project] a finished review agent's wall time and tokens - the ledger's cost cells (feature 294)   AGENT=<agent id>
##  AGENT=<id>  the agent id the Agent tool's result names
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" reviews review-cost --agent "$(AGENT)"

review-census:   ## [project] is each review check pulling its weight? the ledger's totals by check (feature 294)
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" reviews census --root "$$(git rev-parse --show-toplevel)"

# PROCESS: REVIEWER_CALIBRATION.unread_said
# PROCESS: REVIEWER_CALIBRATION.remeasured
reviewer-calibration: ## [project] each reviewer's calibration, one measure for every reviewer (479 T13, plan D22): its runs, pass rate, wording-only fixes, capped rounds by the round arbiter's ruling and the overturns its `reviewer` field records (479 T29) and regression marks naming a change it passed, read against the GUESS lines   [JSON=1]
##  JSON=1   the figures as the one JSON line docs/process/REVIEWER_CALIBRATION/measurements.jsonl records
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" reviews calibration --root "$$(git rev-parse --show-toplevel)" $(if $(JSON),--json,)

review-verdict:  ## [project] a review check's LAST act - write the unit's verdict record   UNIT=<unit> VERDICT=PASS|NEEDS-WORK|NOT-REVIEWABLE [FINDINGS=<json file>] [SCOPE=change]
##  UNIT=<unit>        the owed unit reviewed (its prompt's UNIT: line; MAP= is the same field)
##  VERDICT=<v>        PASS, NEEDS-WORK or NOT-REVIEWABLE
##  FINDINGS=<file>    a JSON list of {"id", "severity", "what"}; ids default to F1, F2, ...
##  SCOPE=change       a change-scoped round's verdict (`make review-fixed`): written into the record as `scoped`, carrying it if clean
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" reviews prereq verdict --clone "$$(git rev-parse --show-toplevel)" --unit "$(or $(UNIT),$(MAP))" --verdict "$(VERDICT)" $(if $(FINDINGS),--findings-file "$(FINDINGS)",) $(if $(SCOPE),--scope "$(SCOPE)",)

review-fixed:    ## [project] a sheet edit that fixed ONLY building-review nitpicks owes a change-scoped adversarial round, not a full one: writes its prompt (451 T199)   UNIT=<unit> FINDING="<ids>"
##  UNIT=<unit>        the owed building-review unit, after `make verify` snapshotted the sheet as edited
##  FINDING="<ids>"    the nitpick ids of its last verdict the edit fixed; refused if any is not a nitpick, or an error or questionable one is open
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" reviews prereq fixed --clone "$$(git rev-parse --show-toplevel)" --unit "$(or $(UNIT),$(MAP))" --finding "$$FINDING"

# PROCESS: REVIEW_OWED_ON_OCCASION.ruling_discharges
review-discharge: ## [project] the round arbiter's accept recorded as the discharge of owed glyph-checks, each bound to its kind's marks as drawn now: the owed list drops them while those marks stay so (449 T377)   RULING=<trigger> UNITS="<unit> ..."
##  RULING=<trigger>   the arbiter's ruling, an `accept` a feature records (e.g. ask:glyph-occasions-emit-449-T351)
##  UNITS="<u> ..."    the owed glyph-check units it accepts; all or none are recorded
	@if [ -z "$(RULING)" ] || [ -z "$$UNITS" ]; then printf 'make review-discharge: RULING=<trigger> and UNITS="<unit> ..." are required - e.g. make review-discharge RULING=ask:glyph-occasions-emit-449-T351 UNITS="glyph-check--well--county-magistracy-example"\n' >&2; exit 2; fi
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" reviews discharge --root "$$(git rev-parse --show-toplevel)" --ruling "$(RULING)" $$UNITS

parts-sweep:     ## [tests] run each split guard suite at 1, 2, 3 and 8 parts and report any count whose result differs - after a suite's cases change; never in the gate   [SUITES="test-pair-hooks.sh ..."]
	@set -f; bash tests/hooks/parts_sweep.sh $$SUITES

subagent-cache:  ## [project] what subagents write to the prompt cache fresh, per agent type, and the repeated text in their bundles (feature 383 amendment 6)   [SINCE=YYYY-MM-DD]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure subagent-cache $(if $(SINCE),--since $(SINCE),)

wave-report:     ## [project] a workflow wave's cost - each agent's first-request cache read and write, the main session's wakes - against the last hand-launched wave (feature 383 amendment 7)   [WF=<.../workflows/wf_*>]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure wave-report $(if $(WF),--run $(WF),)

# Timed with date +%s, not $$SECONDS: make's shell is sh, where SECONDS is unset.
# The ratchet and the budget judge warm, selective runs only; raise the budget only with a measurement.
quick:           ## [tests] tier 2: the fast tree checks (no Python test remains since feature 449 T211; pytest is gone since T213, ruff since T158)
	@$(call TIMED,quick,quick,$(MAKE) --no-print-directory _quick)

# make quick's checks, timed whole by `quick` into its Phase line (feature 451 T153)
# THE DERIVED FILES (451 T198): each file `make done`'s preflight regenerates is checked here too, so a stale one fails a builder's
# closing checks naming its regenerate command instead of costing a red `make done` (0.4-0.7 s each warm, 2026-12-12; pinned by `derived_quick.rs`, a scan of `check tree-scans`).
# PROCESS: GATE_PREFLIGHT_FIRST.derived_in_quick
# PROCESS: GATE_PREFLIGHT_FIRST.quick_engine_last
# PROCESS: SPEC_LINTED_BEFORE_REVIEW.run_before_round
# THE CHEAP CHECKS FIRST (477 T409): the text, size and ident checks, then the tree-wide ones, then
# the derived files; `mode-a building-programs --check` last, as it builds `l7r-mode-a` from this tree's sources where stale (342 s
# cold in pool tree b4, 2026-12-12; every other line 0.07-3.4 s), so a red on md-size or process-idents comes back in seconds.
# PROCESS: HOUSE_STYLE_CORRECTED.delta_fails_quick
# PROCESS: MAP_CHECKS_WAIT_ON_SWITCH.map_paths_skipped
_quick:
	@$(MAKE) --no-print-directory _doc-checks
	@g="$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh"; "$$g" switches map-skip "make quick's mode-a building-programs --check" || "$$g" mode-a building-programs --check
	@printf '\n\033[1mquick: clean\033[0m - `make done` before pushing.\n'
	@$(STATE) green-local quick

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
	  printf "  \033[1mmake rust-test CRATE=rust/mode_a\033[0m  the pool sweep: every pool sheet through its tier's checks\n"; \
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
.PHONY: review-yield cohort-seeds task-add task-tag task-unstart task-withdraw set-down where-time task-time callgrind measure-compare how-sure census tier-counts task-progress land-batch fix-yield
review-yield:     ## [performance] each review check's passes, findings acted on / dismissed / deferred, author-missed, hours and tokens, from the ledger   [SINCE=2026-09-26]
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure review-yield $(if $(SINCE),--since $(SINCE),)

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

rust-changed:    ## [tests] the correctness tier's Rust tests (461 T188; the GM 2026-11-29: "That feels like something that could come later in develop to main unless we have good reason to believe we're likely to have frequent downstream problems based on real precedent"): make rust-test RUST_OWN=develop, only the crates whose own files (their sources, a workspace manifest, a declared read, a file they compile in) changed since develop, not the crates built on them; every crate runs at the develop-to-main promotion
rust-changed: RUST_OWN = develop
rust-changed: rust-test

lint-changed:    ## [tests] the correctness tier's lint (464 T101: lane-26, -27, -29 and -30 each reached develop with a lint red the tier never ran, and turned their batch red at the landing; since 464 T153 its red is REPORTED on the run and moved lines, never ejected, the develop-to-main batch's one fix-up mending it): l7r-gate rust lint --own develop, clippy over only the crates whose own files changed since develop - 462 T609's own-crate lint, the landing tier's LINT_OWN - the crates built on them not linted, each crate once; the rest of make static stays at the landing tier
	"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" rust lint --own develop

rust-test:       ## [project] cargo test over the Rust phases' crates (or CRATE=<dir>), in the shared target directory - a bare cargo is refused like a bare pytest (feature 444 T17); only the crates whose sources, test binary or declared reads moved since their last green run, the rest's result reused (449 T93); ONLY= hands its words to the test binaries as name filters, a builder's run of the tests its change reaches, kept as no crate's green (451 T435) but as its own, the same words on the same code not run again (489 T61); RUST_OWN=<rev> tests only the crates whose own files changed since its merge base with HEAD, not the crates built on them (461 T188)   [CRATE=tests/fixtures/rust/fixture] [ONLY="<module::path> ..."] [RUST_OWN=<rev>] [FRESH=1 REASON="..."]
	$(FRESH_ESCAPE)
	@"$$(git rev-parse --show-toplevel)/scripts/gates/meets-staging.sh" compile; [ $$? -ne 3 ]
	"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" rust test $(if $(CRATE),--crate "$(CRATE)",) $(if $(ONLY),--only "$$ONLY",) $(if $(RUST_OWN),--own "$(RUST_OWN)",)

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

# PROCESS: COVERAGE_FLOOR_FULL.landing_tier_only
# THE FIRST TIER (feature 451 T308, the GM 2026-11-26: the full rigor belongs where work reaches main, not where a builder's tree
# hands in). A builder's tree runs this and nothing heavier: the changed crates' tests, lint and format - no coverage
# build, no hook-suite fan-out. Measured 2026-11-26: of a three-builder run's compile minutes coverage builds were 57.9 and coverage
# runs 19.8 against lint 33.2 and test builds 6.2, and every memory and compiler peak fell where three trees were in a coverage build
# at once. The second tier is the landing's gate (make land), once over the batch carried into the lane's tree.
# IT FORMATS BEFORE IT CHECKS, AND ASKS THE LINE BAR (feature 462 T586, the GM 2026-11-28: "twenty minutes as the floor of a tiny change
# is unacceptable"; docs/records/measurements/2026-11-28/small-task-floor/results.md, cut 5): 3 of the six smallest tasks paid a format-only red
# and the re-run it forced, and 461 T110 and T153 first met the 1,000-line bar at make builder-done. So its first step rewrites the
# changed Rust files of the crates named (format --changed, one line naming them; first, so the tests and lint are kept on the
# formatted text) and it runs no format --check - that stays the landing tier's, make static's.
# LINT IS NOT OFFERED (462 T613; docs/records/measurements/2026-11-29/t582-lint-slot-waits/results.md): on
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
# check process-idents --delta judges the whole tree (about 4 s measured, 2026-12-09) and refuses only the problems naming a file of
# the tree's delta against develop's merge base, or an ident whose directory holds one; the rest are counted, the landing's.
# A build made before the flag answers with a usage exit (2): that is said and skipped, never a builder's red.
# WHAT COMPILES NOTHING WAITS FOR NO BUILD (516 T21): each of these checks, and the base and the comment test before them, runs a build of
# l7r-gate or l7r-rust there is (the launcher's L7R_GATE_AS_BUILT: the tree's own where it is current, else the newest kept one its HEAD
# holds). They took a median 78 s in the runs they ended: the first of them stood behind the shared build of staging's tools, over three
# minutes in one tree with nothing logged, or process-idents built the tree's own (78 builds in two days, a median 92 s). The cost: a
# rule of the check that the tree itself edits is not in the build that judges, so there a red is shown and does not count, and
# promotion asks a fresh build. A wait for a shared build is logged now, a Phase line of step `tool-wait`.
# PROCESS: CHECK_RUN_AT_LATEST_STAGE.comments_compile_nothing, CHECK_RUN_AT_LATEST_STAGE.dependents_at_validation, CHECK_RUN_AT_LATEST_STAGE.lint_at_validation
# PROCESS: CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests, CHECKS_RERUN_ONLY_WHAT_CHANGED.whole_left_to_coverage
# A COMMENT-ONLY CHANGE COMPILES NOTHING HERE (485 T58; the GM 2026-12-15: "if we're only updating comments then we should probably
# not even have the builders recompile, since that can happen at the promotion phase"): `l7r-gate rust comments` reads the delta
# against develop's merge base first (rust/gate/crates/rustc/src/rustc/comments.rs) - `comments` (every .rs file the same without its
# comments, doc comments too, every shell or Makefile change a # line, any .md line, any data file under docs/ (docs/settings/ aside)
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
# nothing and no slot is held for the wait. `go again`: a list was written, so it reads the tree afresh.
# A STEP ADDED HERE IS PAID FOR BY EVERY BUILDER, many times a day: docs/process/builder-step-checklist.md first, and its row in
# docs/settings/builder-steps.json, or the promotion refuses it.
# PROCESS: BUILDER_STEP_WEIGHED.row_judged
# A MANIFEST'S SECOND FEATURE SET IS TOLD BEFORE ANYTHING COMPILES (S1648), and asked only where a Cargo.toml under rust/ changed: the
# promotion compiles the batch before make static's scan reads it, and every batch after pays for the second build until then.
# PROCESS: RUST_BUILD_SETTINGS.one_feature_set
# A CONFLICT WITH staging IS TOLD BEFORE ANYTHING COMPILES (the GM, 2026-12-23): of 74 hand-ins that day 18 were refused for one, after
# their full checks, and 7 of those compiled and tested again. make rust-test and make crate-checks refuse it too, any
# compile being one its resolution owes again (the GM, 2026-12-24), but in a tree that is resolving one already (scripts/gates/meets-staging.sh).
# PROCESS: CONFLICT_ASKED_BEFORE_COMPILE.conflict_refused
# DOCUMENTS THAT MOVED WHILE THE TESTS RAN (S1831) are asked again by themselves, this many times at most: a builder writes its plan
# section beside the tests, and the whole green was lost for it 69 times on 2026-12-25.
# PROCESS: GUESS
# PROCESS: CHECK_RUN_AT_LATEST_STAGE.documents_moved_keep_green
DOCS_AGAIN = 3
# the crates that hold process-idents: where the tree edits one, builder-checks shows its red and does not count it
CHECKS_HELD = rust/gate/crates/checks rust/gate/crates/process_checks
FEATURE_SETS = rust/gate/crates/checks/src/checks/guard_deps/feature_sets.rs
builder-checks:  ## [static] the FIRST TIER, a builder's checks in its own tree - in a held tree, where CRATE= is given and code changed, refused at once where the work conflicts with staging's tip as its hand-in would (scripts/gates/meets-staging.sh; STAGING_CONFLICT_OK="<reason>" goes on), then a comment-only delta (l7r-gate rust comments, 485 T58) running the format alone, else the changed Rust files of every crate CRATE= names formatted first (rustfmt, one line naming what it rewrote; never red on format alone, 462 T586), then each crate's tests that reach what the delta changed and its declared readers of the tree - the whole crate where the change cannot be followed (its manifest, build.rs, a data file, a line no rule names); the correctness tier runs each changed crate whole (489 T80) -; a crate built on one of them is neither compiled nor tested here, the develop-to-main gate building and testing every crate (516 T03, T19; one you doubt: make rust-test CRATE= ONLY=), all reported, red if any is - before any of those, right after the format, every check that compiles nothing, a red among them ending the run with nothing compiled (497 T36): spec-lint over the whole of each spec file the tree touches (seconds; BUILDER_SPEC_LINT=0 skips it, 462 T629) and process-idents' problems naming the delta's files (a setting uncited, a citation without its summary, a stale baseline row; 477 T292), the lists of the touched idents written, md-size and the comment form, each asked of an l7r-gate there is, none built or waited for (516 T21), the test run reading the tree beside them and compiling only once they are green; each green is kept for exactly the files it read, which make builder-done confirms, and with no CRATE= the checks that compile nothing run alone (516 T01) - the function length and the 1,000-line bar are lint, promotion's - lint (BUILDER_LINT=1, which only a lint-repair brief names, 464 T153) and the push's audit-register row over the tree's delta (BUILDER_AUDIT_REGISTER=1, 451 T527) only on their knob, each run at the landing tier otherwise (462 T592, the GM 2026-11-29); no coverage: a builder writes its tests aiming at 100% and never measures it, the landing tier does (489 T69, the GM 2026-12-18, reversing 477 T678; BUILDER_COVER=1, the opt-in, covers the crates CRATE= names once every check above is green); no hook suites: those run once at the landing's gate over the batch (451 T308)   [CRATE="<dir> ..."]
	@top="$$(git rev-parse --show-toplevel)"; g="$$top/scripts/gates/l7r-gate.sh"; rc=0; b=; \
	q() { L7R_DELTA_BASE="$$b" L7R_GATE_AS_BUILT=1 "$$g" "$$@"; }; \
	b="$$(q rust base)" || b="$$(git rev-parse -q --verify refs/heads/develop >/dev/null && git merge-base HEAD develop)"; k=$$(q rust comments --base "$$b") || k=code; export L7R_GATE_KEPT_SAID=1; \
	$(if $(strip $(CRATE)),[ "$$k" != code ] || { "$$top/scripts/gates/meets-staging.sh" refuse; [ $$? -ne 3 ] || exit 1; };) \
	$(if $(strip $(CRATE)),q rust format --changed $(foreach c,$(CRATE),--crate "$(c)") || rc=1;) \
	quick() { held=$$("$$top/scripts/gates/builder-green.sh" tree) || rc=1; \
	$(if $(filter 1,$(BUILDER_AUDIT_REGISTER)),"$$g" check audit-register --delta "$$top" || rc=1;,printf 'builder-checks: audit-register runs at the landing tier (the push table of make land, the develop-to-main promotion), not here (462 T592, the GM 2026-11-29; BUILDER_AUDIT_REGISTER=1 runs it here)\n';) \
	$(if $(filter 0,$(BUILDER_SPEC_LINT)),,q check spec-lint --touched "$$top" || { rc=1; printf 'builder-checks: spec-lint (above) - the lane'"'"'s push-checks refuse these in a spec file this tree touches; label each figure as its line says and run this again (462 T629)\n'; };) \
	q check md-size --base "$${b:-HEAD}" || rc=1; \
	o=$$(q check process-idents --delta "$$top"); c=$$?; [ -z "$$o" ] || printf '%s\n' "$$o"; \
	case "$$o" in *"written: "*) held=$$("$$top/scripts/gates/builder-green.sh" tree) || rc=1 ;; esac; \
	if [ $$c -eq 2 ]; then printf 'builder-checks: process-idents --delta skipped - the l7r-gate that ran predates it (a usage exit); the landing runs the whole check (477 T292)\n'; \
	elif [ $$c -ne 0 ] && { ! git -C "$$top" diff --quiet HEAD -- $(CHECKS_HELD) || [ -n "$$(git -C "$$top" ls-files -o --exclude-standard -- $(CHECKS_HELD))" ]; }; then \
	  printf 'builder-checks: process-idents (above) does not count here - this tree edits that check, and the build that ran may lack the edit; mend what your change made, and promotion asks it of a fresh build\n' >&2; \
	elif [ $$c -ne 0 ]; then rc=1; fi; \
	[ -z "$$(git -C "$$top" diff --name-only "$${b:-HEAD}" -- 'rust/*Cargo.toml'; git -C "$$top" ls-files -o --exclude-standard -- 'rust/*Cargo.toml')" ] || q check feature-sets --delta "$$top" || { [ $$? -eq 2 ] && printf 'builder-checks: feature-sets --delta skipped - this tree'"'"'s l7r-gate predates it (S1648)\n'; } \
	  || { ! git -C "$$top" diff --quiet HEAD -- $(FEATURE_SETS) && printf 'builder-checks: feature-sets (above) does not count here - this tree edits that check'"'"'s own list, and the build that ran may lack the edit; make static asks it of a fresh build (S164)\n' >&2; } || rc=1; \
	q check comment-form --delta "$$top" || { [ $$? -eq 2 ] && printf 'builder-checks: comment-form --delta skipped - this tree'"'"'s l7r-gate predates it (477 T576)\n' || rc=1; }; }; \
	told() { [ $$rc -eq 0 ] || { [ "$$k" = comments ] || printf 'builder-checks: stopped before compiling - no test has run; mend every red above, then run this again (497 T36)\n' >&2; exit 1; }; }; \
	case "$$k$(if $(strip $(CRATE)),,-none)" in comments*) quick; told ;; \
	*-none) quick; told; printf 'builder-checks: no CRATE= named, so nothing was compiled or tested - each changed crate needs its own green: make builder-checks CRATE="<crate dir> ..."\n' ;; \
	*) exec 3>&1; $(if $(filter 1,$(BUILDER_COVER)),quick; told;) for step in $(if $(filter 1,$(BUILDER_COVER)),"test --cover-next","test --reaching") $(if $(filter 1,$(BUILDER_LINT)),lint,); do case "$$step" in \
	*--reaching) v=$$(mktemp) || exit 1; { quick >&3; echo "$$rc $$held" > "$$v"; case "$$rc$$o" in 0*"written: "*) echo go again ;; 0*) echo go ;; esac; } \
	  | "$$g" rust $$step $(foreach c,$(CRATE),--crate "$(c)") --after /dev/fd/4 4<&0 < /dev/null; t=$$?; read -r rc held < "$$v" || rc=1; rm -f "$$v"; told; [ $$t -eq 0 ] || rc=1 ;; \
	*) "$$g" rust $$step $(foreach c,$(CRATE),--crate "$(c)") || rc=1 ;; esac; done; \
	$(if $(filter-out 1,$(or $(BUILDER_COVER),0)),printf 'builder-checks: coverage not run - the landing tier measures it; write your tests aiming at 100%% (489 T69)\n';,if [ $$rc -eq 0 ]; then "$$g" rust cover $(foreach c,$(CRATE),--crate "$(c)") || { rc=1; printf 'builder-checks: coverage (above) - the landing tier refuses these lines in the crates you changed; drive each with a test, or delete it unreached (477 T678)\n'; }; else printf 'builder-checks: coverage not run - a red above first; run this again once it is mended (477 T678)\n'; fi;) ;; esac; \
	$(if $(filter 1,$(BUILDER_LINT)),,[ "$$k" != code ] || printf 'builder-checks: lint skipped - the correctness tier reports a lint red without ejecting it and the one fix-up of the develop-to-main batch mends it (464 T153); BUILDER_LINT=1 runs it here, on a lint-repair brief only\n';) \
	n=0; while [ $$rc -eq 0 ]; do \
	  "$$top/scripts/gates/builder-green.sh" record "$$held" $(CRATE); c=$$?; [ $$c -ne 0 ] || break; \
	  if [ $$c -ne 3 ] || [ $$n -ge $(DOCS_AGAIN) ]; then rc=1; printf 'builder-checks: green, but not kept (above) - run this again once the files stand still\n' >&2; \
	  else n=$$((n + 1)); printf 'builder-checks: the crates keep their green - the checks that compile nothing are asked again, of the documents as they stand now\n'; quick; fi; done; \
	exit $$rc

# PROCESS: CODE_COMMENT_SAYS_WHY.one_comment_form
# ONE RUST COMMENT FORM (477 T576, the GM 2026-12-15): plain `//`, no `///` or `//!`; `make builder-checks` and the hand-in refuse one
# a change wrote (`l7r-gate check comment-form --delta`), and this rewrites exactly those lines - ALL=1 every `.rs` file under rust/,
# a `//!` header running straight into code given a blank line after it: the workspace's one-time sweep.
comment-form-fix: ## [static] rewrite each `///` or `//!` this tree's change wrote to `//` (the one Rust comment form, 477 T576), the base the hand-in's, else the tree's own start in the pool, else develop's merge base (490 T43); ALL=1 sweeps every .rs under rust/   [ALL=1]
	@top="$$(git rev-parse --show-toplevel)"; g="$$top/scripts/gates/l7r-gate.sh"; b="$$("$$g" rust base)" || b="$$(git rev-parse -q --verify refs/heads/develop >/dev/null && git merge-base HEAD develop)"; L7R_DELTA_BASE="$${L7R_DELTA_BASE:-$$b}" "$$g" check comment-form $(if $(filter 1,$(ALL)),--all,--fix) "$$top"

# FR-008's timer (feature 449 T169): T99's method - each test alone, best of three, a fresh TMPDIR, timed around the process - which
# T160, T164, T167 and T168 each ran by hand. It reports and never refuses: time is never a gate (the GM's performance rule).
test-times:      ## [project] each test of a crate timed alone by T99's method (best of three, a fresh TMPDIR, around the process), those over FR-008's tenth of a second listed, a declared end-to-end test marked; reports, never refuses (449 T169)   CRATE=<dir>
	@if [ -z "$(CRATE)" ]; then printf 'make test-times: CRATE=<crate dir> is required - e.g. make test-times CRATE=rust/mode_a\n' >&2; exit 2; fi
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" rust test-times --crate "$(CRATE)"

format:         ## [static] rustfmt over the Rust phases' crates (feature 444 T17), or over CRATE=<dir>'s alone, or FILE=<path>'s alone - that file, not its mod children, with its crate's edition (451 T34)   [CRATE=<dir>] [FILE="<path> ..."]
	"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" rust format $(foreach c,$(CRATE),--crate "$(c)") $(foreach f,$(FILE),--file "$(f)")

# PROCESS: FUNCTION_SPLIT_BY_STEPS.asked_of_the_mender
lint-fix:       ## [static] clippy's machine fixes, then the format, then the strict lint, over CRATE=<dir>'s crates one after another (468 T73, T93): exit 0 says they now lint clean, and that a held tree holds no function refused as too long, nor one split from it, past the lower bar (rust fn-length --held, asked first with no compile; a tree no builder holds, the lane's, is not asked: 497 T37); the lane runs it in a red batch's own tree, a crate a call, before it asks a fix-up builder for lint, and commits what it changed as that builder's head start - or, every tooling crate clean, as the fix-up itself, no builder - builders do not lint   CRATE=<dir>
	@if [ -z "$(CRATE)" ]; then printf 'make lint-fix: CRATE=<crate dir> is required - e.g. make lint-fix CRATE=rust/gate/crates/lane\n' >&2; exit 2; fi
	@g="$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh"; rc=0; "$$g" rust fn-length --held || rc=1; \
	"$$g" rust lint --fix $(foreach c,$(CRATE),--crate "$(c)") || rc=1; exit $$rc

# THE PORT SWITCH (feature 444 amendment 8, FR-023; the GM 2026-11-07: "the functionality of a make done or a make land are both
# going to have to change temporarily"): at rust-only, make done rolls no map - no map-rolling test, no reference map, no floor that
# rolls a settlement - so nothing waits on the Python stages after the Rust front. `make port-integrated` throws it back.
PORT = $(eval PORT := $(shell $(SWITCH) state port 2>/dev/null || echo rust-only))$(PORT)
CPU_COUNT ?= $(shell nproc 2>/dev/null || echo 8)

# PYTEST IS GONE (feature 449 T213, after T211 deleted the last Python test and FR-001b, the GM 2026-11-10: "Yes delete everything except
# that group, please."): the gate's test phase (`test`, `test-full`), `test-file`, `durations` and `soak` ran pytest and are retired with
# it; the Rust crates' tests run under `make rust-test` and `make static`, the guard suites under `make hooks-test`.

# EVERY MAKE INVOCATION RECORDS ITS RUN (feature 406 T02, D161; the GM 2026-10-19: "it is notionally possible for us to see how
# often a tool is used"). The event log sees a target only when a session's Bash call runs it; one run from another target's
# recipe, from a script or from the idle timer left no trace. Each parse records its goals `ran` in <git dir>/tool-usage.jsonl
# (the default goal's name when none is given); `make -n` and `make -q` run nothing and record nothing. `make tool-yield` counts
# a target's runs from these lines alone and reads their outcomes from the event log. The line is the gate's (`l7r-gate log goals`,
# feature 449 T129), where a Python start on every parse was `usage_log.py`'s. It runs on develop's shared build and starts none: a parse
# that waited for a build held every command of a tree behind it, a filing for over six minutes on 2026-12-23.

# THE OUTERMOST MAKE'S GOAL, FOR WHAT A RECIPE LOGS (499 T33): set by the first make and kept by every make under it (`?=` leaves the
# environment's), so the tool store's asks.log (`scripts/hooks/lib/tool-store.sh`) names the target a build was asked for, which 499
# T31 could join only from holds.jsonl after the fact.
export L7R_MAKE_GOAL ?= $(firstword $(or $(MAKECMDGOALS),$(.DEFAULT_GOAL)))
ifeq (,$(findstring n,$(filter-out --%,$(firstword $(MAKEFLAGS))))$(findstring q,$(filter-out --%,$(firstword $(MAKEFLAGS)))))
_TOOL_YIELD_RAN := $(shell L7R_GATE_STALE_OK=1 L7R_GATE_NO_BUILD=1 L7R_GATE_TOOLS=1 "$(dir $(abspath $(firstword $(MAKEFILE_LIST))))scripts/gates/l7r-gate.sh" log goals $(or $(MAKECMDGOALS),$(.DEFAULT_GOAL)) >/dev/null 2>&1)
endif
