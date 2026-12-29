# The iteration switches and the validation tiers' settings; the hourly step-back turned off and on.

# PROCESS: SETTING_CHANGED_WITHOUT_TASK.trial_looked_at
# THE TRIAL A SET OPENS (529 T11), run by every recipe that sets a setting, after the value is written and before its commit: it finds what was
# set from the record, shows the trials it falls into and starts the figures of the hours before. Its exit is never asked: the value stands.
TRIAL_BEGAN = "$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure trials began --first "$$FIRST" --why "$$REASON" || :

switches:       ## [project] the iteration switches: claims, port and research, with reason, who and when (feature 132; research 451 T244), then the tiers' knobs as make tiers shows them (461 T130)
# PROCESS: BUILDER_STEP_WEIGHED.should_stated
# (a read, so it looks for no build that fits the tree, which took 0.6 of its 0.8 processor seconds, S2336)
	@$(UNBUILT) $(SWITCH) show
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
# recorded setting with its reason, changed in one place"): read from the COORDINATOR'S TREE'S .settings/switches.toml by every tree
# (rust/guard/shared/lane_facts/src/knobs.rs, the one reader), never from the environment - a variable on one make line reached one process.
# A READ RUNS UNBUILT (495 T35, `UNBUILT` below): a pool tree on staging ahead of develop in a tool source matches no kept build, so its
# first make tiers built karo-gate - 87 such builds, 18,653 s, on 2026-12-18 and 19 (the tool-build lines of karo-events/). A set judges.
# PROCESS: SETTING_CHANGED_WITHOUT_TASK.set_without_a_task
tiers:          ## [project] the knobs of the three branches (feature 461 T130, FR-012): check-tier-checks, check-tier-wait-s, land-tier-wait-s, review-tier, builders (the builder count, 461 T161; make builders-set), builder-reuse (fresh, warm: a builder kept warm across tasks, 462 T588), step-up-builders (the most builders one step up of the sampler adds, 0 for all the way, 501 T67), each with its value, reason, who and when, what it takes, what it sets and its place - a sheet of its own, the general sheet (.settings/sheets/) or never moved and why (529 T09) -, read from the coordinator's tree's .settings/switches.toml, which holds only those set to other than their default, by every tree of the repository; with SET= one knob is set in the coordinator's tree (refused in a pool tree or the lane's), a knob line written on the lane's log and the file committed and filed onto staging (527 T31) - an unknown knob or value refused with the list; a set opens a trial of the value, whose figures are taken by themselves (make trials)   [SET=<knob>=<value> REASON="<why>" [FIRST="<compiled|documentation|research>": the kinds of task put first for now, by which the trial is judged; none where left out]]
##  SET=<knob>=<value>  the knob to set - make tiers lists each with what it takes
##  REASON=<text>       why - recorded with who and when
	@gate="$(TOOLS_AT)/scripts/gates/karo-gate.sh"; \
	  if [ -z "$$SET" ]; then $(UNBUILT) "$$gate" lane tiers; exit $$?; fi; \
	  "$$gate" lane tiers set "$$SET" --why "$$REASON"; rc=$$?; [ $$rc != 2 ] || exit 2; $(TRIAL_BEGAN); \
	  MSG="chore: tiers $$SET - $$REASON" "$$gate" lane setting-filed || exit 1; \
	  exit $$rc
# A set's two files are committed and filed in the coordinator's tree alone; a builder's go in with its hand-in (S2635).
# PROCESS: CHECK_AGENT_PINS_ITS_TIER.set_by_command
agent-model:    ## [project] the model and effort each agent of .claude/agents runs on, from .settings/agent-models.json: with no word every agent, those not yet measured first, then the settings builder-model and builder-effort; with A= alone that agent's row; with WHY= one agent or several set, each one's row and its file's model and effort written together, then in one commit filed onto staging and develop at once from the coordinator's tree, no task owed and nothing compiled (S2635, S2875)   [A="<agent> ..." [MODEL=] [EFFORT=] WHY="<why>" [TRIED=] [WHERE=]]
##  A=<agents>       the agent, by its file's name in .claude/agents; several apart by spaces take the same words, all or none
##  MODEL=<model>    opus or sonnet, or session with EFFORT=session: whatever the session runs on; left out, as it is
##  EFFORT=<effort>  low, medium, high, xhigh or max; left out, as it is
##  WHY=<text>       why it moves - the old row's reason is refused
##  TRIED=<how>      trial (recorded cases run) or live (its real runs read); left out, a new model or effort is listed as not measured
##  WHERE=<record>   the record of the trial or the reading; with no TRIED=, the task that will read it
	@top="$$(git rev-parse --show-toplevel)"; gate="$(TOOLS_AT)/scripts/gates/karo-gate.sh"; \
	  if [ -z "$$MODEL$$EFFORT$$WHY$$TRIED$$WHERE" ]; then $(UNBUILT) "$$gate" check agent-models show "$$A"; exit $$?; fi; \
	  $(UNBUILT) "$$gate" check agent-models set "$$A" "$$MODEL" "$$EFFORT" "$$WHY" "$$TRIED" "$$WHERE" || exit $$?; \
	  if [ "$$($(UNBUILT) "$$gate" layout coordinator)" != "$$top" ]; then echo "not committed: this is not the coordinator's tree, so both files go in with this tree's own hand-in"; exit 0; fi; \
	  set -- $$A; who="$$*"; [ $$# -le 3 ] || who="$$# agents"; for a in "$$@"; do set -- "$$@" ".claude/agents/$$a.md"; shift; done; \
	  MSG="chore: agent-model $$who $$MODEL $$EFFORT - $$WHY" "$$gate" lane setting-filed .settings/agent-models.json "$$@"
# PROCESS: MEASURED_MAX_BUILDERS.count_recorded
# PROCESS: SETTING_CHANGED_WITHOUT_TASK.limit_raised_quickly
builders-set:   ## [project] THE BUILDER COUNT, one recorded setting (feature 461 T161): the builders at once - the count make builder-next and the pool-idle Stop guard keep filled and, plus the tiers' knob tree-spare (default 3, 499 T89), the pool's cap and the trees the cache sweep keeps warm - set as the tiers' knob builders (default 4) in the coordinator's tree's .settings/switches.toml and committed there, as make tiers SET= sets any knob; every tree of the repository and every hook read it at once, no restart; no environment variable is over it (511 T23); the repository's sampler steps the count kept filled below it while another container is busy (461 T231, make sampler shows it)   N=<count> REASON="<why>" [FIRST=, as make tiers takes it]
##  N=<count>      the builders at once, a whole number, at least 1
##  REASON=<text>  why - recorded with who and when
	@[ -n "$(N)" ] || { printf 'make builders-set: N=<count> is required - make builders-set N=<count> REASON="<why>" (make tiers shows the count now)\n' >&2; exit 2; }
	@$(MAKE) --no-print-directory tiers SET=builders=$(N) REASON="$$REASON"
# `lane setting-filed` commits the record alone and files it onto staging, in this recipe and that of `tiers`: a hand `git commit` stood on no
# branch, and the next checkout of staging in the coordinator's tree dropped the setting with it (527 T31).
_switch:
	@[ -n "$$REASON" ] || { printf '\n\033[1mREFUSED: a reason is required\033[0m - a reason someone will READ is a decision you have to defend.\n  make <target> REASON="..."\n\n'; exit 1; }
	@$(SWITCH) set $(AXIS) $(STATE) --why "$$REASON"
	@$(TRIAL_BEGAN)
	@MSG="chore: $$MSG - $$REASON" "$(TOOLS_AT)/scripts/gates/karo-gate.sh" lane setting-filed

# the switch's file, in $f; in $i the settings' index,
# whose line of the step-back says how a value of it is judged and changes at its first set (529 T11)
STEP_BACK_FILE = f=.settings/step-back.toml; i=.settings/CLAUDE.md; [ -f "$$i" ] || i=$$f
# PROCESS: SESSION_STEPS_BACK_HOURLY.switch_suspends
step-back-off:  ## [project] suspend the hourly step-back, not remove it: the hour comes due for nothing until step-back-on; the tripwire rulings stay (feature 405 T43)   REASON="..."
	@cd "$$(git rev-parse --show-toplevel)" && "$(TOOLS_AT)/scripts/gates/karo-gate.sh" reviews checkpoint switch off --why "$$REASON" && { $(TRIAL_BEGAN); } && $(STEP_BACK_FILE) && git add "$$f" "$$i" && git commit -q -m "chore: the hourly step-back suspended - $$REASON" -- "$$f" "$$i" && echo "committed $$f"
# PROCESS: SESSION_STEPS_BACK_HOURLY.switch_suspends
step-back-on:   ## [project] resume the hourly step-back (feature 405 T43)   REASON="..."
	@cd "$$(git rev-parse --show-toplevel)" && "$(TOOLS_AT)/scripts/gates/karo-gate.sh" reviews checkpoint switch on --why "$$REASON" && { $(TRIAL_BEGAN); } && $(STEP_BACK_FILE) && git add "$$f" "$$i" && git commit -q -m "chore: the hourly step-back resumed - $$REASON" -- "$$f" "$$i" && echo "committed $$f"
