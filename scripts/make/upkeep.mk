# The disk, the backups, the generated pages, the repository's settings and state.

# PROCESS: UNLANDED_WORK_BACKED_UP.saved_without_landing
backup:         ## [project] save this tree's commits to backup/<its directory's name> on GitHub without landing them - no gate runs (the GM 2026-11-07: "stop landing things until we've gotten this time down")
	@"$$(git rev-parse --show-toplevel)/scripts/sync-with-main.sh" backup

# The sweep a prompt starts once a day (rust/guard/upkeep/src/guards/scratch_sweep_hooks.rs), run now; DRY=1 takes no lock and stamps nothing.
# PROCESS: DISK_SWEPT_BY_AGE.scratch_by_age
scratch-sweep:  ## [project] remove finished sessions' scratch under /tmp/claude-<uid> now - idle 3 days, held by no live process, never this session's (449 T103), and the review snapshots of the main checkout and the old shape's session clones idle a week and dead .gencache stores (451 T246); DRY=1 lists what it would remove and the total   [DRY=1]
	@"$$(git rev-parse --show-toplevel)/scripts/hooks/l7r-guard.sh" --scratch-sweep $(if $(DRY),dry,now)

# THE DISK AND THE BUILD CACHE (451 T158, rust/guard/upkeep/src/guards/scratch_sweep_hooks/disk.rs; the GM 2026-11-22: "make sure that we clean
# up after ourselves in terms of the file system"): the cache's share of the sweep alone, idle past HOURS (12, a GUESS knob), never in a
# build directory a process holds; DISK_FLOOR, the first line of make done and make land, refuses below the free-space
# floor (L7R_DISK_FLOOR_GB, 15, a GUESS knob), naming the largest build directories and the scratch worktrees; DISK_OK="<reason>" escapes,
# recorded. make land, once it lands, removes the landed tasks' own /tmp/t<N> scratch (`landed`; left to the age rule where another
# feature started a task of that number within the day) and names every scratch worktree (a registered worktree of the main checkout outside its .worktrees/, or of an old-shape session clone outside /diagram/.clones)
# with the command removing it. The day's sweep (make scratch-sweep, and a session's first prompt) takes /tmp/t<N> and /tmp/tmp.* idle a
# day, task outputs idle a day, and past the cache's size budget (L7R_CACHE_BUDGET_GB, 100) what in the cache is not in use, whatever its age.
# THE BUDGET HELD (451 T245, sweep/evict.rs): past the budget, live trees' profiles idle HOURS go, an idle tree's first and the least
# recently built first, until the cache is within it; a removed worktree's build directory goes with it (no idle wait); below
# L7R_DISK_FREE_PCT (20, a GUESS knob) of the disk free, a prompt starts the same eviction (at most hourly) and the next prompt says
# what it freed.
# PROCESS: DISK_SWEPT_BY_AGE.idle_profiles
cache-clean:    ## [project] free the build cache (~/.cache/l7r-cargo-target): a build directory proven dead (no code path builds into its name, every tree its dep-info names gone), what at its root is no build directory once idle (a loose file, a shell of cargo's markers alone; 451 T523), past the budget (L7R_CACHE_BUDGET_GB, 100) live trees' profiles idle HOURS (12), an idle tree's first, and a crate's variants past its newest 16, never in a build directory a build is in; and inside every live profile no process holds, a crate's incremental directories unwritten L7R_CACHE_STALE_HOURS (48) before the profile's last build, its newest kept while a manifest names the crate, a build elsewhere or not (451 T515); and first the builds a tree's own Cargo.lock says no code there can use (494 T97); names the scratch worktrees to remove (451 T158, T245)   [DRY=1] [HOURS=<n>]
	@$(if $(HOURS),L7R_CACHE_IDLE_HOURS="$(HOURS)" ,)"$$(git rev-parse --show-toplevel)/scripts/hooks/l7r-guard.sh" --scratch-sweep $(if $(DRY),cache-dry,cache) </dev/null
# The sweep the lane's runners start each hour, run now (rust/guard/upkeep/src/guards/scratch_sweep_hooks/sweep/hourly.rs, its knobs at the
# top). It lists alone unless DRY=0 is given, that word and no other.
# PROCESS: DISK_SWEPT_BY_AGE.swept_hourly
disk-sweep:     ## [project] what the hourly disk sweep would take now, by part, whatever builds run (a tree whose own build runs is passed over): the build output of trees that are gone, builders' unused tool/ build state, incremental folders unwritten 6 h, artifacts a later build replaced a day ago, /tmp scratch idle 6 h moved to .git/l7r-tmp-kept, and what has stood there 3 days deleted; it only lists unless DRY=0, which does it and adds a line to .git/l7r-lane/disk-sweep.jsonl   [DRY=0]
	@nice -n 19 ionice -c 3 "$$(git rev-parse --show-toplevel)/scripts/hooks/l7r-guard.sh" --scratch-sweep hourly $(if $(filter 0,$(DRY)),act) </dev/null
# PROCESS: MECHANISM_ARRIVES_WITH_AUDIT.overdue_listed
# THE AUDIT REGISTER (451 T259): one entry per optimization or procedure that costs time or tokens, each with its measurement and its
# falsifier; `make static` and the push refuse a new guard module, threshold, gate-chain target or agent file that no entry names.
audits:         ## [project] the audit register (docs/process/audits/): every entry, the overdue first by its cadence, each with its falsifier, threshold and last audit (451 T259)
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check audit-register --list --root "$$(git rev-parse --show-toplevel)"
disk-audit:     ## [project] every place this container writes - the build cache by tree, /tmp/claude-<uid> by session, /tmp/l7r-*, the rest of /tmp, this project's transcripts, the guard log, the old shape's session clones, the mirror, ~/.cache, and within the clones and the mirror their tasks' .git/t<N>, handoff folders, review snapshots and .gencache - each with its size, owner, age and budget, the total against the disk, the host's podman storage named as the host's, and what the low-disk eviction would free now; removes nothing (451 T245, T246)
	@"$$(git rev-parse --show-toplevel)/scripts/hooks/l7r-guard.sh" --scratch-sweep audit </dev/null

# PROCESS: CONFLICT_MARKERS_NEVER_STAGED.file_declares
# PROCESS: FILE_LINE_CAP.reason_in_file
audit:          ## [project] how the gate has actually been used - every run and every bypass
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure audit runs
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure audit guards
	@printf '\033[1mFiles past the ~1,000-line bar\033[0m (docs/process/FILE_LINE_CAP/ - GATED since feature 173)\n'
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check file-scale --list .
	@printf '  A file over the bar FAILS `make lint`, and so `make done` and the push. The one way out\n'
	@printf '  is the ordered-data carve-out, stated IN the file as `FILE_SIZE_OK: <reason>` and\n'
	@printf '  listed above with its reason - a carve-out nobody can enumerate is one nobody revisits.\n'
	@printf '  If the bulk is a roster restating code elsewhere, DERIVE it, do not split (docs/process/FILE_LINE_CAP/why.md).\n\n'
	@printf '\033[1mFiles allowed to carry a conflict triple\033[0m (feature 241 - the file-level exemption)\n'
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" check conflict --list .
	@printf '  Declaring it makes the WHOLE file invisible to the hook and to the backstop, so a real\n'
	@printf '  conflict committed into one of these is caught by nothing - which is why the reason must be\n'
	@printf '  argued, must open its line, and is listed here with the file that claims it.\n\n'
	@printf '\033[1mClass entries with no research section\033[0m (feature 234 - the declared-silence form)\n'
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" registry silent --root "$$(git rev-parse --show-toplevel)"
	@printf '  A broken heading and a deliberate silence are told apart by this FORM, never by a non-match.\n\n'
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure audit claims

docs:           ## [project] regenerate docs/generated/make-targets.html from this Makefile's own `##` lines
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" make-docs . --write

help:           ## [project] list every target with its one-line purpose
	@printf '\n\033[1mOperations\033[0m - everything runs through one of these.\n\n'
	@grep -hE '^[a-z][a-z0-9-]*:.*##' $(MAKEFILE_LIST) | sed 's/:.*##/\t/' | sort | awk -F'\t' '{printf "  \033[1m%-18s\033[0m %s\n", $$1, $$2}'
	@cost=$$($(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure gatecost done 2>/dev/null); \
	 printf '\nCheapest first: quick | reference | done (NOT the quick one) | done FULL=1'; \
	 [ -n "$$cost" ] && printf '   -   `make done` median %s s over its recent recorded runs (`make audit`)' "$$cost"; \
	 printf '\n'

.PHONY: docs-audit
docs-audit:     ## [project] the per-file docs audit: one keep / delete verdict for every docs/ path, or each measurement unit and process ident folder, a TSV to stdout (path, files, verdict, evidence) - live where code, the Makefile, an agent, a reviewed doc or an open task's line names it; a closed task's files, .tooling/logs/ and saved measurements are history (484 T30, 484 T29's t29-audit.sh promoted)
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" measure docs-audit

use-feature:  ## [project] make F this tree's active feature for the hooks (.tooling/feature.json) - instead of writing the file by hand (the round arbiter on hour:396@1)   F=<feature number>
	@if [ -z "$(F)" ]; then printf 'make use-feature: F=<feature number> is required - e.g. make use-feature F=396\n' >&2; exit 2; fi
	@cd "$$(git rev-parse --show-toplevel)" && d=$$(scripts/gates/l7r-gate.sh find "$(F)") || exit 2; mkdir -p .tooling && printf '{\n  "feature_directory": "%s"\n}\n' "$$d" > .tooling/feature.json && printf 'use-feature: .tooling/feature.json names %s; export SPECIFY_FEATURE=%s\n' "$$d" "$${d##*/}"

# PROCESS: SESSION_STEPS_BACK_HOURLY.opened_past_hour
step-back:  ## [project] the feature's hourly checkpoint: open it and build the round arbiter's step-back bundle (feature 383)   [TRIGGER=hour:<f>@<n> TRANSCRIPT=<jsonl> SINCE=<ISO> UNTIL=<ISO>: replay an hour]
	@cd "$$(git rev-parse --show-toplevel)" && if [ -n "$(TRIGGER)" ]; then scripts/gates/l7r-gate.sh measure step-back "$(TRIGGER)" --root "$$(pwd)" $(if $(TRANSCRIPT),--transcript "$(TRANSCRIPT)",) $(if $(SINCE),--since "$(SINCE)",) $(if $(UNTIL),--until "$(UNTIL)",) $(if $(OUT),--out "$(OUT)",); else t=$$(scripts/gates/l7r-gate.sh reviews checkpoint open) && scripts/gates/l7r-gate.sh measure step-back "$$t" --root "$$(pwd)"; fi

land-tooling:  ## [project] land the named TOOLING files on main by themselves, mid-feature (feature 379)   FILES="scripts/x.py tests/tooling/test_x.py"
	@set -f; "$$(git rev-parse --show-toplevel)/scripts/land-tooling.sh" $$FILES; rc=$$?; \
	  if [ $$rc = 0 ]; then "$$(git rev-parse --show-toplevel)/scripts/state-sync.sh" push --detach || :; fi; exit $$rc

# THE TOOLING STATE (feature 451 T258): a landing's own push made, this repository's check answers and event logs follow it to the private
# tooling-state repository, detached - the landing's exit is its own, and a failed state push is one line at the next landing.
state-push:     ## [project] push this repository's check answers, event logs and run records (.git/record-checks, .git/l7r-events, .git/l7r-records, 462 T595) to the private tooling-state repository, on the coordinator's tree's branch (coordinator, 463 T87) - what make land and make land-tooling run, detached, after their own push; never a refusal (feature 451 T258)
	@"$$(git rev-parse --show-toplevel)/scripts/state-sync.sh" push
state-restore:  ## [project] bring the check answers, event logs and run records back from the private tooling-state repository into this repository (a fresh clone, a lost container's replacement): merged, an answer by its record's utc, a log by the lines it lacks and a run record the store lacks added, nothing newer here overwritten (feature 451 T258)   [FROM=<another container's branch name>]
	@"$$(git rev-parse --show-toplevel)/scripts/state-sync.sh" restore $(FROM)
git-settings:   ## [project] set this repository's git settings once, in the config every tree shares: the committer's identity, the push setting, the merge drivers; an origin that is not GitHub's is said, never re-pointed (494 T93)
	@"$$(git rev-parse --show-toplevel)/scripts/container/setup-dev-env.sh" --git-config

agent-sync:     ## [project] write into each agent file the text every dispatch of that check shares (the modal guidelines), from its source (feature 383 amendment 6)
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" reviews agent-sync
