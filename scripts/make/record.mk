# The research record: its checks, claims, pages and wording.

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

source-tags-contract: ## [docs] derive research/source-tags.json's values and explanations into research/source-tags.md, which the source-applicability agent's bundle carries (feature 305) - run after editing the vocabulary; a test fails while the block is stale   CHECK=1: write nothing, exit 1 while stale
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record source-tags-contract $(if $(CHECK),--check,)

fragment-move:  ## [docs] rename or renumber a question - every file of its stem - and rewrite every pointer to it - the record's own links, about: markers, confusables, the Entry: lines, the code and docs (features 301, 303)   FROM=research/questions/NNNN-<slug>.html TO=research/questions/NNNN-<new slug>.html
	@test -n "$(FROM)" -a -n "$(TO)" || { echo "make fragment-move FROM=research/questions/NNNN-<slug>.html TO=research/questions/NNNN-<new slug>.html" >&2; exit 2; }
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record fragment-move "$(FROM)" "$(TO)" --root "$$(git rev-parse --show-toplevel)"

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

translation-owed: ## [project] the translated quotations new or changed since the merge base - each owes a translation-check   [Q=0412]
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record translation-owed --root "$$(git rev-parse --show-toplevel)" $(if $(Q),--q "$$Q",)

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
	@if [ -z "$(FILE)" ] || [ -z "$$KEY" ]; then printf 'make lines: FILE=<file> KEY=<regex> are required - e.g. make lines FILE=specs/open/features/<feature>/plan.md KEY="^### "\n' >&2; exit 2; fi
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

# ESCAPE RECORDED ELSEWHERE: RERUN_OK
apply-edits: ## [project] apply a quote-check or record-format report's EDIT and GLOSSARY blocks in one command - each only where its old text occurs once in a record file; the rest are listed REFUSED for you (feature 250 D15)   FROM=<the agent's output_file or a saved reply> [SKIP=2,5: EDIT and GLOSSARY blocks counted together, in reply order] [DRY=1] [RERUN_OK="<reason>": apply a re-run's wording EDITs on a pop-up answered before at its text, else held and listed in noted.jsonl - 451 T232]
	@if [ -z "$(FROM)" ]; then printf 'make apply-edits: FROM=<the output_file the agent dispatch named> is required\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record apply-edits "$(FROM)" --root "$$(git rev-parse --show-toplevel)" $(if $(SKIP),--skip "$(SKIP)",) $(if $(DRY),--dry-run,) $(if $(RERUN_OK),--rerun-ok "$$RERUN_OK",)

page-session: export L7R_PAGE_WORK = $(WORK)
page-session: export L7R_PAGE_BLOCKS = $(BLOCKS)
page-session: ## [project] start ONE page's work in a FRESH headless session, detached, in a pages tree of its own (several queues run at once, as many as make tiers' research-trees; 501 T97), from written briefs, one after another - absolute paths; a then:<script> step queues the briefs it prints (feature 250 D7, R3); a write brief over four questions is refused (feature 274), and one with no line saying which task waits on its result, Blocks: <feature> T<n> or Blocks: none (S1720)   BRIEF="<file> then:<script>" TASKS="<feature> T<n> [T<n> ...], ..." or TASKS="none: <reason>" (what it works on, claimed for its tree so that no other session is given it; a resume: brief may leave it out) [NAME=<session name, default its pages tree's>] [MODEL=<model>] [EFFORT=<level>] [AGENTS=<agents.json>] [TREE=<the pages tree, pages4>] [BLOCKS="<feature> T<n>", or none: said here for a brief that has no such line, the general one] [WORK=documentation: on the record, its archive and the sources cited there, with no internet search for new ones, so it runs while research is put off, S1565] [WRITE_CAP_OK='<reason>'] - or STOP=<its pages tree> REASON="<why>": the queue running there ended, its session with it, the reason on a STOPPED line of its run log and its tree filed (S1267)
	@if [ -n "$$STOP" ]; then exec "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" page-session --stop "$$STOP" "$$REASON"; fi; \
	if [ -z "$(BRIEF)" ]; then printf 'make page-session: BRIEF=<file> is required - e.g. make page-session BRIEF=$$(scripts/gates/l7r-gate.sh find F250/briefs/homesteads.md)\n' >&2; exit 2; fi; \
	cd "$$(git rev-parse --show-toplevel)" && scripts/pages/page-session.sh "$(BRIEF)" "$$NAME" "$(MODEL)" "$(EFFORT)" "$(AGENTS)" "$(TREE)" "$$TASKS"

# PROCESS: STALE_TERMS_SEARCHED.searched_by_hand
stale-terms:    ## [project] after a value changed in a feature's spec, where does the OLD value still stand - look BEFORE a later review round   F=253 [AGAINST=<git ref>]
##  F=<feature>    the feature number or directory name under specs/
##  AGAINST=<ref>  compare with the feature directory at this git ref (default: what the previous review round saw)
	@if [ -z "$(F)" ]; then printf 'make stale-terms: F=<feature> is required - e.g. make stale-terms F=253\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record stale-terms "$(F)" --clone "$$(git rev-parse --show-toplevel)" $(if $(AGAINST),--against "$(AGAINST)",); test $$? -le 1

size-table:     ## [project] every drawn rect, wall gap and stroke of a building or compound plan in feet (3 px = 1 ft) - run BEFORE size-audit (Rust since 449 T174, `l7r-building-maps`)   PLAN=pool/<subject>.svg
##  PLAN=<svg>     the plan's SVG, relative to the skill directory or absolute
	@if [ -z "$(PLAN)" ]; then printf 'make size-table: PLAN=<plan svg> is required - e.g. make size-table PLAN=pool/<tier>/<name>/<name>.svg\n' >&2; exit 2; fi
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" building-maps size-table "$(abspath $(PLAN))"
