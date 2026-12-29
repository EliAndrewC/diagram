# The research sources: archive, downloads, searches, access.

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
