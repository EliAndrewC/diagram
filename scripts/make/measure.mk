# The measurements: time, tokens, builds, builders.

# PROCESS: NEW_TASKS_COUNTED_BY_KIND.origins_backfilled
bug-origins:    ## [project] which commit brought each bug that was mended, caught up from where the last run stopped and kept as a small file a mend under karo-bug-origins/<day>/ of the shared git directory; run it when the data is wanted, never at a filing or a mend (529 T14)   [SINCE=<YYYY-MM-DD>, the first time]
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure bug-origins $(if $(SINCE),--since "$(SINCE)",)

fix-yield:      ## [project] did each tooling fix save what it was meant to: its measure's rate before its ruling and since it was made (feature 385 T119)   F=<feature>
	@if [ -z "$(F)" ]; then printf 'make fix-yield: F=<feature> is required\n' >&2; exit 2; fi
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure fix-yield "$(F)" --root "$$(git rev-parse --show-toplevel)"

tool-yield:     ## [project] every tool measured: how often it runs, how often it changed something, its misfires and what the record cannot see yet (feature 406)   [KIND=guard|target|check|step|review]
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure tool-yield --root "$$(git rev-parse --show-toplevel)" $(if $(KIND),--kind "$$KIND")

# PROCESS: BUILDER_CONTEXT_CAP.call_reads_barred
.PHONY: builder-context
builder-context:  ## [project] what the bar on a builder's reads does, over the builders started in a window: the share past 300,000 tokens of context by the bar in force, model and tree, and what is read of the same files in the 5 calls after a refusal (S1508)   SINCE=<ISO UTC> [UNTIL=<ISO UTC>]
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure builder-context $(if $(SINCE),"$(SINCE)") $(if $(UNTIL),"$(UNTIL)")

# PROCESS: TOOL_CALLS_BATCHED.lookups_together
.PHONY: builder-turns
builder-turns:  ## [project] where the turns of the fix builders started since a time went, at the mean, the small tasks (1-10 code lines) beside all: reading before the first edit, to the first make decide, to the last hand-in, after it; and the calls refused by the read bar, for a guard file written from the shell and by any guard (S2220); the turns with a read refused, what is read past 100,000 tokens of context and the share past 300,000 (S2538)   SINCE=<ISO UTC>
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure builder-turns "$$(git rev-parse --show-toplevel)" $(if $(SINCE),"$(SINCE)")

# PROCESS: LANDING_TAKES_FINISHED_WORK.trial_code_kept_off
# The runs are filed by the coordinating session alone, which alone starts builders by name: a builder is refused before anything is filed.
.PHONY: standard-change
standard-change: ## [project] the standard 4-line change, built by real builders and timed step by step from the taking of a tree to staging (S2236; the GM's aim: about 3 minutes): RUNS=<n> files it n times and starts a builder on each at once, whose code no branch takes (its hand-in keeps it at refs/karo/trial/<task>); alone, the report: each step's seconds a run, the middle run and the spread, of the runs begun since SINCE= or of any finished standalone tasks TASKS= names   [RUNS=<n>] | [SINCE=<ISO UTC>] [TASKS="S1 S2"]
	@gate="$(TOOLS_AT)/scripts/gates/karo-gate.sh"; \
	if [ -z "$(RUNS)" ]; then exec "$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure standard-change "$$(git rev-parse --show-toplevel)" "$(SINCE)" "$(TASKS)"; fi; \
	if [ -n "$$KARO_LANE_AGENT" ]; then echo "standard-change: the coordinating session alone starts the runs; the report runs anywhere: make standard-change" >&2; exit 2; fi; \
	text="$$(mktemp)" && "$$gate" measure standard-change task > "$$text" || exit 1; ids=; \
	for i in $$(seq "$(RUNS)"); do \
	  said="$$($(MAKE) -s --no-print-directory task-add F= RUNS= TASKS= FORM=file KIND=local/tooling PRIORITY=no BLOCKING=0 TYPE=Check SORT=changed RESEARCH=rendering LANDS_CODE="one function and its test" DOCS_MINUTES=0 RULE="none: a run of the standard change, whose code never lands" TITLE="the standard 4-line change, run $$i of $(RUNS): how make standard-change writes a long time" SECTION="$$text")" || { printf '%s\n' "$$said" >&2; exit 1; }; \
	  ids="$$ids $$(printf '%s\n' "$$said" | sed -n 's/^task-add: \(S[0-9]*\) filed in .*/\1/p')"; \
	done; rm -f "$$text"; \
	$(MAKE) -s --no-print-directory builders-start RUNS= TASKS="standalone$$ids" REASON="the standard change timed: $(RUNS) runs at once"

reads:          ## [project] the bytes builders' tool calls return from named files, whole-output and line-matched (the lines found in those files now and in their history), by UTC day (472 T24; the method: F472/measurements/2026-12-01/472-t05-plan-reads/results.md); RANK=1: every transcript's reads of every .md file - sessions and every agent type, nested_memory attachments - ranked by token cost, streamed (477 T113)   NAME=<path regex> DAY=<YYYY-MM-DD[,...]> [ALSO=<command regex>] [BEFORE=<ISO>] [SKIP="<feature> T<n>"] [TOP=10] | RANK=1 SINCE=<ISO UTC> UNTIL=<ISO UTC> [OVER=20480] [TOP=60]
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure reads --root "$$(git rev-parse --show-toplevel)" $(if $(RANK),--rank --since "$(SINCE)" --until "$(UNTIL)" $(if $(OVER),--over "$$OVER",),) $(if $(NAME),--name "$$NAME",) $(if $(DAY),--day "$(DAY)",) $(if $(ALSO),--also "$$ALSO",) $(if $(BEFORE),--before "$(BEFORE)",) $(if $(SKIP),--skip "$(SKIP)",) $(if $(TOP),--top "$(TOP)",)

pool-count:     ## [project] the builders' trees held against the builder count, replayed from the pool's log over a window: each take against the count it read, by its brief's class (measurement, SCHED_OK, ordinary), the takes the count does not bound (a light builder's tree, a repair's or fix-up's) left out and counted apart, a tree held past its hand-in, and the trees held time-weighted by the count in force - actual, and under 470 T66's rule (a new tree only under the count) with the takes it would defer (470 T67; the method: docs/process/MEASURED_MAX_BUILDERS/measurements/2026-12-02/470-t66-held-vs-count/results.md)   [SINCE=<ISO UTC>, default UNTIL less 48 h] [UNTIL=<ISO UTC>, default now] [LOG=<builder-pool.log>, default the git common directory's]
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure pool-count --log "$(or $(LOG),$$(git rev-parse --path-format=absolute --git-common-dir)/builder-pool.log)" $(if $(SINCE),--since "$(SINCE)",) $(if $(UNTIL),--until "$(UNTIL)",)

check-changes:  ## [project] staging's changes per correctness-tier snapshot by kind - hand-in (the pool log's handed-in done lines), merge, refs.json, revert, other - and the tier minutes each cost: per kind the changes, distinct commits, snapshots holding one and their whole-run minutes, snapshots of it alone and theirs; the no-hand-in snapshots split bookkeeping alone vs a merge or revert; each bisection's prefix runs against ceil(log2) of its changes and hand-ins; whole-run minutes by change count; the other kind's commonest subjects (477 T620, 477 T616's count.py; the method: F477/measurements/2026-12-16/477-t616-bookkeeping-commits/record.md)   [SINCE=<ISO UTC>, default UNTIL less 72 h] [UNTIL=<ISO UTC>, default now]
	@common="$$(git rev-parse --path-format=absolute --git-common-dir)"; "$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure check-changes --lane "$$common/karo-lane/lane.jsonl" --pool "$$common/builder-pool.log" --repo "$$common" $(if $(SINCE),--since "$(SINCE)",) $(if $(UNTIL),--until "$(UNTIL)",)

holder-peaks:   ## [project] each build-slot holder kind's memory over its base, from the event logs' Phase lines and the sampler's shared.used: read ALONE (no other span beside it), NO-WIDE (no other wide holder) and ANY (an upper bound), the least-squares mean a live span of each group adds, and the high samples by whether a coverage build was live; a slot start mark no Phase line closes is read as a holder killed - a span from its mark to the kill, where a sample at or past 9.3 GiB falls within its step's longest closed span - and the marks' tally is the second line (470 T75); AT="FROM TO" lists each sample of a burst with every span live at it (470 T50, 470 T45's holders.py; the method: docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-02/470-t45-holder-peaks/results.md)   [FROM=<ISO UTC>, default TO less 48 h] [TO=<ISO UTC>, default now] [AT="<ISO> <ISO>"]
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure holders --common "$$(git rev-parse --path-format=absolute --git-common-dir)" --slots "$${KARO_BUILD_SLOT_DIR:-$$HOME/.cache/karo-build-slots}" $(if $(FROM),--from "$(FROM)",) $(if $(TO),--to "$(TO)",) $(if $(AT),--at $(AT),)

tree-idle:      ## [project] each builder tree's busy and idle minutes over a window, every feature's event log read, a builder with no stop ended at its last logged event and clipped to the window; each idle 10 s classed by what the coordinating session was doing (a landing running, stopped, its own turn), and the HELD pass - each warm tree's idle minutes by how many trees were busy then (472 T16, 472 T04's tree-idle.py; the method: docs/process/POOL_TREES_KEPT_BUSY/measurements/2026-11-27/tree-idle/results-2026-12-01.md)   TRANSCRIPT=<the session's .jsonl> FROM=<ISO UTC> TO=<ISO UTC> [MIN_GAP=3] [WARM=<tree,...>]
	@if [ -z "$(TRANSCRIPT)" ] || [ -z "$(FROM)" ] || [ -z "$(TO)" ]; then printf 'make tree-idle: TRANSCRIPT=, FROM= and TO= are required, e.g. TRANSCRIPT=%s FROM=2026-12-01T17:30:00Z TO=2026-12-02T01:30:00Z\n' "$$(ls -t $$HOME/.claude/projects/-karo/*.jsonl 2>/dev/null | head -1)" >&2; exit 2; fi
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure tree-idle --transcript "$(TRANSCRIPT)" --common "$$(git rev-parse --path-format=absolute --git-common-dir)" --from "$(FROM)" --to "$(TO)" $(if $(MIN_GAP),--min-gap "$(MIN_GAP)",) $(if $(WARM),--warm "$(WARM)",)

cover-builds:   ## [project] the workspace coverage builds of a window (470 T51's definition: a cover-build Phase line, 10 or more crates and 20 or more compiled, counted once across the event logs), each with its wall time, peak memory and tree, then the window's peak memory (the samples' shared.used, memguard's reading), its OOM kills (the samples' oom_kill rises) and memguard's kills (memwatch's notices) - the count 470 T48's owed step of the builders from 4 to 5 waits on (470 T73)   [SINCE=<ISO UTC>, default 2026-12-02T11:00:52Z, T48 on the lane] [UNTIL=<ISO UTC>, default now]
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure cover-builds --events "$$(git rev-parse --path-format=absolute --git-common-dir)/karo-events" $(if $(SINCE),--since "$(SINCE)",) $(if $(UNTIL),--until "$(UNTIL)",)

.PHONY: slot-tell
slot-tell:      ## [project] the slot telling of the pool trees' one-crate builds and checks over a window: each joined to the slot-tell line that told it, by its telling and the crates it compiled with the minutes it waited for a slot, the told-wide-compiled-one by the reasons its wide field names; REPLAY=1 adds the telling replayed from each tree's reflog, as told before 497 T46 and by its rule (499 T46, 497 T51's tell.py and 497 T46's why.py; the method: docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-20/497-t46-wide-telling/results.md)   [FROM=<ISO UTC>, default TO less 24 h] [TO=<ISO UTC>, default now] [REPLAY=1]
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure slot-tell --common "$$(git rev-parse --path-format=absolute --git-common-dir)" $(if $(FROM),--from "$(FROM)",) $(if $(TO),--to "$(TO)",) $(if $(REPLAY),--replay,)

.PHONY: builders-table
# PROCESS: GATE_TIME_ATTRIBUTED.compile_by_crate
builders-table: ## [project] a row for each task a pool tree held in the window (RN-249, RN-250): its minutes, turns, output tokens and changed lines (non-test / test), how often it asked for a compile beside the compiler runs that made, its compile minutes with the waits counted (and the longest), the minutes it waited for a compiler place, the crates rebuilt beside those its change called for, the minutes building our own tools and its hand-in's; a figure that cannot be read is `-`   [SINCE=24h|<N>h|<ISO UTC>] [UNTIL=<ISO UTC>, now]
	@root="$$(git rev-parse --show-toplevel)" && "$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure builders-table --root "$$root" --since "$(or $(SINCE),24h)" $(if $(UNTIL),--until "$(UNTIL)",)

.PHONY: tool-builds
tool-builds:    ## [project] the builder trees' tool builds of a window and their slot waits by binary and make; rows D (a paperwork make's gate build) and E (karo-rust) classed by the task's edited crates and the tree's HEAD on develop; why each build with only a built-on crate edited found no kept build (the tools' build log); and the kept-build runs the transcripts carry (499 T79, 497 T17's count.py, classify.py and kept.py; the method: docs/process/TOOL_BUILD_SHARED_BY_CONTENT/measurements/2026-12-20/497-t17-kept-tool-build-day/results.md)   [FROM=<ISO UTC>, default TO less 24 h] [TO=<ISO UTC>, default now] [TSV=<file>, one row a D or E build]
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure tool-builds --common "$$(git rev-parse --path-format=absolute --git-common-dir)" $(if $(FROM),--from "$(FROM)",) $(if $(TO),--to "$(TO)",) $(if $(TSV),--tsv "$(TSV)",)

.PHONY: spent
spent:          ## [project] a pass's spent tokens: its transcripts' assistant records folded by message id, input + cache creation + cache read + output summed, one JSON line to stdout (calls, fresh, cache_read, output, total) - the figure a budgeted pass checks against its budget (477 T165, first built as 484 T09; 484 T01's spent.sh); with TASK= a conversion's builders and close-out dispatches in tables and the minutes any of them was at work, their transcripts found by it   TRANSCRIPT="<transcript.jsonl> ..." | TASK="<feature> T<n>"
	@if [ -z "$(TRANSCRIPT)$(TASK)" ]; then printf 'make spent: TRANSCRIPT="<transcript.jsonl> ..." or TASK="<feature> T<n>" is required\n' >&2; exit 2; fi
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure spent $(if $(TASK),--task $(TASK),$(TRANSCRIPT))

.PHONY: prompt-head
prompt-head:    ## [project] each transcript's task head, one line a transcript: its path and the first two non-empty lines of its task, tab-separated, read past the workflow harness's frame and a relay of the user's request - the close-out's figures step finds its dispatches by it (495 T51)   TRANSCRIPT="<transcript.jsonl> ..."
	@if [ -z "$(TRANSCRIPT)" ]; then printf 'make prompt-head: TRANSCRIPT="<transcript.jsonl> ..." is required\n' >&2; exit 2; fi
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure prompt-head $(TRANSCRIPT)

.PHONY: usage-fill
# PROCESS: TASK_USAGE_LOGGED.filled_and_marked
usage-fill:     ## [project] the usage log's lines for the tasks that have none, or none of what their work went on, and for the finished hours that have none: written from the transcripts that still stand (kept 10 days), each marked filled; it names the tasks briefed with no finished hand-in, and a second run adds nothing (494 T87)
	@root="$$(git rev-parse --show-toplevel)" && "$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure usage-fill --root "$$root"

.PHONY: pre-review-figures
# PROCESS: BUILDER_PRE_REVIEW.five_figures
pre-review-figures: ## [project] the builder pre-review trial's five figures (ident BUILDER_PRE_REVIEW): follow-up tasks filed and tier-review findings a landed change, changes reaching main an hour, builder wall minutes and tokens a task - over the HOURS before UNTIL and the last N changes landed before it, START the sample's start (only tasks first briefed at or after it); OUT writes the tables (477 T296, 477 T289's baseline.sh ported)   [UNTIL=<ISO UTC>, default now] [HOURS=168] [N=60] [START=<ISO UTC>] [OUT=<dir>]
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure pre-review --common "$$(git rev-parse --path-format=absolute --git-common-dir)" --until "$(or $(UNTIL),now)" $(if $(HOURS),--hours "$(HOURS)",) $(if $(N),--last "$(N)",) $(if $(START),--start "$(START)",) $(if $(OUT),--out "$(OUT)",)

.PHONY: fixup-reruns
fixup-reruns:   ## [project] the partial re-run's table, one lane batch with a fix-up in the window at a time (468 T223's method): the reds its fix-up answered, the runner build's ancestry of 468 T203 and T222, the red attempt's and the re-run's minutes, the re-run's hooks-test suites kept/run/unchanged and its shards' summed and longest seconds, the kept suites priced at the red attempt, each rust check's crates run/unchanged/kept, rust cover's build, test and whole seconds, and whether the next batch's first gate went red in a kept crate or suite (468 T251)   [SINCE=<ISO UTC>, default 2026-12-05T21:00:00Z] [UNTIL=<ISO UTC>, default now]
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure fixup-reruns --lane "$$(git rev-parse --path-format=absolute --git-common-dir)/karo-lane" --repo "$$(git rev-parse --show-toplevel)" $(if $(SINCE),--since "$(SINCE)",) $(if $(UNTIL),--until "$(UNTIL)",)

.PHONY: fixup-builders
fixup-builders:   ## [project] each lane fix-up builder dispatched in the window (468 T252's hand reading made a tool): its repair, batch, tree and pid, its briefed, dispatched and fixed times, its make runs from its transcript (start, end, how each ended - killed, moved to the background), each run's steps from its Phase lines (lint --fix whole and by crate, wait, build, test, cover-build, cover-run), minutes by make target, the model's rest, and runs killed or repeated (468 T264); each crate a run lint-fixed marked first, changed or UNCHANGED since the builder's last clean lint --fix of it, from the transcript's edits and the crates it builds on (468 T266)   [SINCE=<ISO UTC>, default a day before UNTIL] [UNTIL=<ISO UTC>, default now]
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure fixup-builders --common "$$(git rev-parse --path-format=absolute --git-common-dir)" --root "$$(git rev-parse --show-toplevel)" $(if $(SINCE),--since "$(SINCE)",) $(if $(UNTIL),--until "$(UNTIL)",)

events-refile:  ## [project] re-file the event-log lines written before 451 T26 under the feature of the task each carries (its dispatch's brief, else its task id), idempotent, its counts printed (feature 451 T26); FROM=<events dir> refiles another directory's logs into this repository's (451 T76); RETASK="<session id> ..." re-books those page sessions' lines, within their log, to the task their brief names (451 T168); BY_BUILDER=1 alone re-books, within their log, an agent's lines booked to the mark whose description names no task to its builder's task, as 451 T161's writer does, and moves none between logs (471 T01)   [DRY=1] [FROM=<dir>] [RETASK="<session id> ..."] [BY_BUILDER=1]
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure event-log refile --root "$$(git rev-parse --show-toplevel)" $(if $(DRY),--dry-run,) $(foreach s,$(RETASK),--retask $(s)) $(if $(BY_BUILDER),--by-builder,) $(if $(FROM),--dir "$$(git rev-parse --show-toplevel)/.git/karo-events" --from "$(FROM)",)

task-time:      ## [project] the task time breakdown: each task landed in the window, across features, by category and by make target or program - minutes and blocking minutes, each % of the task and of the window; a landed task's tables carry its whole time, read BACK hours before the window (451 T243); it opens with the window's one table, a line a landed task and the second tier's section, a batch landing booked to no task; SINCE=last runs from the end of the last report SINCE=last made and moves that marker, a plain SINCE= does not (451 T298)   [SINCE=24h|<N>h|last|<ISO UTC>] [UNTIL=<ISO UTC>] [F=<feature>] [BACK=48h]
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure task-time --root "$$(git rev-parse --show-toplevel)" --since "$(or $(SINCE),24h)" $(if $(UNTIL),--until "$(UNTIL)",) $(if $(F),--feature "$(F)",) $(if $(BACK),--back "$(BACK)",)

.PHONY: week-usage
# PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
week-usage:  ## [project] the points of the week's usage risen an hour over any stretch, every account's added, from the percentages in the usage log alone: a line for each hour (points risen, tasks finished, builders' and all others' tokens weighted by price), how far off the rate can be, where the week would stand at its reset, then `NUMBER <points an hour> WORK <tasks finished>`; no NUMBER line where the log does not tell (S2584)   SINCE=<utc> [UNTIL=<utc>, now]
	@root="$$(git rev-parse --show-toplevel)" && "$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure week-usage --root "$$root" --since "$(SINCE)" $(if $(UNTIL),--until "$(UNTIL)",)

.PHONY: token-spend
# PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
token-spend:  ## [project] the tokens this project spent an hour over any stretch, weighted by price, whichever account or API key paid, from the usage log's lines for whole clock hours: a line for each hour, each source's share, the builders started on a key, the weighted tokens a point of the week went with on the days before, then `NUMBER <millions an hour> WORK <tasks finished>`; no NUMBER line where an hour is not in the log (S2733)   SINCE=<utc> [UNTIL=<utc>, now]
	@root="$$(git rev-parse --show-toplevel)" && "$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure token-spend --root "$$root" --since "$(SINCE)" $(if $(UNTIL),--until "$(UNTIL)",)

.PHONY: throttle-spend
# PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
throttle-spend:  ## [project] the tokens spent in every six hours of builders' work, the GM's full throttle, over any stretch, so that idle hours cannot lower it: every weighted token of the whole clock hours, as make token-spend counts them, over the hours code builders were at work, times six; a line for each hour (tokens, builders at work on average, tasks finished), each source's share, the light builders' hours apart, then `NUMBER <millions in six builder-hours> WORK <tasks finished in six builder-hours>`; no NUMBER line under 12 builder-hours, where an hour is not in the log, or before the builders' transcripts still kept, some ten days (S2780)   SINCE=<utc> [UNTIL=<utc>, now]
	@root="$$(git rev-parse --show-toplevel)" && "$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure throttle-spend --root "$$root" --since "$(SINCE)" $(if $(UNTIL),--until "$(UNTIL)",)

.PHONY: busy-spend
# PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
busy-spend:  ## [project] the tokens spent an hour in the six busiest clock hours of any stretch, weighted by price, whoever paid, so that neither idle hours nor builders that wait lower it: a line for each whole hour (tokens, tasks finished, lines changed, whether it is one of the six), each source's share of the six, the tasks finished an hour and the pace that their changed lines bear out, then `NUMBER <millions an hour in the busiest six> WORK <the lesser of the two paces, tasks an hour>`; no NUMBER line under six whole hours, where an hour is not in the log, or where a finished task's commits are not found (S2823)   SINCE=<utc> [UNTIL=<utc>, now]
	@root="$$(git rev-parse --show-toplevel)" && "$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure busy-spend --root "$$root" --since "$(SINCE)" $(if $(UNTIL),--until "$(UNTIL)",)

.PHONY: task-time-turns-and-tokens
# PROCESS: TASK_USAGE_LOGGED.reported_from_log_alone
task-time-turns-and-tokens:  ## [project] what the tasks done on develop in the window took, time first, then tokens, then turns, read from the usage log alone: first a short table of what held the median task up and what ran beside it, a row a kind of work (T= prints that table of one finished task and nothing else, a standalone one unless F= names its feature); a row a task (kind, the minutes that held it up, those it lay idle, tokens, turns, builds, build minutes), what they went on together by category, agent and activity, the same for the 10th percentile, median and 90th percentile task by the minutes that held it up, and what used the week - every token of the window weighted by price, by the hour and by source, beside the weekly percentage and its account; a task or an hour with no logged line is named (make usage-fill); make task-time stays the report of time alone (494 T84)   [SINCE=24h|<N>h|last|<ISO UTC>, last: where the last make task-time SINCE=last ended, its marker not moved] [UNTIL=<ISO UTC>] | T=<task> [F=<feature>]
	@root="$$(git rev-parse --show-toplevel)" && "$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure task-time-turns-and-tokens --root "$$root" --since "$(or $(SINCE),24h)" $(if $(UNTIL),--until "$(UNTIL)",) $(if $(T),--task "$(T)",) $(if $(F),--feature "$(F)",)

callgrind:      ## [project] a gate tool under valgrind --tool=callgrind (472 T21): the karo-gate develop's refresh keeps of REF, or the one at BIN that your tree has built (it compiles none; with no build of REF kept it names the nearest), runs CMD against this tree's data, writing run.txt (total instructions), self.txt and inclusive.txt (callgrind_annotate's top TOP functions) and callgrind.out.gz under measurements/<date>/callgrind-<SLUG>/<ref>/ of what the run is made for (FOR=: a process decision, a feature, or a standalone task); the before by REF=, the after by BIN=   CMD="measure task-time --root . --since <ISO> --until <ISO> --back 6h" REF=<commit> | BIN=<karo-gate> FOR=<IDENT, F<n> or S<n>> [SLUG=<name>] [TOP=40]
	@CMD='$(CMD)' REF='$(REF)' BIN='$(BIN)' FOR='$(FOR)' SLUG='$(SLUG)' TOP='$(TOP)' bash "$(TOOLS_AT)/scripts/gates/callgrind.sh"

measure-compare: ## [project] two windows of the task time breakdown side by side (461 T210): tasks landed per pool tree-hour, each side's minutes and blocking, the cross-blocking with its two sources, and each side's blocking by category as a share of its side, each window read as make task-time SINCE= UNTIL= reads it; a window is <from>[..<to>], each end <N>h or an ISO UTC time   A=<window> B=<window> [F=<feature>] [BACK=48h]
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure compare --root "$$(git rev-parse --show-toplevel)" --a "$(A)" --b "$(B)" $(if $(F),--feature "$(F)",) $(if $(BACK),--back "$(BACK)",)

how-sure:       ## [project] how sure a comparison is, asked before anything is decided on it (S1861): two periods of the pool's hand-ins, or two lists of figures - each side's count and middle, the difference with its range (blocks of half an hour drawn again, and how far stretches as long differed over the week before), and BETTER, WORSE, THE SAME (the whole range inside MATTERS=) or CANNOT TELL, with how much longer a run would need; compiled tasks or their minutes worse by what matters are told as a squeeze, or a possible one where it cannot tell (529 T10), and a higher price or more reds as a trade (S2626); then whether the work was alike and which settings moved meanwhile. With no BEFORE= and AFTER= it is asked before a trial: the smallest difference a run of each length can show. A side of several periods is a trial by turns; COUNTS= names the two values of a limit, of which CANNOT TELL keeps the higher   MATTERS=<n>|<n>% (the smallest difference that would matter, named before the trial) [BEFORE="<from>..<to> ..."|"<figures>"|<file> AFTER=<the same>] [FIGURE=all|compiled|documentation|research|minutes|price|reds] [SCATTER=<from>..<to>: the hours the known scatter is read from, default the week before] [COUNTS="8 12"] [LESS=1: of figures given, less is better]
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure how-sure --root "$$(git rev-parse --show-toplevel)" --matters "$(MATTERS)" $(if $(BEFORE),--before "$(BEFORE)",) $(if $(AFTER),--after "$(AFTER)",) $(if $(FIGURE),--figure "$(FIGURE)",) $(if $(SCATTER),--scatter "$(SCATTER)",) $(if $(COUNTS),--counts "$(COUNTS)",) $(if $(LESS),--less,)

tasks-landed:   ## [project] the figures most settings are judged by, over one window (529 T10): tasks landed an hour, in all and for compiled, documentation and research work, the middle minutes of a compiled task from its take to its hand-in, and what must not get worse, the price of a finished task and the reds of a hundred handed in (S2626); beside each, how far it moves from one hour to the next over the week's hours in which no setting was moved, and twice that; two sides of a trial are compared by make how-sure   [SINCE=24h|<N>h|<ISO UTC>] [UNTIL=<ISO UTC>|<N>h]
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure tasks-landed --root "$$(git rev-parse --show-toplevel)" $(if $(SINCE),--since "$(SINCE)",) $(if $(UNTIL),--until "$(UNTIL)",)

# PROCESS: SETTING_CHANGED_WITHOUT_TASK.trial_looked_at
trials:         ## [project] the trials of settings (529 T11): each set of a value opens one, whose figures of the hours before and after are taken by themselves and judged by the setting's sheet; lists those running, with what else was set meanwhile, and those looked at, with their word; with CHANGE= it answers what a change of another setting does to the running trial of SET= (until the look; the sheet's own answer stands where nobody does), with FIRST= it says which kinds of task are put first   [SET=<setting>] [CHANGE=<setting> IS=<spoils|goes-on> WHY="<reason>"] [FIRST="<compiled|documentation|research>"]
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure trials $(if $(CHANGE)$(FIRST),answer,list) --set "$(SET)" --change "$(CHANGE)" --is "$(IS)" --why "$$WHY" --first "$(FIRST)"
trial-figures:  ## [project] {internal} a set of a setting: its sheet's commands over the hours before, kept for the look   SET=<setting> AT=<utc of the set>
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure trials figures --set "$(SET)" --at "$(AT)"
trial-look:     ## [project] {internal} the lane's runner: each trial whose hours have passed, judged, its line committed to .tooling/logs/setting-trials.jsonl
	@gate="$(TOOLS_AT)/scripts/gates/karo-gate.sh"; "$$gate" measure trials look; rc=$$?; \
	  MSG="chore: what a setting's trial showed" "$$gate" lane setting-filed .tooling/logs/setting-trials.jsonl || exit 1; exit $$rc

census:       ## [project] a live census of every compiler process for SECONDS (461 T162's sampler, made a tool by 461 T210): a look every EVERY seconds from /proc - each rustc and clippy-driver's tree, profile, crate, build slot and origin (guard or tool rebuild, a checks run, the lane), every karo-gate lane process and any karo-* over 200 MB - written to OUT (default the git common dir's karo-census/), its tables printed at the window's end; run it with run_in_background, which wakes you at its end; REPORT=<file> prints an earlier census's tables   SECONDS=<n> [EVERY=2] [OUT=<file>] | REPORT=<file>
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure census --common "$$(git rev-parse --path-format=absolute --git-common-dir)" $(if $(REPORT),--report "$(REPORT)",--seconds "$(SECONDS)") $(if $(EVERY),--every "$(EVERY)",) $(if $(OUT),--out "$(OUT)",)

tier-counts:    ## [project] the counts 461 US7 names under each place a hand-in has gone to, staging or before it GitHub main (feature 464 T04, FR-012; 461 plan D23): the window cut at every line of the lane's log that moved it, a column a setting headed by its hours, pool trees held (time-weighted) and median load (FR-010) - hand-in to develop, develop to main, hand-in to main, make task-time's cross-blocking figure computed for each piece (464 T14), conflicts met at hand-in, conflicts returned later, what broke on work a later tier refused, the minutes main waited behind a hold, handouts refused on main not merging onto develop (episodes: count, minutes blocked, refusals; 468 T221); the review's findings are make tier-findings'   [SINCE=24h|<N>h|<ISO UTC>] [UNTIL=<ISO UTC>] [BACK=48h, task-time's]
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure tier-counts --common "$$(git rev-parse --path-format=absolute --git-common-dir)" --since "$(or $(SINCE),24h)" $(if $(UNTIL),--until "$(UNTIL)",) $(if $(BACK),--back "$(BACK)",)

task-progress:  ## [project] the tasks in flight NOW: a block each pool tree's builders - task, tree, minutes since dispatch, context against the 300k cap, the step open at this moment (the open make run and its last finished phase, else a model turn) and their minutes so far by the task time breakdown's categories - a block each landing in flight, a line each page session, free tree and task carried but not landed; reads only (451 T293)   [BACK=<N>h] [AT=<ISO UTC>]
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure task-progress --root "$$(git rev-parse --show-toplevel)" $(if $(BACK),--back "$(BACK)",) $(if $(AT),--at "$(AT)",)

# PROCESS: COORDINATOR_HANDOVER_NOTE.handover_by_hand
.PHONY: coordinator-handover
coordinator-handover:  ## [project] THE COORDINATOR'S HANDOVER (470 T59): writes <git common dir>/karo-handover/<utc>.md - the owed items, what waits on the GM, the builders in flight with their briefs, the pool, the lane's batches and repairs, the queues, the knobs and the GM's messages since the session's last handover - and logs it, run by hand: a record that outlives a compaction (its Stop hold past handover-at and the /clear hand-off retired, 477 T269)   [TRANSCRIPT=<path>] [SESSION=<id>]
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure handover --root "$$(git rev-parse --show-toplevel)" $(if $(TRANSCRIPT),--transcript "$(TRANSCRIPT)",) $(if $(SESSION),--session "$(SESSION)",)

where-time:     ## [project] where a feature's time went, by task: the time by bucket and the agents by kind (feature 385 T77); BY=tick books each tick-to-tick window (T115); feeds the task time breakdown (make task-time)   F=<feature> [SINCE=<ISO UTC>] [UNTIL=<ISO UTC>] [BY=tick]
	@if [ -z "$(F)" ]; then printf 'make where-time: F=<feature> is required\n' >&2; exit 2; fi
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure where-time "$(F)" $(if $(SINCE),--since "$(SINCE)",) $(if $(UNTIL),--until "$(UNTIL)",) $(if $(filter tick,$(BY)),--by-tick,)

# THE MEMORY AND LOAD SAMPLER (feature 451 T274): the builder count is certified against the container's 10 GiB limit from samples,
# and on 2026-11-26 those were a shell loop the session started by hand, so the three- and four-at-once batches ran unsampled. One
# detached sampler a repository, started by every make builder-tree; `rust/gate/crates/measure_sampler/src/measure/sampler.rs`,
# `docs/process/audits/memory-sampler.md`.
.PHONY: sampler sampler-start sampler-stop sampler-report
sampler:        ## [project] the repository's memory and load sampler: running or not, its samples file's lines and size, its log's last line (feature 451 T274)
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure sampler status
sampler-start:  ## [project] start the repository's memory and load sampler, detached, where none is running (make builder-tree does at every handout): a JSON line every KARO_SAMPLE_S seconds (10) to <git common dir>/karo-events/samples/mem-samples.jsonl - cgroup anon, memory.current, memory.peak, memory.max, memory and CPU stall, load, OOM kills, rustc processes, who holds each pool tree, the host's pressure beside this container's own and every other container's load through host-diag (461 T230; unknown, never a hang, where it cannot); after each sample the builder count make builder-next and the pool-idle guard keep filled steps itself down one while another container is busy and back up once none is, within the tiers' builders setting and two, each step on the lane's log (461 T231, docs/process/audits/builder-count-auto.md); it ends after KARO_SAMPLE_MAX_H hours (12) or past 4 MiB, and a start past that bound begins a new file (feature 451 T274)
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure sampler start
sampler-stop:   ## [project] stop the repository's memory and load sampler, its samples left in place (feature 451 T274)
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure sampler stop
sampler-report: ## [project] the samples of a window as a table, a row for each count of pool trees held and of the code builders among them (a measurement's tree compiles nothing; 461 T163): its hours, anonymous memory median / 90th / 95th / peak against memory.max, samples within 1 GiB of it and over the margin (KARO_MEM_MARGIN_GIB, 7: a GUESS knob), memory and CPU stall seconds, load against the cores, rustc max, OOM kills, hand-ins a clock hour, the pool trees' slot-wait minutes a tree-hour, the largest process outside the builds; beneath it the host's pressure against this container's own, each other container's load read through host-diag and the samples that could not read them, the builder count's own steps (461 T230, T231), and the processor's speed, temperature, power limit and throttled time over the window; LOG= reads sample logs instead, the hand logs of 2026-11-26 too (docs/process/MEASURED_MAX_BUILDERS/measurements/2026-11-26/builder-count/mem-samples-*.log), a table a file (feature 451 T274)   [SINCE=<ISO UTC>] [UNTIL=<ISO UTC>] [LOG="<file> ..."]
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure sampler report $(if $(SINCE),--since "$(SINCE)",) $(if $(UNTIL),--until "$(UNTIL)",) $(if $(LOG),--log "$(LOG)",)

# PROCESS: `COORDINATOR_KEPT_AWAKE.slow_run_answered`
slow-run:       ## [project] a slow run's flag gone through: a figure for each question of docs/process/question-lists/slow-run.md, and with CAUSE= the flag answered (big-change refused while a crate was compiled twice), with MARK= marked later as right, a false alarm or a miss; make watchdog says an open flag again every 10 minutes and make watchdog-report counts the marks (S1639)   [RUN=<check-4027 | b2-3548992; default the last open flag>] [CAUSE=compiled-twice|big-change|mixed|waited|failed|other WHY="<what the figures show>" TASK=<id>|NO_TASK="<why none>"] [MARK=right|false-alarm|miss WHY="<how it was seen>"]
	@SLOW_RUN="$(RUN)" "$(TOOLS_AT)/scripts/gates/karo-gate.sh" lane watchdog slow-run

# PROCESS: STATUS_LINE_SAYS_EACH_ONCE.busy_day_said
session-turns:  ## [project] the coordinating session's turns, a row a day: what started each (the GM, a command's end, an agent's, a hook, the watchdog, another session, its own check), the tokens read and the words and lines written to the GM in turns they did not start, a day past the bar marked; then those of these turns that ended with nothing to tell, by what woke them, and how many ended in a lone mark   [DAYS=<n>, 14]
	@DAYS="$(DAYS)" "$(TOOLS_AT)/scripts/gates/karo-gate.sh" lane watchdog turns

# PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at
pace:          ## [project] {internal} the lane's runner, every four hours: one look at the tasks finished since the last - what each compiled, waited and turned beyond what its own change needed, the session's turns an hour and promotion's minutes and wait a change with them - each figure held to its limit in .settings/pace.json; it builds nothing, and what is past a limit goes to one reader. Only the runner's own call is kept, by KEEP=1; any other prints the page of the hours since the last look, or of those from SINCE= to UNTIL=, and keeps nothing (S2408)   [SINCE=<utc> UNTIL=<utc>] (S1927)
	@gate="$(TOOLS_AT)/scripts/gates/karo-gate.sh"; "$$gate" measure pace $(if $(KEEP),keep,look) "$(SINCE)" "$(UNTIL)"; rc=$$?; \
	  if [ -n "$(KEEP)" ]; then "$$gate" measure trials moved || rc=1; fi; exit $$rc
# PROCESS: SETTING_CHANGED_WITHOUT_TASK.result_stands_while_near
settled:       ## [project] what trials and measurements have settled already, asked before another is run (S2518): each answer kept, by hand in .settings/results.json or by a trial's own look, with the figures it held under - SETTLED while each is near what it was, OWED AGAIN once one has moved further than it may, NEVER TRIED where none is kept - then `KEPT <n> OWED <n> TOLD <n>`; the four-hourly look (make pace KEEP=1) tells the session once of an answer that has moved   [SET=<setting> [TO=<value>]] [ASK="<words of the question>"]
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure trials settled --set "$(SET)" --to "$(TO)" --ask "$(ASK)"
pace-report:   ## [project] the last looks at finished tasks, a line each with what was answered to them, and each figure's limit (S1927); with SINCE= how promotion stood from then to now, and no look: its stops over an hour, its red snapshots by kind (S2465)   [SINCE=<utc>]
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure pace report "$(SINCE)"
split-count:   ## [project] how many of the files git tracks, of the process decisions and of the open tasks are the factory's, the map project's and the project settings, by the lists of .settings/split/, and how many are unplaced, with the files' folders (F532); LIST= prints one list's files instead, an unplaced one after its number of map words. Last the ties between the two sides, by kind; TIES= prints one kind's instead, each with its file and line   [LIST="factory|map project|project settings|unplaced"] [TIES="dependencies|paths|words|documents|candidates|needs|names|one-project"]
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure split $(if $(TIES),--ties "$(TIES)",$(if $(LIST),"$(LIST)",))
split-rename:  ## [project] the move's renaming (F532.T38): this repository's own names, karo and karo, become the factory's in the whole tree INTO=, refused where it holds a change not committed; the lock file and the format follow, and all is staged there, by .settings/split/renaming.json. What it leaves to a person is in that feature's renaming.md. LIVE= instead prints what the files, folders and refs of a .git or a cache folder would be called, and WRITE=1 renames them, once nothing that writes there runs   INTO=<tree> | LIVE=<folder> [WRITE=1]
	@gate="$(TOOLS_AT)/scripts/gates/karo-gate.sh"; \
	  if [ -n "$(LIVE)" ]; then "$$gate" measure split-rename live "$(LIVE)" $(if $(WRITE),write,); exit $$?; fi; \
	  "$$gate" measure split-rename "$(INTO)" || exit 1; \
	  cd "$(INTO)" && ( cd rust && cargo metadata --offline --format-version 1 >/dev/null && cargo fmt --all ) && \
	  git diff --name-only --diff-filter=M | git check-attr --stdin merge | sed -n 's/: merge: keyed$$//p' | grep -v '^rust/Cargo\.lock$$' | \
	  while read -r f; do "$$gate" land --merge-keyed "$$f" "$$f" "$$f" "$$f" || exit 1; done && git add -A .
# PROCESS: TESTS_DECIDE_ON_VALUES.real_git_tests_kept_few
test-starts:   ## [project] the most real git processes that the tests of lane and pace, mended by S2301, and on a line of its own of land_hand_in, by S2313, started in one run of the last three days, and their mean seconds at promotion
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure pace starts
pace-answered: ## [project] {internal} the lane's runner, once a look's reader has ended: its answers taken from its last message, a figure without one filed   LOOK=<utc> LOG=<its log> (S1927)
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure pace answered "$(LOOK)" "$(LOG)"

# PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
screen-turns:  ## [project] the coordinating session's turns that the GM did not start and that drew a line on their screen, one a line, then how many an hour `BY CAUSE`, and `NUMBER <so many an hour> WORK <jobs and agents that ended>`: the number of the complaint that the session is chatty (S1842)   SINCE=<utc> [UNTIL=<utc>, now]
	@SINCE="$(SINCE)" UNTIL="$(UNTIL)" "$(TOOLS_AT)/scripts/gates/karo-gate.sh" lane watchdog screen-turns

# PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
screen-drawn:  ## [project] everything drawn on the GM's screen that they did not ask for, a line a kind: notices, those that come into a running turn too, Stop hook labels, lines of text, marked ones too, tool calls and a hook's own lines (not Claude Code's own recaps and warnings), then `NUMBER <so many an hour> WORK <jobs and agents that ended>` (S1877)   SINCE=<utc> [UNTIL=<utc>, now]
	@SINCE="$(SINCE)" UNTIL="$(UNTIL)" "$(TOOLS_AT)/scripts/gates/karo-gate.sh" lane watchdog screen-drawn

# PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
passed-over:   ## [project] the tasks started while a weightier one stood free in the queue: a line for each task passed over, its worth and where that was read, its filing, its hours of waiting and the starts before it, then those that could not start and `NUMBER <percent of the starts> WORK <tasks started>` (S2455)   SINCE=<utc> [UNTIL=<utc>, now]
	@SINCE="$(SINCE)" UNTIL="$(UNTIL)" "$(TOOLS_AT)/scripts/gates/karo-gate.sh" lane watchdog passed-over

phase-read:     ## [project] let ONE of a started phase task's held old-code files be read for ten minutes (to replace the stage's thin Python function, say), the reason logged - the phase-source guard's escape for the Read tool (feature 444)   FILE=<path> WHY="<reason>"
	@if [ -z "$(FILE)" ] || [ -z "$$WHY" ]; then printf 'make phase-read: FILE=<path> and WHY="<reason>" are required\n' >&2; exit 2; fi
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" phase-read allow "$(FILE)" "$$WHY"

figures:        ## [project] re-run every recorded measurement and report what moved   [SPEC=specs/open/features/NNN-slug; default every spec with a measurements.json]
##  a moved COUNT fails; a timing outside its band is reported and never fails; the file is restored after
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure figures $(SPEC)

agent-census:   ## [project] what each subagent check has cost, from the session transcripts   [SINCE=YYYY-MM-DD] [OUT=<json>]
##  SINCE=<date>   only the runs that started on or after it
##  OUT=<json>     also write the rows to this file
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure agent-census $(if $(SINCE),--since "$(SINCE)",) $(if $(OUT),--json "$(abspath $(OUT))",)

parts-sweep:     ## [tests] run each split guard suite at 1, 2, 3 and 8 parts and report any count whose result differs - after a suite's cases change; never in the gate   [SUITES="test-pair-hooks.sh ..."]
	@set -f; bash tests/hooks/parts_sweep.sh $$SUITES

subagent-cache:  ## [project] what subagents write to the prompt cache fresh, per agent type, and the repeated text in their bundles (feature 383 amendment 6)   [SINCE=YYYY-MM-DD]
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure subagent-cache $(if $(SINCE),--since $(SINCE),)

wave-report:     ## [project] a workflow wave's cost - each agent's first-request cache read and write, the main session's wakes - against the last hand-launched wave (feature 383 amendment 7)   [WF=<.../workflows/wf_*>]
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure wave-report $(if $(WF),--run $(WF),)

.PHONY: process-changes
# PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.changes_counted
process-changes:  ## [project] how the changes to our process went: how many answered the six questions, how many were tried again and why, the share of their tokens the questions took and which answers changed the work, and what the reviewer's blocks on the rule were worth and cost (529 T15), and what Sonnet let by of what Opus blocked (S2602)
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure process-changes

review-yield:     ## [performance] each review check's passes, findings acted on / dismissed / deferred, author-missed, hours and tokens, from the ledger   [SINCE=2026-09-26]
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure review-yield $(if $(SINCE),--since $(SINCE),)
