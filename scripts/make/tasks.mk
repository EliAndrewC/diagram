# The tasks and features: filed, started, moved, ticked, set down.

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
task-add:       ## [project] file a task with the next free id, as a file of its own, tasks/F385.T07.md in the feature: F=385 KIND=<kind>/<domain> TITLE="..." (its header takes TYPE="<what the work is on: Hook, Lane, ...>", asked once specs/ has its open/features/ and refused where missing, 498 T37, SORT="<the sort of work, as: changed>", by which the questions of its types' lists in docs/process/question-lists/ are written into the file, refused where missing with the sorts there are, none asked of a Speed-up or a Token-efficiency, 502 T04, S1090, SPEEDUP=no:"<why>", asked where its title or BENEFIT= speaks of time, processor or memory and TYPE= has no Speed-up, S1576, TOKENS=no:"<why>", asked where they speak of tokens or context and TYPE= has no Token-efficiency, S1816,WAITS="S118 F123.T118" and FILES=, its text SECTION=, whose own header's fields are added, a likely misspelled one warned of; make task-files lists them, 498 T06, T33) [FORM=file with no F=: a standalone task, $$(scripts/gates/l7r-gate.sh find S12)] (KIND: the kind of change it makes - structural, mechanism, local, speed or docs - and tooling or map, written [kind: <kind>/<domain>] after its leading tags; asked of every box, refused where missing, a FOLD_INTO= note excepted; make pre-review-figures counts a landed change's follow-ups by it, 477 T343) [FIGURES="<each figure the line asks for>" POPULATION="<how many there are, the share read>" BEFORE="<what waits for it>": the filing checklist that stands in place of the plan review where no code lands, asked of every measurement and KIND=docs filing but one of TYPE=Measurement, whose question list holds them and which is refused them, S1104, its last item (what is left) the builder's, 489 T89; one that names code in LANDS_CODE= refused] [LANDS_CODE="<what of it needs a compiler>"|none, asked of any other filing, or answered by FILES=: none files it as docs, for a builder that compiles nothing; DOCS_MINUTES=<n>: how long the part that needs none would take as a task of its own, filed apart from docs-apart-min (make tiers) on, S1539] [CLOSE_OUT=T<n>: a close-out's fix round of T<n>, held from the run list until make builder-brief CLOSE_OUT=T<n> takes it, 490 T62] [PROCEDURE=<name>: the procedure its builder runs, written [procedure: <name>] after the kind tag; a name with a docs/process/procedures/<name>.md, or one of research, implementation, tooling, documentation with none (the default runs), refused otherwise, 485 T02; process-decision-conversion's filing also names the ident's directory in its header's touches, 485 T18] [SECTION=<file with {T} for the id>] RESEARCH=sources|physical|"physical, sources"|rendering (what research the task's own work does, asked of every filing: it searches the internet for new sources, and waits while research is put off; it decides something drawn and owes the boxes; neither, work on the record and the sources it holds, S1565) [PERF=1: a performance task, its box tagged [perf] and the questions of docs/process/question-lists/speed-ups.md written into it, as TYPE="Speed-up" writes them, no SORT= asked, S1528] [BUGFIX=1: a process bugfix, its box tagged [bugfix], the scheduling policy's class, 461 FR-011] [BLOCKING=1: a defect blocking the lane, a runner or the tools every session runs, its box tagged [blocking], ranked above every class, 461 T228; a KIND=local/ or BUGFIX=1 filing is asked it, PERF=1 or BLOCKING=0 (neither), and a KIND=speed/ one is tagged [perf], 501 T23] [DETECTION=1: a task closing a gap the session found by hand, its box tagged [detection], held by no filing hold (the pause, FILINGS=on, a run list's end: it joins the run list after make prioritize's names) and ranked first after an owed repair, its filing time kept for make lane, 477 T626] PRIORITY=first|"last: <reason>"|no (whether the GM's words call it a priority, asked of every box and FOLD_INTO= note but a close-out's: first puts it at the head of make prioritize's list, last at its end, no gives no place and is refused where the title quotes him saying so, 511 T22) [BENEFIT="<n> min/day|turns/day, <source>": a performance task's expected benefit, asked of every [perf] or PERF=1 filing, its rank within the class, 461 T220; BENEFIT_OK="<reason>" for an unknown, written [benefit: unknown, GUESS]] [REGRESSES=<commit sha>|"<feature> T<n>": a defect a change caused, written [regresses: <ref>], the mark make task-time's and make feature-report's regression rate counts, 471 T18] [FILES="<paths>": the files it touches beside its title's; the feature's open tasks whose line or queue entry names the same files or crate are told as ones it could fold into, never refused, 477 T25] [FOLD_INTO=T<n>: a small finding written as a note in open task T<n>'s file, in place of a task of its own - no id, no plan section; make plan-section prints it with T<n>'s; refused only where T<n> is no open task of the feature, 477 T26; a T<n> another pool tree holds, or whose hand-in waits on its landing, is told and its note marked late, which T<n>'s tick keeps open as a box of its own, T<n><letter>, 477 T37]; make quick's checks run over what it wrote and a line they newly fail withdrawn and refused (451 T19), escape QUICK_OK="<reason>"; a title naming a lane batch's finding a task already carries refused naming that task (468 T117), escape DUPLICATE_OK="<reason>"; a title read as a trivial finding (a lint, a wording, a doc line) refused, fixed in the filer's own commit (468 T152), escape TRIVIAL_TASK_OK="<why>"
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

# PROCESS: CHECKS_DECIDE_THEN_FREEZE.silent_check_closed
check-closed:   ## [project] close the checks in flight on a page or pop-up whose agent went silent (the freeze names it)   SUBJECT=q:0105|modal:sheet/bath REASON="<why>" [AGENT=<id> a check you stopped yourself, closed though not silent]
	@if [ -z "$$SUBJECT" ] || [ -z "$$REASON" ]; then printf 'make check-closed: SUBJECT=<q:NNNN or modal:<registry>/<slug>> and REASON="<why>" are required\n' >&2; exit 2; fi
	@cd "$$(git rev-parse --show-toplevel)" && scripts/gates/l7r-gate.sh checks-close "$$SUBJECT" "$$REASON" $(if $(AGENT),"$(AGENT)",)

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

section-sha:    ## [project] {internal} the digest of one task's plan section, which a decision preflight records   F=375 T=T13
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" plan section-sha "$(F)" "$(T)"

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

# PROCESS: GM_REVIEW_AFTER_LANDING.rows_by_tool
accept:         ## [project] accept a finding with a reason - the work goes on; recorded with its task, or by its words in rulings/ (feature 375, S1526)   F=375 FINDING="<what>" REASON="<why it can stand>"
	@if [ -z "$(F)" ] || [ -z "$$FINDING" ] || [ -z "$$REASON" ]; then printf 'make accept: F=, FINDING= and REASON= are required\n' >&2; exit 2; fi
	@cd "$$(git rev-parse --show-toplevel)" && $(UNBUILT) scripts/gates/l7r-gate.sh gm-review accept "$(F)" "$$FINDING" "$$REASON"

filing-labels: ## [project] how rightly new tasks are typed (S1711), a look the promotion's runner files as a task when it is due (make tiers: filing-look-every, filing-look-sample): alone, a sample of the tasks filed since the last look, no label shown, for a reader to type by docs/process/question-lists/types.md; LABELS=<file of "<id>: <type>, <type>"> prints where the filing gave others; RULED=<file of "<id>: wrong | incomplete | reader - <why>"> too writes the rows and the shares   [LABELS=<file>] [RULED=<file>] [COUNT=<n>]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure filing-labels --root "$$(git rev-parse --show-toplevel)" $(if $(LABELS),--labels "$(LABELS)",) $(if $(RULED),--ruled "$(RULED)",) $(if $(COUNT),--count "$(COUNT)",)

feature-report: ## [project] where a feature's time and dispatches went, as a table, from the event log, the run log and git (its timing columns read the lines that feed the task time breakdown, make task-time, 451 T243)   F=375 [TRANSCRIPT="<jsonl> ..."] [SINCE=<ISO>] [UNTIL=<ISO>] [WRITE=1]
##  F=<NNN>            the feature
##  TRANSCRIPT=<files> session transcripts to convert where the event log has no lines (a feature before 375)
##  SINCE= UNTIL=      ISO UTC bounds on the events read (a transcript holding more than this feature)
##  WRITE=1            also write specs/open/features/NNN-*/report.md, which every closing route asks for, and its report/ parts where it is split, every file written said (462 T630)
	@if [ -z "$(F)" ]; then printf 'make feature-report: F=<feature number> is required\n' >&2; exit 2; fi
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure feature-report --root "$$(git rev-parse --show-toplevel)" "$(F)" $(foreach t,$(TRANSCRIPT),--transcript "$(t)") $(if $(SINCE),--since "$(SINCE)",) $(if $(UNTIL),--until "$(UNTIL)",) $(if $(WRITE),--write,)

tunables: ## [project] every claim whose value is ours - GUESS (searched, silent), UNRESEARCHED, CONVENTION - with its figure: a goal and a knob a fixing pass may move (feature 417 T28)   [UNDER=<file or dir>] [ALL=1 keeps claims with no figure] [COUNT=1] [INLINE=1 lists the numbers inside functions no claim states]
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" tunables --root "$$(git rev-parse --show-toplevel)" $(if $(UNDER),--path $(UNDER),) $(if $(filter 1,$(ALL)),--all,) $(if $(filter 1,$(COUNT)),--count,) $(if $(filter 1,$(INLINE)),--inline,)

research-backlog: ## [project] the research backlog: every UNRESEARCHED claim and page item (not yet searched, a guess drawn meanwhile - distinct from a GUESS, searched and silent), by the code file it belongs to; a port stage works its own at its end - while the research switch is deferred, lists them and does not search (feature 451 T236, T244, the GM 2026-11-25)   [STAGE=<a hamlet stage, e.g. seat, or a path glob>] [FILE=1 files a standalone Research task for every entry that has none, one a file]
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" research-backlog --root "$$(git rev-parse --show-toplevel)" $(if $(STAGE),--stage "$(STAGE)",) $(if $(filter 1,$(FILE)),--file,)

impl-check: ## [project] a research-record feature's changed questions, each with the claims citing it and their verdicts, and what its close still owes (feature 378)   F=<n>   [FILE=1 files the standalone task that holds what is missing, so that the feature closes without it]
	@if [ -z "$(F)" ]; then printf 'make impl-check: F=<feature number> is required - e.g. make impl-check F=343\n' >&2; exit 2; fi
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" impl-check "$(F)" $(if $(filter 1,$(FILE)),--file,)
