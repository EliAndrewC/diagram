# The iteration switches and the validation tiers' settings; the hourly step-back turned off and on.

# PROCESS: SETTING_CHANGED_WITHOUT_TASK.trial_looked_at
# THE TRIAL A SET OPENS (529 T11), run by every recipe that sets a setting, after the value is written and before its commit: it finds what was
# set from the record, shows the trials it falls into and starts the figures of the hours before. Its exit is never asked: the value stands.
TRIAL_BEGAN = "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure trials began --first "$$FIRST" || :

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
tiers:          ## [project] the knobs of the three branches (feature 461 T130, FR-012): hand-in-base (clone, origin, staged), start-base (origin, develop), check-tier-checks, check-tier-wait-s, land-tier-wait-s, review-tier, builders (the builder count, 461 T161; make builders-set), builder-reuse (fresh, warm: a builder kept warm across tasks, 462 T588) and slot-wait-report-only (off, on: the sampler's build-slot waits only reported, stepping no builder down, 470 T106), host-io-report-only (off, on: the sampler's host io full avg300 only reported, stepping no builder down, 470 T119), step-up-builders (the most builders one step up of the sampler adds, 0 for all the way, 501 T67), each with its value, reason, who and when, what it takes, what it sets and its place - a sheet of its own, the general sheet (docs/settings/sheets/) or never moved and why (529 T09) -, read from the coordinator's tree's docs/settings/switches.json by every tree of the repository; with SET= one knob is set in the coordinator's tree (refused in a pool tree or the lane's), a knob line written on the lane's log and the file committed and, at hand-in-base staged, filed onto staging (527 T31) - an unknown knob or value refused with the list; make tiers-staged and make tiers-origin set both bases together; a set opens a trial of the value, whose figures are taken by themselves (make trials)   [SET=<knob>=<value> REASON="<why>" [FIRST="<compiled|documentation|research>": the kinds of task put first for now, by which the trial is judged; none where left out]]
##  SET=<knob>=<value>  the knob to set - make tiers lists each with what it takes
##  REASON=<text>       why - recorded with who and when
	@gate="$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh"; \
	  if [ -z "$$SET" ]; then $(UNBUILT) "$$gate" lane tiers; exit $$?; fi; \
	  "$$gate" lane tiers set "$$SET" --why "$$REASON"; rc=$$?; [ $$rc != 2 ] || exit 2; $(TRIAL_BEGAN); \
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
builders-set:   ## [project] THE BUILDER COUNT, one recorded setting (feature 461 T161): the builders at once - the count make builder-next and the pool-idle Stop guard keep filled and, plus the tiers' knob tree-spare (default 3, 499 T89), the pool's cap and the trees the cache sweep keeps warm - set as the tiers' knob builders (default 4) in the coordinator's tree's docs/settings/switches.json and committed there, as make tiers SET= sets any knob; every tree of the repository and every hook read it at once, no restart; no environment variable is over it (511 T23); the repository's sampler steps the count kept filled below it while another container is busy (461 T231, make sampler shows it)   N=<count> REASON="<why>" [FIRST=, as make tiers takes it]
##  N=<count>      the builders at once, a whole number, at least 1
##  REASON=<text>  why - recorded with who and when
	@[ -n "$(N)" ] || { printf 'make builders-set: N=<count> is required - make builders-set N=<count> REASON="<why>" (make tiers shows the count now)\n' >&2; exit 2; }
	@$(MAKE) --no-print-directory tiers SET=builders=$(N) REASON="$$REASON"
_tiers-switch:
	@[ -n "$$REASON" ] || { printf '\n\033[1mREFUSED: a reason is required\033[0m - a reason someone will READ is a decision you have to defend.\n  make tiers-$(WAY) REASON="..."\n\n'; exit 1; }
	@gate="$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh"; \
	  "$$gate" lane tiers $(WAY) --why "$$REASON"; rc=$$?; [ $$rc != 2 ] || exit 2; $(TRIAL_BEGAN); \
	  MSG="chore: tiers $(WAY) - $$REASON" "$$gate" lane setting-filed || exit 1; \
	  exit $$rc
# `lane setting-filed` commits the record alone and files it onto staging, in this recipe and the two above: a hand `git commit` stood on no
# branch, and the next checkout of staging in the coordinator's tree dropped the setting with it (527 T31).
_switch:
	@[ -n "$$REASON" ] || { printf '\n\033[1mREFUSED: a reason is required\033[0m - a reason someone will READ is a decision you have to defend.\n  make <target> REASON="..."\n\n'; exit 1; }
	@$(SWITCH) set $(AXIS) $(STATE) --why "$$REASON"
	@$(TRIAL_BEGAN)
	@MSG="chore: $$MSG - $$REASON" "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" lane setting-filed

# the switch's file as git knows it, in $f: git adds nothing past the link that docs/settings becomes once the folder is .settings/ (503 T101); in $i
# the settings' index, whose line of the step-back says how a value of it is judged and changes at its first set (529 T11)
STEP_BACK_FILE = if [ -L docs/settings ]; then f=.settings; else f=docs/settings; fi; i=$$f/CLAUDE.md; f=$$f/step-back.json; [ -f "$$i" ] || i=$$f
# PROCESS: SESSION_STEPS_BACK_HOURLY.switch_suspends
step-back-off:  ## [project] suspend the hourly step-back, not remove it: the hour comes due for nothing until step-back-on; the tripwire rulings stay (feature 405 T43)   REASON="..."
	@cd "$$(git rev-parse --show-toplevel)" && scripts/gates/l7r-gate.sh reviews checkpoint switch off --why "$$REASON" && { $(TRIAL_BEGAN); } && $(STEP_BACK_FILE) && git add "$$f" "$$i" && git commit -q -m "chore: the hourly step-back suspended - $$REASON" -- "$$f" "$$i" && echo "committed $$f"
# PROCESS: SESSION_STEPS_BACK_HOURLY.switch_suspends
step-back-on:   ## [project] resume the hourly step-back (feature 405 T43)   REASON="..."
	@cd "$$(git rev-parse --show-toplevel)" && scripts/gates/l7r-gate.sh reviews checkpoint switch on --why "$$REASON" && { $(TRIAL_BEGAN); } && $(STEP_BACK_FILE) && git add "$$f" "$$i" && git commit -q -m "chore: the hourly step-back resumed - $$REASON" -- "$$f" "$$i" && echo "committed $$f"
