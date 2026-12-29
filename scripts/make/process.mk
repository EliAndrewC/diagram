# The process decisions and the research claims in code: owed, bundled, checked; the decision quizzes and self-assessments.

claims-owed: ## [project] every research claim of the engine or the building-map procedures owed an impl-drift check (no index row, or its code or cited research moved since), and why   [KIND=process: the process claims, PROCESS: citations, in docs/process/claims-index.json - 479 T15]
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" claims --root "$$(git rev-parse --show-toplevel)" owed $(if $(KIND),--kind "$$KIND",)

claims-bundle: ## [project] the bundle impl-drift reads, copied out of the repository - dispatch it on the MANIFEST printed, which names the feature whose claims the round checks - F=, else none (never the active feature; a reply listing notes then refused) - for make claims-checked to read (477 T43)   MODULE=<file> | OWED=1 | UNITS="<key>,<key>"   [F=<feature>] [OUT=<dir>] [REASON="<why>" for claims not owed] [WITH="<path>::<qualname>,..." context] [PAGES="<question file>,..."]   [KIND=process: the process claims, PROCESS: citations, in docs/process/claims-index.json - 479 T15; IDENT=<IDENT> in their place of OWED=1 or UNITS=: every claim citing it owed process-drift, 485 T28; OLD=<IDENT>: beside them, that ident's decision.md and history.md as they stood before its conversion, 500 T98]
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" claims --root "$$(git rev-parse --show-toplevel)" bundle $(if $(OWED),--owed,) $(if $(MODULE),--module "$(MODULE)",) $(if $(UNITS),--units "$$UNITS",) $(if $(IDENT),--ident "$(IDENT)",) $(if $(OLD),--old "$$OLD",) $(if $(OUT),--out "$(abspath $(OUT))",) $(if $(REASON),--reason "$$REASON",) $(if $(WITH),--with "$$WITH",) $(if $(PAGES),--pages "$(PAGES)",) $(if $(F),--feature "$(F)",) $(if $(KIND),--kind "$$KIND",)

claims-checked: ## [project] record an impl-drift reply into the claims index, at the fingerprints its bundle read; a finding that says the pages are silent is held, unrecorded and unfiled, until the record's three nearest pages for its words are in the bundle - it names them and the claims-bundle PAGES= call (451 T218); its listed notes kept in the noted.jsonl of F=, the feature whose claims the round checks (477 T36), else of the feature the bundle's MANIFEST names; a reply listing notes refused where neither names one (477 T43)   BUNDLE=<dir> REPLY=<file holding the agent's reply> [F=<feature>]   [KIND=process: the process claims, PROCESS: citations, in docs/process/claims-index.json - 479 T15]
	@if [ -z "$(BUNDLE)" ] || [ -z "$(REPLY)" ]; then printf 'make claims-checked: BUNDLE=<dir> and REPLY=<file> are required\n' >&2; exit 2; fi
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" claims --root "$$(git rev-parse --show-toplevel)" record --bundle "$(abspath $(BUNDLE))" --reply "$(abspath $(REPLY))" $(if $(F),--feature "$(F)",) $(if $(KIND),--kind "$$KIND",)

claims-coverage: ## [project] every unit with no research claim, a malformed claim or a pointer to no question - the gate's coverage test, narrowed   [IN=<part of a file path>]
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" claims --root "$$(git rev-parse --show-toplevel)" coverage $(if $(IN),--path "$(IN)",)

claims-report: ## [project] the claims index: counts by verdict, every finding (drifted, needs research, mislabeled, unclaimed, undecided) and every UNRESEARCHED claim; DEFERRED findings, and a MISLABELED its claim's relabel answered (451 T221), are counted, not listed   [ALL=1 lists them]   [KIND=process: the process claims, PROCESS: citations, in docs/process/claims-index.json - 479 T15]
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" claims --root "$$(git rev-parse --show-toplevel)" report $(if $(filter 1,$(ALL)),--all,) $(if $(KIND),--kind "$$KIND",)

claims-triage: ## [project] the claims owed only a TRIAGE (a page they cite moved, the blocks they rest on stand): one bundle of the new or changed blocks for one agent   [OUT=<dir>]   [KIND=process: the process claims, PROCESS: citations, in docs/process/claims-index.json - 479 T15; IDENT=<IDENT>: those citing that decision alone, as its close-out asks, S1144]
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" claims --root "$$(git rev-parse --show-toplevel)" triage $(if $(OUT),--out "$(abspath $(OUT))",) $(if $(IDENT),--ident "$(IDENT)",) $(if $(KIND),--kind "$$KIND",)

claims-triaged: ## [project] record a triage reply: a claim it names (TOUCHES) is owed impl-drift, every other claim of the bundle is cleared   BUNDLE=<dir> REPLY=<file>   [KIND=process: the process claims, PROCESS: citations, in docs/process/claims-index.json - 479 T15]
	@if [ -z "$(BUNDLE)" ] || [ -z "$(REPLY)" ]; then printf 'make claims-triaged: BUNDLE=<dir> and REPLY=<file> are required\n' >&2; exit 2; fi
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" claims --root "$$(git rev-parse --show-toplevel)" triaged --bundle "$(abspath $(BUNDLE))" --reply "$(abspath $(REPLY))" $(if $(KIND),--kind "$$KIND",)

claims-carry: ## [project] file every carried claims finding (a page edit's, on unchanged code) as an open task of the active feature, so the push lands (feature 385 FR-013)   F=<feature> [T=<open task to file into>] [KEYS="<k>;<k>" RULING=<arbiter trigger>: findings a ruling carried]
	@if [ -z "$(F)" ]; then printf 'make claims-carry: F=<feature> is required\n' >&2; exit 2; fi
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" claims --root "$$(git rev-parse --show-toplevel)" carry --feature "$(F)" $(if $(T),--task "$(T)",) $(if $(KEYS),--keys "$$KEYS",) $(if $(RULING),--ruling "$(RULING)",)

claims-known:  ## [project] record every known drift (a DRIFTED claim naming the open task that fixes it) for the GM, in its task's feature's gm-review.jsonl, so the push lands it - make land runs it (feature 430 T06)
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" claims --root "$$(git rev-parse --show-toplevel)" known

claims-backfill: ## [project] give every index row checked at today's research the pages it was checked at, so a later edit to them is triaged, not re-judged in full
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" claims --root "$$(git rev-parse --show-toplevel)" backfill

claims-rekey:   ## [project] carry each claim's index row to the file its unit moved to with its code intact - a file split at the 1,000-line bar (405 T58); make land runs it
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" claims --root "$$(git rev-parse --show-toplevel)" rekey

claims-refingerprint: ## [project] carry each claim's index row to the current fingerprint - the star re-exports (417 T54), a Rust unit's constant reads (449 T166) - where its code is otherwise unchanged, recorded in .tooling/logs/claims-refingerprint.jsonl - run once, at the change
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" claims --root "$$(git rev-parse --show-toplevel)" refingerprint

claims-backfill-sections: ## [project] re-key every procedure-section claim to its own line (feature 375), owing nothing that was not owed: run once, at the change
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" claims --root "$$(git rev-parse --show-toplevel)" backfill-sections

process-owed: ## [project] every process ident owed a new measurement - a date or landings trigger due, a figure trigger's make target run and its figure past its line - and each citer of a retired ident; event triggers named, never due (479 T05, docs/process/process-idents.md)
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" check process-idents --owed "$$(git rev-parse --show-toplevel)"

process-looks: ## [project] the looks at process changes that are due, taken (529 T06): each `looks` trigger's figures run and recorded in its decision's measurements/looks.jsonl on staging, a figure past its line left to be filed as a task; the coordinator's watchdog starts it every ten minutes; then what is asked of an agent, which the watchdog starts: the rule of each hand fix whose first look is due and, once a day, what nobody measured of the changes looked at (529 T07), and the figures left to a person, which an agent reads (S2042); COUNT=1 prints the looks on record, those over an hour late, the longest run, the looks taken twice, what was asked and came of it, the changes with a figure that waited over two days or that an agent could not read, and the figures an agent judged  [COUNT=1]
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" check process-idents $(if $(COUNT),--looks-count,--looks) "$$(git rev-parse --show-toplevel)"

# PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.past_cases_counted
past-cases: ## [project] whether the changes that add or change a process rule say how many past cases they would have caught (S2302): of those landed since that was asked, how many give neither counts nor `none on record`, the percent refused for it twice, and how many give counts, then a row a change; COUNT=1 prints the figures alone   [COUNT=1]
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" check process-idents $(if $(COUNT),--past-cases-count,--past-cases) "$$(git rev-parse --show-toplevel)"

process-cite: ## [project] every PROCESS: citation of one ident, or with no IDENT= of every ident with an ident.json summary, rewritten to the bare PROCESS: <IDENT>[.<rule>] - the summary copied after its names stripped, the list kept as written, other words (a reason) left; a second run changes nothing; an ident with no summary exits 2 (483 T02, plan D6; 485 T54; docs/process/process-idents.md)   [IDENT=<the ident>]
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" check process-idents $(if $(IDENT),--cite "$(IDENT)",--cite-all) "$$(git rev-parse --show-toplevel)"

process-rule: ## [project] process rule citations expanded, read in place of the decision's files whole - per IDENT.rule the decision's title (its card's summary line), its CLAUDE.md bullet and its why.md bullet, each with its run-on lines; a bare IDENT its title alone; an unknown ident or rule refused naming the decision's rules, the rest still printed (485 T53, docs/process/process-idents.md)   RULES="<IDENT>.<rule> ..."
	@test -n "$(RULES)" || { echo 'usage: make process-rule RULES="<IDENT>.<rule> <IDENT> ..."' >&2; exit 2; }
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" check process-idents --rule "$(RULES)" "$$(git rev-parse --show-toplevel)"

process-refs: ## [project] a new-layout ident's generated docs/process/<IDENT>/refs.json written: each PROCESS: citation of it (file, the line), each file outside its directory and specs/ naming it, and each path and feature and task id (NNN Tn) its own files name, with the file naming it - and the refs.json of each other ident its references move, until none moves (495 T50); a second run writes the same bytes, and check process-idents refuses it missing or stale (a builder never runs this: its builder-checks and its hand-in write the file, 516 T19); an old-layout ident or one with no directory exits 2 (483 T06, T07, plan D10, docs/process/process-idents.md)   IDENT=<the ident>
	@test -n "$(IDENT)" || { echo "usage: make process-refs IDENT=<the ident>" >&2; exit 2; }
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" check process-idents --refs "$(IDENT)" "$$(git rev-parse --show-toplevel)"

process-untested-fold: ## [project] an ident's untested_by_design list in docs/process/<IDENT>/ident.json folded - two or more entries of one why put as one naming their file, where it is the reason of every test there that cites no rule of the ident, or their tests/ directory, where no test cites one - and its refs.json written again; a second run changes nothing (495 T29, docs/process/process-idents.md)   IDENT=<the ident>
	@test -n "$(IDENT)" || { echo "usage: make process-untested-fold IDENT=<the ident>" >&2; exit 2; }
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" check process-idents --fold-untested "$(IDENT)" "$$(git rev-parse --show-toplevel)"

process-history-gaps: ## [project] history_on_change's mechanical half for the converting builder: each <feature> T<n> the files a new-layout ident's refs.json lists as citing it (their tests too: <stem>/tests.rs and <stem>/tests/; the Makefile and .md files left out, named) name that its history.md does not, each with the files naming it and its task line - each to weigh in an entry or call no change in the source notes; lists, refuses nothing; an old-layout ident, one with no directory or no refs.json exits 2 (485 T141, docs/process/procedures/process-decision-conversion.md)   IDENT=<the ident>
	@test -n "$(IDENT)" || { echo "usage: make process-history-gaps IDENT=<the ident>" >&2; exit 2; }
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" check process-idents --history-gaps "$(IDENT)" "$$(git rev-parse --show-toplevel)"

decision-quiz: ## [project] the decision quiz of one ident - does its directory convey the decision and its rules well enough not to be misunderstood - a step a run (483 T16, T30; spec US7 scenario 6, US8 scenarios 1-4, FR-028, FR-030; plan D14, D15): the question-writer's bundle (about half scenario questions keyed to the rule's exits in its citing code and task lines, the rest history from the task lines, request.md and arbiter rulings; no file of the ident's directory but refs.json), more scenario questions asked beside a stored set short of them, its measurements/quiz/questions.md taken in, a run measurements/quiz/<UTC>Z/ started with the readers READERS= names (a first run: reader and no-history, on the pilot full-source too; a rerun: reader alone) and their bundles, their answers taken in and the grader's bundle, its grades taken in; AGENTS= then records each named agent's tokens and the scores with the bar, none confidently wrong (tokens.tsv, summary.md); a new run once any file of the decision or its questions changes; the bundles under karo-decision-quiz/ of the git common directory, else OUT=; the agents are the session's dispatches   IDENT=<the ident> [READERS="reader [no-history] [full-source]"] [AGENTS="[writer=<id>] reader=<id> [no-history=<id>] [full-source=<id>] grader=<id>"] [WRITER=<the question-writer's agent id, else the newest decision-quiz-writer transcript naming its bundle: a draft whose writer named or had attached a file of docs/process/<IDENT>/ is refused, 483 T58>] [OUT=<dir>]
	@test -n "$(IDENT)" || { echo "usage: make decision-quiz IDENT=<the ident> [READERS=\"reader [no-history] [full-source]\"] [AGENTS=\"<role>=<agent id> ...\"] [WRITER=<agent id>] [OUT=<dir>]" >&2; exit 2; }
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" check decision-quiz "$(IDENT)" "$$(git rev-parse --show-toplevel)" $(if $(READERS),--readers "$(READERS)",) $(if $(AGENTS),--agents "$(AGENTS)",) $(if $(WRITER),--writer "$(WRITER)",) $(if $(OUT),--out "$(OUT)",)

process-format-owed: ## [project] each new-layout process ident the tree's delta adds or changes, owed a process-format review against the GM's format standards (docs/process/process-format.md; 483 T14, plan D13)
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" check process-idents --format-owed "$$(git rev-parse --show-toplevel)"

process-format-bundle: ## [project] one process-format bundle a new-layout ident - those IDENTS names, else the owed - under karo-process-format/<stamp>/ of the git common directory, holding docs/process/process-format.md, the ident's files but its runs and the decision.md a conversion replaced (500 T85), and one dispatch line each, a check-wave at four or more; each pass's findings are review ledger rows (483 T14, plan D13); a later run, PREVIOUS= the last run's verdict file and one ident, carries that verdict, the diff since its bundle and the changed history entries' sources alone, judged on the changed text and the verdict's BROKEN items (485 T131), and with CHANGED=1 writes none where no file but refs.json changed since (495 T22); any other parameter is refused (495 T21)   [IDENTS="<A,B>"] [PREVIOUS=<verdict file> [CHANGED=1]]
	@$(foreach v,$(filter-out IDENTS PREVIOUS CHANGED,$(foreach v,$(.VARIABLES),$(if $(filter command,$(firstword $(origin $v))),$v))),echo "process-format-bundle takes no $v= - name the idents with IDENTS=\"<A,B>\" and the last run's verdict with PREVIOUS=<file>; nothing bundled (495 T21)" >&2; exit 2;)
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" check process-idents --format-bundle $(if $(IDENTS),--idents "$(IDENTS)",) $(if $(PREVIOUS),--previous "$(PREVIOUS)",) $(if $(CHANGED),--changed,) "$$(git rev-parse --show-toplevel)"

self-assessment-check: ## [project] a filled self-assessment checklist checked for completeness, never judgment - an item with no verdict or a word outside MET, NOT MET, N/A, NEEDS-MEASUREMENT ("considered" among them), a MET with no evidence after its verdict, a NOT MET with no short or an N/A with no why fails it; an item naming no origin listed as a pruning candidate (479 T08, docs/process/process-idents.md)   FILE=<the filled self-assessment.md>
	@test -n "$(FILE)" || { echo "usage: make self-assessment-check FILE=<the filled self-assessment.md>" >&2; exit 2; }
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" check process-self-assessment "$(FILE)"

self-assessment-start: ## [project] start a self-assessment run: docs/process/<IDENT>/assessments/<today>/ made and the checklist copied into its author.md for the author to fill and commit first (479 T09, plan D20, docs/process/process-idents.md)   IDENT=<the ident>
	@test -n "$(IDENT)" || { echo "usage: make self-assessment-start IDENT=<the ident>" >&2; exit 2; }
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" check process-self-assessment --start "$(IDENT)" "$$(git rev-parse --show-toplevel)"

self-assessment-bundle: ## [project] a self-assessment run's bundle for one agent (479 T09, plan D20): ROLE=measurer the recorded measurement commands and each item's evidence requirement, never a value or a verdict (only the items the assessor left NEEDS-MEASUREMENT, where it did); ROLE=assessor the checklist, the ident's directory but assessments/ and figures.md, never author.md, refused until author.md is committed and passes make self-assessment-check; the latest run, else DATE=, under karo-self-assessment/ of the git common directory, else OUT=   IDENT=<the ident> ROLE=measurer|assessor [DATE=<run>] [OUT=<dir>]
	@test -n "$(IDENT)" -a -n "$(ROLE)" || { echo "usage: make self-assessment-bundle IDENT=<the ident> ROLE=measurer|assessor [DATE=<run>] [OUT=<dir>]" >&2; exit 2; }
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" check process-self-assessment --bundle "$(IDENT)" "$(ROLE)" "$$(git rev-parse --show-toplevel)" $(if $(DATE),--date "$(DATE)",) $(if $(OUT),--out "$(OUT)",)

self-assessment-close: ## [project] close a self-assessment run (479 T09, plan D20): author.md and assessor.md compared item by item, each verdict they differ on and each answer to the open question (a proposed item) a line of its findings.jsonl; refused while the assessor leaves an item NEEDS-MEASUREMENT, naming the measurer's next bundle   IDENT=<the ident> [DATE=<run>]
	@test -n "$(IDENT)" || { echo "usage: make self-assessment-close IDENT=<the ident> [DATE=<run>]" >&2; exit 2; }
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" check process-self-assessment --close "$(IDENT)" "$$(git rev-parse --show-toplevel)" $(if $(DATE),--date "$(DATE)",)

self-assessment-seed: export SA_ITEM = $(ITEM)
self-assessment-seed: export SA_FIGURE = $(FIGURE)
self-assessment-seed: export SA_VALUE = $(VALUE)
self-assessment-seed: ## [project] the seeded-flaw calibration test, run by hand (479 T14, plan D25): the run RUN= copied into a run of docs/process/<IDENT>/assessments/ named by date as any run is (author.md and figures.md), the figure FIGURE= (words of ITEM='s evidence requirement) set to VALUE= there so the item no longer meets it, its key under the git common directory (karo-seeds/), which no tree, bundle or commit holds, so the assessor cannot tell the run seeded, the run listed by its path's blob id in docs/process/seeded-runs.txt (committed), so another clone still tells it seeded and refuses its close (479 T36), and a bundle or close with no DATE= never reads it; that run's make self-assessment-close then records the assessor's verdict on the item as FOUND, MISSED or NEEDS-MEASUREMENT in docs/process/seeded-flaws.jsonl, writing no finding   IDENT=<the ident> RUN=<the run's date> ITEM="<the item's words>" FIGURE="<the figure's words>" VALUE="<the planted value>"
	@test -n "$(IDENT)" -a -n "$(RUN)" -a -n "$$SA_ITEM" -a -n "$$SA_FIGURE" -a -n "$$SA_VALUE" || { echo 'usage: make self-assessment-seed IDENT=<the ident> RUN=<the run'"'"'s date> ITEM="<the item'"'"'s words>" FIGURE="<the figure'"'"'s words>" VALUE="<the planted value>"' >&2; exit 2; }
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" check process-self-assessment --seed "$(IDENT)" "$$(git rev-parse --show-toplevel)" --date "$(RUN)" --item "$$SA_ITEM" --figure "$$SA_FIGURE" --value "$$SA_VALUE"

self-assessment-dispute: export SA_ITEM = $(ITEM)
self-assessment-dispute: export SA_WHY = $(WHY)
self-assessment-dispute: ## [project] an author-assessor dispute over a closed run's finding (479 T10, plan D21): with BY=author|assessor VERDICT= WHY= one side's answer, in turn (the author first each round), a line of findings.jsonl, both verdicts agreeing settling it; with no BY= where it stands, and past 2 rounds (a GUESS) still apart the round arbiter asked through make arbiter-ask with the item, both verdicts, each round and the run's figures - run again once ruled, its ruling recorded (continue the assessor's verdict stands, accept the author's) and the run going on from it   IDENT=<the ident> ITEM="<the item's words>" [DATE=<run>] [BY=author|assessor VERDICT="<verdict>" WHY="<what backs it>"]
	@test -n "$(IDENT)" -a -n "$$SA_ITEM" || { echo 'usage: make self-assessment-dispute IDENT=<the ident> ITEM="<the item'"'"'s words>" [DATE=<run>] [BY=author|assessor VERDICT="<verdict>" WHY="<what backs it>"]' >&2; exit 2; }
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" check process-self-assessment --dispute "$(IDENT)" "$$(git rev-parse --show-toplevel)" --item "$$SA_ITEM" $(if $(DATE),--date "$(DATE)",) $(if $(BY),--by "$$BY" --verdict "$(VERDICT)" --why "$$SA_WHY",)

# PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.earlier_attempts_printed
rule-history: ## [project] what was tried before at a process rule: each history entry's heading and Reopens line, newest first; to read first, those that name the rule or share a reviewer note or a task with one that does, in any decision; near, the decision's others and those naming a rule cited in FILES="<the files the task names>": RULE=<IDENT>.<rule> (529 T01); HISTORIES=<a review bundle's folder of the decisions its change wrote in> reads those there in place of the tree's (529 T03, S2304); WORDS="<words>|<other words>" in place of RULE= searches every card and history, each entry found printed under its heading (S2688)
	@set -f; $(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" check process-idents --rule-history $(if $(HISTORIES),--histories "$(HISTORIES)") $(if $(WORDS),--words "$$WORDS","$(RULE)") "$$(git rev-parse --show-toplevel)" $(if $(WORDS),,$$FILES)
