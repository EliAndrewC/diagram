# COORDINATOR_ONLY_ORCHESTRATES: why

Load this file when: changing, disputing or re-measuring the rule.

The rule and its guard are in `CLAUDE.md` beside this file; the dated changes are in `history.md`. This file holds the reasons:
the incidents behind each part, what each part refuses and passes in full, how the escapes are shaped, and how the guard was
checked. The guard is `rust/guard/src/guards/coordinator_hooks.rs` (with `coordinator_hooks/logs.rs`, `unbriefed.rs` and
`scratch.rs`), tested by [`tests/hooks/test-coordinator-hooks.sh`](../../../tests/hooks/test-coordinator-hooks.sh).

## Where the GM's words are

Both rulings are the GM's (label `RULED`), and both are kept in `specs/461-landing-lane/request.md`:

- **2026-11-28** (461 T129), under the heading "The GM, 2026-11-28 (evening): the thin coordinator is to be enforced by tools, not
  remembered", his second quotation there: a promise that the session will act differently is to be presumed worthless without
  structural tooling-based enforcement. This is why the rule is a guard and not a note.
- **2026-11-30** (461 T255), under the heading "The GM, 2026-11-29 (evening): the builder count is found by measurement, raised
  until a limit shows", the quotation that opens "I'm continuing to see lots and lots of activity and diffs in this session". Its
  last words are the rule as he put it: the session was "supposed to be orchestration and talking to me". (461 T255 dates the
  ruling 2026-11-30; request.md files it under the evening heading of the 29th.)

## The first incident (2026-11-28): rules (a), (b) and (c)

On 2026-11-28 the coordinating session wrote two spec amendments itself, through ten review rounds, and carried, merged and
hand-landed five changes itself, then promised to hand such work to agents. The GM's answer (above) is that a promise is not
enforcement, so 461 T129 built the guard. It judges the MAIN session only (a payload with no `agent_id`), and only in a clone that
has a builder pool: a session with no builders has nobody to hand the work to.

- **(a) Spec and plan writes.** A write of `specs/<feature>/spec.md` or `plan.md` is refused, naming the ONE dispatch of the
  `spec-cycle` agent with the feature and the clone. Since 464 T84 that agent runs `spec-amend` and `spec-fidelity` to FAITHFUL
  and returns one line. A new feature's first spec and each `## Review history` line are `spec-amend`'s too (8 of the replay's
  refusals were these).
- **(b) Code writes.** A write of a file under `rust/` or `scripts/` in its clone is refused, naming `make builder-brief`. 461's
  plan D13 had already said that the coordinator's own code changes go to a builder; nothing held it until this guard.
- **(c) Carries.** `make carry`, `git merge <rev>` or `git cherry-pick <rev>` run in its clone is refused without
  `CARRY_HERE_OK="<reason>"`. A merge's or pick's `--abort`, `--continue`, `--quit` or `--skip` carries nothing and passes. The git
  refusal names `scripts/sync-with-main.sh sync-in` for a sync with main.

## The second incident (2026-11-30): rules (d) and (e)

Two days later the GM still saw the session's diffs scroll by (his words, above). That day it had written
`docs/process/audits/lane-end-carry-tries.md` itself. 461 T255 added two rules:

- **(d) Every other file.** An Edit, Write or NotebookEdit of any file of its clone is refused, but for the files the
  coordinator keeps: a feature's `tasks.md` and `request.md`, the reviewer notes (`docs/process/reviewer-notes.md`),
  their coverage ledger (`docs/process/coverage.jsonl`, added by 479 T02), its coverage-check rulings
  (`docs/process/coverage-rulings.jsonl`, added by 479 T18) and `docs/records/review-ledger.md`, and its git directory, where
  its make targets write records and reports. The refusal names `make builder-brief` and the tasks that automate the session's
  hand fixes (464 T118/T133, T130 and 461 T254). Since 461 T260 the shell's writes are held too: a heredoc or redirect into
  `docs/process/audits/` had passed where the Edit tool was refused. A git DISCARD of such a file, the committed text put back
  (`shared::tree::written::discards`), is left free.
- **(e) Scripts over the logs** (`coordinator_hooks/logs.rs`). A Bash script over `.git/l7r-events`, `.git/builder-pool.log` or
  `.git/l7r-lane` longer than a one-line read is refused, naming a measurement brief or a `model: "sonnet"` read agent. Longer
  means an interpreter (python, awk, jq, perl and the like) in a command naming a log, a loop over one, a second pipeline reading
  one, or a third command in the one that does; a width cut such as `cut -c1-200` is not counted. The command count is
  `ONE_LINE_COMMANDS`, 2, a GUESS knob. Since 461 T260 the one-line read is free wherever it sits in a compound command. A log
  named only in quotes, or in a heredoc body that no interpreter runs, or bare without a `/` before it, is a mention, not a read.

## The later rules: (f) and (g)

- **(f) A hand-briefed builder** (`coordinator_hooks/unbriefed.rs`, 470 T13). An ad-hoc SUBAGENT's Edit, Write or NotebookEdit of a
  file (d) holds is refused where its dispatch carried no `BUILDER-BRIEF` line: a builder briefed by hand, building in the
  coordinator's tree. Its escapes are the dispatch's `BUILDER_BRIEF_OK: <reason>` line or the clone's live `COORDINATOR_EDIT_OK`
  permit. (The old decision.md did not carry this rule; it is written here from the guard's code.)
- **(g) Reading a scratchpad file** (`coordinator_hooks/scratch.rs`, 470 T102). The main session's Read of a file under a Claude
  scratchpad (`/tmp/claude-<uid>/<project>/<session>/scratchpad/`, any session's) is refused, naming its `cat` (or
  `sed -n '<a>,<b>p'` for an offset or limit) through Bash. Why: a file the Read tool read is re-attached whole after every compaction. On
  2026-12-04 four stale scratchpad files, 20,886 bytes (two morning-report drafts, the 12-03 handover and an old brief), came back
  into the coordinator's context a day after they were read. A subagent's Read passes: a builder reads its brief file with Read by
  design and ends at its report. The escape is `SCRATCH_READ_OK="<reason>" true`, a ten-minute permit of its own for the Read tool
  (an image, say), recorded.

## What counts as a write

A Bash command's writes are judged as an Edit's are, by `shared::tree::written`, the event log's own reading of `writes`: a
redirect, `sed -i`, `tee`, `cp`, `mv` and a Python program's literals. Since 461 T148 a git write's files count too:

- `checkout <rev> -- <paths>`, `checkout <rev> <paths>`, a sole `checkout <path>` that is on disk (a branch named like a file is the
  rare over-refusal), and `--ours`/`--theirs`;
- `restore`, but not `--staged` alone;
- `apply <patch>`'s `---`/`+++` files, but not `--check`, `--stat`, `--numstat`, `--summary` or `--cached`;
- a directory a pathspec names is held where a held file can lie under it: the clone, `rust`, `scripts`, `specs` or a feature's
  directory;
- `stash pop|apply`, and an `apply` whose patch the hook cannot read or the same command writes first (`git diff > p; git apply p`,
  read before its redirect runs), are a write of the whole clone, since only git could read their files.

Why all of them (461 T148, "see them all or none"): after T129 landed, the coordinating session wrote held files through git with no
escape and no log row - 4 single-file writes (a held plan.md taken by `checkout staging -- ...`, and three discards of its own rust/
edits) and 37 merge commands that wrote 431 held paths, 2026-11-28 18:58Z to 2026-11-29. The count is
`docs/process/COORDINATOR_ONLY_ORCHESTRATES/measurements/2026-11-29/461-t92-t148/results.md`. Before T129, the replay's one miss was a `git apply` of 462's
plan.md at 2026-11-28 17:03:53Z.

**NOT SEEN, and why.** A write a program makes inside itself, whose paths no word of the command names: `make` and its recipes; a
patch given on stdin; `git pull`, `reset`, `revert`, `clean` and a whole-tree `checkout` (a sync or a discard of the tree, outside
T148's line); a formatter (`cargo fmt`); a script run by name; a path only a shell variable or a computed Python expression names;
a Python literal naming a file not yet on disk.

**Never refused:** `request.md`, `tasks.md`, the reviewer notes, their coverage ledger, the review ledger, the git directory,
scratch (but for (g)'s Read), a pool tree's files, every call of a subagent (but for (f)), a session whose clone does not resolve,
and a clone with no pool.

## How the escapes are shaped

Each escape is a reason of two words or more, and each use is recorded (`make guard-log GUARD=coordinator`).

- `COORDINATOR_EDIT_OK="<reason>"` covers (a), (b), (d) and (e). It goes in the Bash command that writes, or in any Bash command
  first (`COORDINATOR_EDIT_OK="<reason>" true`), which opens ten minutes for the Edit and Write tools, since they carry no command.
  The ten minutes are `PERMIT_SECONDS`, a GUESS knob.
- `CARRY_HERE_OK="<reason>"` covers (c).
- The two do not cover each other. The repair of a conflict that a `CARRY_HERE_OK` carry left states `COORDINATOR_EDIT_OK` too,
  and both write refusals name that case. All 10 of the replay's plan.md refusals and 2 of its code ones were such repairs, for
  which the `spec-cycle` agent and a builder are the wrong route. One reason for both was weighed and left: the repairs were shell
  writes, which the Edit tool's permit does not cover.
- A mention of either token (a quoted note, a search) is no use of it and opens no permit.

## How it was checked before it landed

Replayed on 2026-11-28's 817 main-session Bash, Edit and Write calls: 110 were refused (49 spec or plan, 37 code, 24 carries), and
none of the day's request.md appends, task filings or port-talk notes that wrote no held file was.

## Kept elsewhere, and pointed to

- `docs/process/audits/coordinator-guard.md` - the guard's audit entry: its falsifier, threshold, cost and cadence, and what was
  weighed and not taken. It also audits `spec-amend` and `spec_commit_hooks.rs`, so it stays with the audits.
- `docs/process/WHO_MAY_WRITE_WHERE/` - the guard cites that ident too, and its decision.md carries the same guard row.
- `docs/process/process-decisions.md`, its dated list of measurements: the entry for this directory's `measurements/2026-11-29/`
  (461 T92 NOT ARISEN, T148 ARISEN) and the one for `docs/records/measurements/2026-11-30/461-t203/` (461 T203/T191: the guard reads
  a same-call diff and apply by the diff's files).
- `docs/process/process-decisions.md`, "The builders' context cap stays at 300k, builders stay, and briefs are sized (decided
  2026-11-25)", with `docs/process/audits/delegating-to-builders.md`: the older decision that builders do the code at all, and that
  a one-turn edit is the coordinator's own.
- `specs/464-develop-to-main-tier/arbiter.jsonl`, line 7: a round arbiter ask on an over-refusal escaped with `COORDINATOR_EDIT_OK`
  (a same-call `git apply` of a free file).
