# What waits on the GM, what the session owes, and the GM's corrections.

# PROCESS: GM_REVIEW_AFTER_LANDING.decisions_listed_first
gm-review:      ## [project] what waits on the GM: his questions, each with its level, when it was last said to him and how often - those escalation-check KEPT, then those OWED it (the session's) -, rows waiting on other work, and per feature the TO REVIEW rows (he may overturn) - feature 375   [F=<NNN> that feature's rows] [EXPLAIN=1 what needs the GM, or with F= each row in full] [ROW=<n>]
	@cd "$$(git rev-parse --show-toplevel)" && $(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" gm-review $(if $(EXPLAIN),explain $(F) $(ROW),list $(F))

# PROCESS: GM_REVIEW_AFTER_LANDING.question_judged
# PROCESS: GM_REVIEW_AFTER_LANDING.level_given
gm-question:    ## [project] put a question to the GM, on the one list that stands outside git: written OWED escalation-check (S1530)   Q="<the question>" SOURCE="<what raised it>" LEVEL=urgent|normal|know (something is lost while it waits; something waits on his answer; decided already, he need only have seen it) [ABOUT=<the task, feature or subject>] [WAITS="<what waits on it>"]
	@if [ -z "$$Q" ] || [ -z "$$SOURCE" ] || [ -z "$$LEVEL" ]; then printf 'make gm-question: Q=, SOURCE= and LEVEL= are required\n' >&2; exit 2; fi
	@cd "$$(git rev-parse --show-toplevel)" && $(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" gm-review question "$$Q" "$$SOURCE" "$$LEVEL" "$$ABOUT" "$$WAITS"

# PROCESS: GM_REVIEW_AFTER_LANDING.question_judged
gm-escalated:   ## [project] record escalation-check's verdict on an owed question: KEEP holds it for the GM (name it in the turn's final message) at the level the check gives, CUT closes it with the reason (feature 432)   ID=Q<n> VERDICT=KEEP|CUT REASON="<escalation-check's reason>" [LEVEL=urgent|normal|know]
	@if [ -z "$$ID" ] || [ -z "$$VERDICT" ] || [ -z "$$REASON" ]; then printf 'make gm-escalated: ID=, VERDICT= and REASON= are required\n' >&2; exit 2; fi
	@cd "$$(git rev-parse --show-toplevel)" && $(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" gm-review escalated "$$ID" "$$VERDICT" "$$REASON" "$$LEVEL"

# PROCESS: GM_REVIEW_AFTER_LANDING.answer_closes
gm-answered:    ## [project] the GM answered a question: closed once his words stand where they do their work (S1530)   ID=Q<n> WORDS="<his words, a cut marked [...]>" WHERE=<the task or the file that holds them>
	@if [ -z "$$ID" ] || [ -z "$$WORDS" ] || [ -z "$$WHERE" ]; then printf 'make gm-answered: ID=, WORDS= and WHERE= are required\n' >&2; exit 2; fi
	@cd "$$(git rev-parse --show-toplevel)" && $(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" gm-review answered "$$ID" "$$WORDS" "$$WHERE"

# PROCESS: GM_REVIEW_AFTER_LANDING.seen_by_his_word
gm-seen:        ## [project] the GM said that he has seen these `know` questions: closed, and one of another level never is (S1530)   IDS="Q<n> [Q<n> ...]"|all (every one said to him) WORDS="<his words>"
	@if [ -z "$$IDS" ] || [ -z "$$WORDS" ]; then printf 'make gm-seen: IDS= and WORDS= are required\n' >&2; exit 2; fi
	@cd "$$(git rev-parse --show-toplevel)" && $(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" gm-review seen "$$IDS" "$$WORDS"

# PROCESS: GM_REVIEW_AFTER_LANDING.answer_closes
gm-overtaken:   ## [project] events have settled a question to the GM: closed with the reason (S1530)   ID=Q<n> REASON="<what settled it>"
	@if [ -z "$$ID" ] || [ -z "$$REASON" ]; then printf 'make gm-overtaken: ID= and REASON= are required\n' >&2; exit 2; fi
	@cd "$$(git rev-parse --show-toplevel)" && $(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" gm-review overtaken "$$ID" "$$REASON"

# PROCESS: `COORDINATOR_KEPT_AWAKE.wait_for_conditions`
# PROCESS: GM_ESCALATIONS_FILTERED.one_off_owed
# ESCAPE RECORDED ELSEWHERE: FILING_WAITS_OK
owe:            ## [project] write a one-off you have put off onto the owed list, which a Stop hook reads - a file of the repository's common git directory, so it works while a gate runs (461 T143); a WHEN= that is a condition (make wait-for's forms) is read at once, and said where it already holds; the target waits on nothing, so run it in the foreground: make watchdog wakes the session once the condition holds, and the Stop and the prompt name the item as due (477 T397, 526 T20); a filing (make task-add, file-staged or tick) waits on nothing and is refused, its command named, but for a tick on a condition (494 T51)   WHAT="<what is owed>" and/or NOTE="<what is owed, or why>" [FILING_WAITS_OK="<on what>"] WHEN="<YYYY-MM-DD[THH:MM]; or a condition: on-develop:<F> T<n>[,T<n>] | landed:<F> T<n>[,T<n>] | ref:<ref> <commit> | batch:<lane batch>; or its trigger in words: only a date or a condition is reminded, and a task's landing said in words is refused, its condition named (489 T54)>"
	@root="$$(git rev-parse --show-toplevel)" && "$(TOOLS_AT)/scripts/hooks/karo-guard.sh" --escalation owe "$$root" "$$NOTE" "$$WHEN" "$$WHAT" "$$FILING_WAITS_OK"
owed:           ## [project] the owed list's open items, each with its id, its trigger and when it was owed (461 T143)
	@root="$$(git rev-parse --show-toplevel)" && "$(TOOLS_AT)/scripts/hooks/karo-guard.sh" --escalation owed "$$root"
# PROCESS: `COORDINATOR_KEPT_AWAKE.quiet_job`
quiet-job:      ## [project] run a script apart from the session, for work whose good end asks nothing of it (a landing, a filing, a sweep): it runs detached and the target returns at once; a good end wakes nobody and is said in the lane's log alone, and a failure, or a job that dies without a word, wakes the session; its output is kept under karo-lane/jobs in the git common directory. Work whose RESULT the session needs next runs with run_in_background as ever (feature 526 T20)   SCRIPT=<a file of shell commands> WHAT="<what it does>"
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" lane quiet-job
# PROCESS: SPEC_AMENDMENT_ONE_CYCLE.one_agent_runs_loop
spec-cycle: export F := $(value F)
spec-cycle: export WHAT := $(value WHAT)
spec-cycle: export HEADING := $(value HEADING)
spec-cycle: export LINES := $(value LINES)
spec-cycle: export TASK := $(TASK)
spec-cycle: export PLAN := $(PLAN)
spec-cycle:     ## [project] one spec or plan amendment, or a new feature's first spec, taken from its draft to FAITHFUL by a program the lane's runner starts, in a paperwork tree of its own: spec-amend drafts, spec-fidelity judges, and the end is one line said to the session (S2616)   F=<feature> WHAT="<what to draft>" HEADING="<the request.md section>" [TASK=T<n>] [PLAN=1] [LINES="<a first spec's Approved and Affects lines>"]
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" lane spec-cycle
# PROCESS: COORDINATOR_KEPT_AWAKE.desk_answers_first
desk:           ## [project] lay an ask for the coordinating session's helper, in place of doing it by hand, starting an agent whose end wakes the session, or writing to the session: a headless helper takes it within the minute and wakes the session only with news for the GM or what the session alone can do; EVERY= keeps one laid each 30 minutes (S1844)   ASK="<what to do or find out>" | EVERY=<file>|none
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" lane desk
# PROCESS: NO_POLLING.waiter_backgrounded
# PROCESS: `COORDINATOR_KEPT_AWAKE.wait_for_conditions`
wait-for:       ## [project] the conditional waiter, run with run_in_background: true - exits 0 (waking the session) the moment its condition holds, AT ONCE where it already holds as it starts; reads git refs and the lane's and pool's logs every KARO_WAIT_FOR_POLL_S (15, a GUESS knob) and gives up, exit 1 naming the wait to arm again, after KARO_WAIT_FOR_CEILING_S (5400, a GUESS knob; 0 none) (477 T397, the GM 2026-12-12, RN-188)   COND="on-develop:<F> T<n>[,T<n>] (each task's line on develop) | landed:<F> T<n>[,T<n>] (each task's hand-in on origin/main) | ref:<ref> <commit> (the ref at or past it) | batch:<lane batch> (the batch landed)" or OWED=<id> (an owed item's own WHEN=)
	@root="$$(git rev-parse --show-toplevel)" && "$(TOOLS_AT)/scripts/hooks/karo-guard.sh" --escalation wait-for "$$root" "$${OWED:-$$COND}"
# PROCESS: GM_ESCALATIONS_FILTERED.gm_news_kept
owed-done:      ## [project] close an owed item once it is done (461 T143); news for the GM, once they have answered it, by their words, which are looked up in the session's transcripts (S2388)   ID=<n> [NOTE="<what was done>"] | ID=<n> ANSWERED="<two words or more of the GM's, or of another session's message that name the GM; a cut marked [...]>"
	@root="$$(git rev-parse --show-toplevel)" && "$(TOOLS_AT)/scripts/hooks/karo-guard.sh" --escalation owed-done "$$root" "$(ID)" "$$NOTE" "$$ANSWERED"
# PROCESS: GM_ESCALATIONS_FILTERED.standing_change_ruled
stop-pass:      ## [project] pass the Stop hold standing now, over the lines it named and no others, its reason recorded for the process reviewer and written in no message   RULE=owed|unfiled WHY="<reason>"
	@root="$$(git rev-parse --show-toplevel)" && "$(TOOLS_AT)/scripts/hooks/karo-guard.sh" --escalation stop-pass "$$root" "$(RULE)" "$$WHY"

# PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question
question-miss: export MISS_WHY = $(WHY)
question-miss: export MISS_NONE = $(NONE)
question-miss:  ## [project] answer a correction of the GM's, as the runner's daily helper does: the question of docs/process/question-lists/ that should have caught it and why it did not, or the task that adds or rewords it, or the row whose cause it shares, or why his words correct nothing; a question's second miss files the task that rewords it (S1784, S1791)   ID=<n> LIST=<list> Q=<number> WHY="<why>" | ID=<n> TASK=<id> [LIST=<list> Q=<number>] | ID=<n> JOIN=<n> | ID=<n> NONE="<why>"
	@root="$$(git rev-parse --show-toplevel)" && "$(TOOLS_AT)/scripts/hooks/karo-guard.sh" --escalation question-miss "$$root" "$(ID)" "$(LIST)" "$$Q" "$$MISS_WHY" "$(TASK)" "$$MISS_NONE" "$(JOIN)"
question-misses: ## [project] the record of what the GM had to correct: his words, the work, the question that missed it and why, and how many were no correction (S1784)
	@root="$$(git rev-parse --show-toplevel)" && "$(TOOLS_AT)/scripts/hooks/karo-guard.sh" --escalation question-misses "$$root"
question-day: export MISS_FAILED = $(FAILED)
question-day: ## [project] {internal} the lane's runner closes a day of the GM's corrections: the rows open two days file one task, and the page of what was answered is written and named (S1791)   SINCE=<utc> [FAILED="<why the helper did not finish>"]
	@root="$$(git rev-parse --show-toplevel)" && "$(TOOLS_AT)/scripts/hooks/karo-guard.sh" --escalation question-day "$$root" "$(SINCE)" "$$MISS_FAILED"

# PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
COMPLAINT_ASK = @root="$$(git rev-parse --show-toplevel)" && "$(TOOLS_AT)/scripts/hooks/karo-guard.sh" --escalation $@ "$$root" "ID=$$ID" "WORDS=$$WORDS" "CALLED=$$CALLED" "GONE=$$GONE" "AT=$$AT" "RUN=$$RUN" "MOST=$$MOST" "LEAST=$$LEAST" "HOURS=$$HOURS" "WORK=$$WORK" "COUNTS=$$COUNTS" "STANDIN=$$STANDIN" "BESIDE=$$BESIDE" "CHEAT=$$CHEAT" "PASSES=$$PASSES" "GOOD=$$GOOD" "NOGOOD=$$NOGOOD" "SOURCES=$$SOURCES" "VERDICT=$$VERDICT" "WHY=$$WHY"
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

promise-ruled:  ## [project] record escalation-check's ruling (MODE PROMISE) on a standing change in how the session works, counted by make audit (461 T143); a FILE ruling names `<feature> T<n>` and tags its open box [bugfix], the policy's class, a title or a task with no open box refused naming make task-add BUGFIX= (461 T224)   RULING=ALREADY-ENFORCED|EXTEND|FILE|NOT-ENFORCED PROMISE="<its words>" NAMED="<the guard, or the task filed>"
	@root="$$(git rev-parse --show-toplevel)" && "$(TOOLS_AT)/scripts/hooks/karo-guard.sh" --escalation promise-ruled "$$root" "$(RULING)" "$$PROMISE" "$$NAMED"

# PROCESS: GM_REVIEW_AFTER_LANDING.review_recorded
# PROCESS: GM_REVIEW_AFTER_LANDING.overturn_moves_row
gm-reviewed: export GM_WORDS = $(WORDS)
gm-reviewed:    ## [project] the GM has reviewed a feature's rows; OVERTURN=<row> TO=<feature> turns one into an open row there (feature 375); ROW=<n> marks that one row alone; WORDS= his words when a session marks a row he discussed   F=375 [OVERTURN=<n> TO=<NNN> | ROW=<n>] [WORDS="<the GM's words>"]
	@if [ -z "$(F)" ]; then printf 'make gm-reviewed: F=<feature> is required\n' >&2; exit 2; fi
	@cd "$$(git rev-parse --show-toplevel)" && $(if $(ROW),$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" gm-review reviewed-row "$(F)" "$(ROW)",$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" gm-review reviewed "$(F)" $(if $(OVERTURN),"$(OVERTURN)" "$(TO)",))
