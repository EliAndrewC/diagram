# The karo project's operations: `make help` lists them, `make docs` writes docs/generated/make-targets.html from the `##` lines.
# A target's `##` line is published help text: keep notes and escape markers off it.
# PROCESS: RECIPE_COMMENT_NEVER_RUNS.comment_runs_nothing
# Comments go above a target as `#` lines. A recipe's `: "..."` string is shell, so a backtick or $$( in it RUNS.
# A .PHONY name with no rule still exits 0, a caller passing having run nothing: retire a target's .PHONY entry with its rule
# (tests/hooks/test-make-only-hooks.sh section 7 fails on one, feature 449 T223).

# FREE TEXT REACHES A RECIPE THROUGH THE ENVIRONMENT, NEVER THROUGH A QUOTED SHELL WORD (feature 449 T186): `--units "$(UNITS)"`
# put a claim key holding `well` in backticks inside a double-quoted shell word, so the shell ran `well` and the bundle refused.
# Each name below is made a simple variable holding its text as given (make no longer expands a $ in it) and exported, and a
# recipe reads it as "$$NAME", which the shell expands once and never reads again. A list (URLS, MATCH, ...) is split by the shell
# with globbing off (`set -f`, then an unquoted $$NAME or a loop over it), one argument a word as before, so a `?` or `*` in a URL
# stays itself. A recipe naming one as $(NAME) outside an $(if ...) test fails tests/hooks/test-make-only-hooks.sh section 6; a
# path, a number, an id or an enum stays $(NAME) (the plan's T186 list).
FREE_TEXT = UNITS WITH KEYS KEY CLASS KIND SUBJECT REASON GROWTH_REASON SPREAD NOTE WHY WORDS TITLE MSG FINDING OLD NEW RESULT \
	FIXED_BY OUTCOME SOUGHT SOURCE STATUS WRITE LINE Q Q_JA Q_ZH Q_KO QUESTION TERMS K MARK URL REVIEW APPROVED REREAD \
	ARBITER_OK PREFLIGHT_OK REF_WHY SET_DOWN_OK HOLD_OK MISSING_OK NOT_OWED_OK PLAN_REVIEW_OK KEY_CAP_OK WRITE_CAP_OK \
	CHECK_ORDER_OK URLS MATCH NONE SHARD EXTRA IMAGES DIRS LAND SUITES PERF_LATER_OK DEFER_FORM_OK QUICK_OK BY OVER NAME ALSO ITEM \
	WHAT FILING_WAITS_OK LEFT QUOTE FILES ANSWERED
$(foreach v,$(FREE_TEXT),$(if $(filter command line environment,$(origin $(v))),$(eval override $(v) := $$(value $(v)))$(eval export $(v))))

# PROCESS: REVIEWER_NOTE_NEVER_LOST.marks_in_shared_store
# A NAME NOBODY GAVE IS EMPTY (530 T23): make itself sets some 60 names for compiling C (AS=as, CC=cc, GET, LINT), so a recipe's $(AS)
# read `as` where no AS= was given, and make note-mark was refused every time. All go here but MAKE and its kin; one given on the command
# line or in the environment stays. For the same reason no variable below takes the name of a target's argument.
# PROCESS: DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at
# SHELL STAYS TOO (S2174): make runs every recipe with it, and it is one of those names where the caller's environment holds none, as the
# watchdog's does not; undefined, no target ran there, the looks at process changes among them. Make itself reads no other of them.
$(foreach v,$(filter-out MAKE% .% SHELL,$(.VARIABLES)),$(if $(filter default,$(origin $(v))),$(eval undefine $(v))))

.PHONY: rust-changed lint-changed hooks-changed audits state-push state-restore modal-bundle modal-prepass done docs static format guard _reference _quick bypass-audit quick page-check tick claim open-features audit guard-edit context-ok guard-log scratch-sweep cache-clean disk-sweep disk-audit hooks-test guard-messages \
	 switches _switch research-deferred research-open tiers tiers-init \
	 idle-tests \
	 help \
	 ci-status gated-check

# PROCESS: POOL_TREES_KEPT_BUSY.runner_dispatches
# A STANDALONE TASK NAMES ITS OWN HOME (498 T24): `T=S123` needs no F=, and an exported SPECIFY_FEATURE, or an F= given, is another
# feature's. The recipes take the key `standalone` where a feature's number stands. Exported, as make exports an F= given:
# `restart-override` and `run-stop` read it from the environment, which a bare override never reaches (S1564).
ifneq ($(filter S0% S1% S2% S3% S4% S5% S6% S7% S8% S9%,$(firstword $(T))),)
override export F := standalone
endif

# THE RUST CHECKS REUSE A CRATE'S LAST GREEN RESULT BY DEFAULT (feature 449 T93; the GM 2026-11-11: "being able to reuse things which have
# already been compiled, and also the results of tests which have already run so that we don't have to run them again, is exactly what we
# should be doing"): a crate's test, cover, lint and dead run again only when its sources, the crates it builds from, or what its tests
# declare they read moved (`rust/gate/crates/rustc/src/rustc.rs`). Every crate fresh is an escape that states its reason and is recorded
# (`FRESH=1 REASON="..."`), or `make done FULL=1`'s own logged path; `INCREMENTAL=0` and `FULL` on these targets once turned reuse off silently.
FRESH_ESCAPE = $(if $(FRESH),$(LOGESCAPE) FRESH "$$REASON",@:)
static rust-test counters-inert: export KARO_RUST_FRESH := $(if $(FRESH),1,$(KARO_RUST_FRESH))
done: export KARO_RUST_FRESH := $(if $(FULL),1,)

# WHERE THE TOOLS STAND (S2834): this tree; for a project with no tools of its own, the running build (`make running-build`), named by its
# own Makefile, which then includes this one. A recipe starts a tool's script as "$(TOOLS_AT)/scripts/...", and reads or writes the project's
# files from the tree's top.
# PROCESS: HOOK_AND_GUARD_BRANCH.running_build_named
TOOLS_AT ?= $$(git rev-parse --show-toplevel)

STATE_WRITE = "$(TOOLS_AT)/scripts/gates/karo-gate.sh" state write

# the logs the tools write and read, from the tree's top (`rust/guard/shared/text/src/logs_dir.rs` names each)
LOGS = .tooling/logs

COHORT_FRESH = 4

# ---- iteration switches (.settings/switches.toml) ----
SWITCH = "$(TOOLS_AT)/scripts/gates/karo-gate.sh" switches

done land: export DISK_OK := $(DISK_OK)
# THE FLOOR BUILDS A NEVER-BUILT GUARD (451 T286): its call is often a tree's first of its own guard binary (hooks run the mirror's), and
# past the hook limit (45 s, passed by a cold build at load 56 on 2026-11-26) it died with none built; KARO_GUARD_COLD_SECS (600, a GUESS
# knob: ten times the slowest cold build the guard suite has measured, 60.0 s on 2026-11-11) bounds the wait and the build instead.
# PROCESS: GATE_ASKS_FREE_DISK.asked_first, GATE_ASKS_FREE_DISK.floor_waits_for_guard
DISK_FLOOR = $(if $(DISK_OK),$(LOGESCAPE) DISK_OK "$$DISK_OK",@KARO_GUARD_COLD_SECS="$${KARO_GUARD_COLD_SECS:-600}" "$(TOOLS_AT)/scripts/hooks/karo-guard.sh" --scratch-sweep floor </dev/null)
SCRATCH_TREES = "$(TOOLS_AT)/scripts/hooks/karo-guard.sh" --scratch-sweep trees </dev/null

# READ UNBUILT (470 T83, 472 T34): a quick read or write whose answer no landing trusts as a verdict - plan-section, task-add,
# builder-next, lane, tiers, help - runs develop's shared tools build (KARO_GATE_TOOLS) where the tools are on, else the tree's own
# binaries stale or not (KARO_GATE_STALE_OK, which task-add's runs of quick's lines inherit, the l7r-building-maps line among them), building
# only where a tree has none; the landing's gate builds and judges afresh. WHY: each waited on a build slot for its tool's build -
# task-add 152 waits, 7,216.5 s, plan-section 59, 2,577.0 s, builder-next 9, 511.6 s in the 24 h to 2026-12-03T06:00Z
# (docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-03/472-t15-lane-width/waits.txt); 45 of task-add's 59 build holds from 2026-12-02T19:13Z were l7r-building-maps,
# for quick's building-programs line, which reads nothing task-add writes and runs on the same binary with and without its line.
# Not tick (it judges) nor owe / owed-done (karo-guard.sh, another launcher).
# Since 2026-12-23 every arbiter, tree, repair-moot, withdrawal, GM-question, review-row and research-record command too (511 T76, by hand on
# the GM's word: "we *never* recompile or retest our tooling unless there's a strong reason"): a builder closing a repair whose tree was
# ahead of the kept builds waited 15 minutes in line for a compiler token to write one line. Your own unlanded change of such a command
# is tried by its crate's tests, or by scripts/gates/karo-gate.sh called directly.
# The planning, task and reading commands since 2026-12-23 too: make decide built the whole gate tool in three builders' trees at once,
# 18 to 22 minutes each. Left on the tree's own build: tick and the checks (they judge), docs, process-refs and the claims writers (a
# check compares what they write).
# test-makefile-layout.sh case 10 holds every arbiter and record recipe to it but the ones it names: a judge, or a writer of a file a check compares.
# A CALLER THAT ASKS FOR THE TREE'S OWN BUILD (`KARO_GATE_OWN_BUILD=1`) has no other named here (S1921): the launcher takes develop's copy
# where both are set, so a task that moved a page and the program's path to it could run no such recipe on its own code. The launcher
# still passes the setting over where the task changed no tool.
# PROCESS: TOOL_BUILD_SHARED_BY_CONTENT.unchanged_tool_not_built
UNBUILT = $(if $(KARO_GATE_OWN_BUILD),,KARO_GATE_TOOLS=1 KARO_GATE_STALE_OK=1)

# PROCESS: BUILDER_TREES_FROM_POOL.task_left_out
# THE TASK LEFT OUT IS THE TREE'S OWN (S2903): these targets are about the task a builder's tree is held for, so one run there with no T=
# or no F= takes them from the pool's registry, and the tool says which it took. Not here, since their T= is another task or their F= alone
# means something: land, land-batch, builder-brief, builder-tree and its kin, task-move, prioritize, claims-carry, found-by, task-time's
# and procedure-*, whose tree is held for the close-out and not for the task T= names. A run of any other goal beside them takes nothing.
OWN_TASK_GOALS = decide plan-section builder-done verify tick task-start task-unstart task-withdraw task-tag approach-withdraw section-sha
OWN_FEATURE_GOALS = plan-delta
OWN_GOALS := $(if $(filter-out $(OWN_TASK_GOALS) $(OWN_FEATURE_GOALS),$(MAKECMDGOALS)),,$(MAKECMDGOALS))
OWN_ASK :=
ifeq ($(filter $(OWN_TASK_GOALS),$(OWN_GOALS)),)
OWN_ASK := $(if $(OWN_GOALS),$(if $(F),,feature))
else ifneq ($(STEP)$(HEADING),)
OWN_ASK := $(if $(T)$(F)$(SPECIFY_FEATURE),,feature)
else
OWN_ASK := $(if $(and $(T),$(F)),,task)
endif
ifneq ($(OWN_ASK),)
OWN_TOOK := $(shell $(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" builder-tree left-out "$(if $(filter feature,$(OWN_ASK)),feature,$(T))" "$(F)" "$(SPECIFY_FEATURE)")
ifneq ($(OWN_TOOK),)
override export F := $(firstword $(OWN_TOOK))
override export T := $(if $(filter feature,$(OWN_ASK)),$(T),$(word 2,$(OWN_TOOK)))
endif
endif

# A STEP TIMED INTO ITS PHASE LINE (feature 451 T153; the GM 2026-11-22: "we want everything measured so we know where our time goes"):
# $(call TIMED,<src>,<step>,<command>) runs the command, then hands its span and exit to the one Phase writer, and exits as it did
# (its lines feed the task time breakdown, make task-time, 451 T243)
TIMED = t0=$$(date +%s.%N); $(3); rc=$$?; "$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure event-log phase --root "$$(git rev-parse --show-toplevel)" --src $(1) "$(2):$$t0:$$(date +%s.%N):$$rc" >/dev/null 2>&1; exit $$rc

LOGBYPASS = "$(TOOLS_AT)/scripts/gates/karo-gate.sh" log bypass '$(MAKECMDGOALS)$(if $(FULL), FULL,)'

# PROCESS: GUARD_ESCAPE_STATES_REASON.reason_floor
# PROCESS: GUARD_ESCAPE_STATES_REASON.escape_recorded
LOGESCAPE = @bash -c '. "$$0/scripts/hooks/lib/guardlog.sh"; \
  printf "%s" "$$2" | "$$0/scripts/gates/karo-gate.sh" escape reason-ok >/dev/null || { \
    printf "BLOCKED: %s needs a REASON (two words, eight characters) - it is what a later audit reads.\n" "$$1" >&2; \
    guard_log make blocked "$$2" "$$1-no-reason"; exit 2; }; \
  guard_log make escaped "$$2" "$$(printf "%s" "$$1" | tr "[:upper:]_" "[:lower:]-")"' "$(TOOLS_AT)"

QUICK_BUDGET = 60

.PHONY: review-yield task-add task-tag task-unstart task-withdraw set-down where-time task-time callgrind measure-compare how-sure tasks-landed trials trial-figures trial-look census tier-counts task-progress land-batch fix-yield

# THE TARGETS stand in scripts/make/<subject>.mk; scripts/make/CLAUDE.md says which file holds which. A new target goes into its
# subject's file and that file's row of the index. Every tool that reads the targets reads them through `karo_text::makefile`, which
# follows the lines below: `include $(MAKE_PARTS)<subject>.mk`, one a line, in this form alone. A PROJECT'S OWN TARGETS (S2834) are the
# files its scripts/make/project.mk includes in the same way by PROJECT_PARTS, the folder beside the Makefile that make was started on; every
# project has that file.
MAKE_PARTS := $(dir $(abspath $(lastword $(MAKEFILE_LIST))))scripts/make/
PROJECT_PARTS := $(dir $(abspath $(firstword $(MAKEFILE_LIST))))scripts/make/
include $(PROJECT_PARTS)project.mk
include $(MAKE_PARTS)gate.mk
include $(MAKE_PARTS)rust.mk
include $(MAKE_PARTS)switches.mk
include $(MAKE_PARTS)upkeep.mk
include $(MAKE_PARTS)files.mk
include $(MAKE_PARTS)hooks.mk
include $(MAKE_PARTS)hooks-test.mk
include $(MAKE_PARTS)measure.mk
include $(MAKE_PARTS)tasks.mk
include $(MAKE_PARTS)plans.mk
include $(MAKE_PARTS)lane.mk
include $(MAKE_PARTS)trees.mk
include $(MAKE_PARTS)builders.mk
include $(MAKE_PARTS)queue.mk
include $(MAKE_PARTS)tiers.mk
include $(MAKE_PARTS)reviews.mk
include $(MAKE_PARTS)gm.mk
include $(MAKE_PARTS)process.mk
include $(MAKE_PARTS)builder-checks.mk

# EVERY MAKE INVOCATION RECORDS ITS RUN (feature 406 T02, D161; the GM 2026-10-19: "it is notionally possible for us to see how
# often a tool is used"). The event log sees a target only when a session's Bash call runs it; one run from another target's
# recipe, from a script or from the idle timer left no trace. Each parse records its goals `ran` in <git dir>/tool-usage.jsonl
# (the default goal's name when none is given); `make -n` and `make -q` run nothing and record nothing. `make tool-yield` counts
# a target's runs from these lines alone and reads their outcomes from the event log. The line is the gate's (`karo-gate log goals`,
# feature 449 T129), where a Python start on every parse was `usage_log.py`'s. It runs on develop's shared build and starts none: a parse
# that waited for a build held every command of a tree behind it, a filing for over six minutes on 2026-12-23.

# THE OUTERMOST MAKE'S GOAL, FOR WHAT A RECIPE LOGS (499 T33): set by the first make and kept by every make under it (`?=` leaves the
# environment's), so the tool store's asks.log (`scripts/hooks/lib/tool-store.sh`) names the target a build was asked for, which 499
# T31 could join only from holds.jsonl after the fact.
export KARO_MAKE_GOAL ?= $(firstword $(or $(MAKECMDGOALS),$(.DEFAULT_GOAL)))
ifeq (,$(findstring n,$(filter-out --%,$(firstword $(MAKEFLAGS))))$(findstring q,$(filter-out --%,$(firstword $(MAKEFLAGS)))))
_TOOL_YIELD_RAN := $(shell KARO_GATE_STALE_OK=1 KARO_GATE_NO_BUILD=1 KARO_GATE_TOOLS=1 "$(MAKE_PARTS)../gates/karo-gate.sh" log goals $(or $(MAKECMDGOALS),$(.DEFAULT_GOAL)) >/dev/null 2>&1)
endif
