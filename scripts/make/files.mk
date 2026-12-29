# The files work is written in, whatever the project: lines printed or added, an old value or a word searched for.

lines: ## [project] print ONLY a coordination file's matching lines - the claims file, a handoff, a checks report - numbered, with how many were shown of how many; never read one whole (feature 274)   FILE=<file> KEY=<regex>
	@if [ -z "$(FILE)" ] || [ -z "$$KEY" ]; then printf 'make lines: FILE=<file> KEY=<regex> are required - e.g. make lines FILE=specs/open/features/<feature>/plan.md KEY="^### "\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" coord lines "$(FILE)" "$$KEY"

append: ## [project] append ONE line to a coordination file without reading or printing it (feature 274)   FILE=<file> LINE="<text>"
	@if [ -z "$(FILE)" ]; then printf 'make append: FILE=<file> LINE="<text>" are required\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" coord append "$(FILE)"

# PROCESS: SHELL_COMMAND_CHECKED_FIRST.whole_history
word-origin: ## [project] the commit that brought a word in, its date and subject, in place of `git log -S`, which reads the whole history from disk: the files that hold it at HEAD searched alone, a moved word followed back, one search at a time over the machine, ended at 60 seconds; a word since taken out needs IN=, the paths it stood in; MESSAGE=1 lists the commits whose message holds it, newest first   WORD="<text, no pattern>" [IN="<paths>"] [MESSAGE=1]
	@test -n "$$WORD" || { echo 'usage: make word-origin WORD="<text>" [IN="<paths>"] [MESSAGE=1]' >&2; exit 2; }
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" word-origin $(if $(MESSAGE),--message) "$$WORD" $(IN)

# PROCESS: STALE_TERMS_SEARCHED.searched_by_hand
stale-terms:    ## [project] after a value changed in a feature's spec, where does the OLD value still stand - look BEFORE a later review round   F=253 [AGAINST=<git ref>]
##  F=<feature>    the feature number or directory name under specs/
##  AGAINST=<ref>  compare with the feature directory at this git ref (default: what the previous review round saw)
	@if [ -z "$(F)" ]; then printf 'make stale-terms: F=<feature> is required - e.g. make stale-terms F=253\n' >&2; exit 2; fi
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record stale-terms "$(F)" --clone "$$(git rev-parse --show-toplevel)" $(if $(AGAINST),--against "$(AGAINST)",); test $$? -le 1
