# COORDINATOR_ONLY_ORCHESTRATES: why

Load this file when: changing, disputing or re-measuring the rule.

The rule and its guard are in `CLAUDE.md` beside this file; the dated changes are in `history.md`. This file holds the reasons:
the incidents behind each part, what each part refuses and passes in full, how the escapes are shaped, and how the guard was
checked. The guard is `rust/guard/src/guards/coordinator_hooks.rs` (with `coordinator_hooks/logs.rs`, `unbriefed.rs` and
`scratch.rs`), tested by [`tests/hooks/test-coordinator-hooks.sh`](../../../tests/hooks/test-coordinator-hooks.sh).

## Where the GM's words are

The rulings are the GM's (label `RULED`); the first two are kept in `specs/461-landing-lane/request.md`:

- **2026-11-28** (461 T129), under the heading "The GM, 2026-11-28 (evening): the thin coordinator is to be enforced by tools, not
  remembered", his second quotation there: a promise that the session will act differently is to be presumed worthless without
  structural tooling-based enforcement. This is why the rule is a guard and not a note.
- **2026-11-30** (461 T255), under the heading "The GM, 2026-11-29 (evening): the builder count is found by measurement, raised
  until a limit shows", the quotation that opens "I'm continuing to see lots and lots of activity and diffs in this session". Its
  last words are the rule as he put it: the session was "supposed to be orchestration and talking to me". (461 T255 dates the
  ruling 2026-11-30; request.md files it under the evening heading of the 29th.)

- **2026-12-09** (477 T273), under the heading "The GM, 2026-12-09 ~11:0Z (after a three-line CLAUDE.md note was filed as its own
  builder task, 477 T272)" in `specs/477-lane-builder-followups/request.md`: rule (h), below.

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
  (`docs/process/coverage-rulings.jsonl`, added by 479 T18) and `docs/records/review-ledger/`, and its git directory, where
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

## The third ruling (2026-12-09): rule (h), the small doc edit

On 2026-12-09 the coordinating session wanted a three-line note in the root `CLAUDE.md`. Rule (d) refused it, so the note was filed
as its own builder task, 477 T272 - a brief, a builder, its checks and a hand-in for three lines - and `escalation-check` ruled
that the wrong route. The GM, in his words:

> Okay, so does a 1-line edit to CLAUDE.md need its own task?  That's a LOT of overhead, right? Does our tooling allow for "commit directly to staging" for things like this?

> Yeah, because we have a LOT of markdown files and other doc files, so being able to tweak wording in them without a full task seems important.

> How do we enforce the correct behavior for this kind of small write to save time and tokens in the future?

The tooling already committed directly to `staging`: `make file-staged MSG= FILES=<paths>` files the coordinator's own commit
there, with no builder, and the correctness tier promotes it. What stood in the way was the guard. And the only way past it,
`COORDINATOR_EDIT_OK`, counts against the falsifier (more than two escapes a day) in `docs/process/audits/coordinator-guard.md`. So
477 T273 made the cheap route the one the guard itself names:

- **(h) passes** the main session's Edit of a `.md` file that (b) or (d) holds, where the edit is small: at most `SMALL_LINES` (6)
  lines and `SMALL_BYTES` (1,200) bytes on either side, not `replace_all`. The pass carries one notice line naming its filing,
  `make file-staged MSG="<subject>" FILES="<the doc>"`. Both sizes are GUESS knobs. The live case was a three-line note on its
  anchor line (four lines); six leaves room for a sentence rewrapped, and 1,200 bytes is six lines of the docs' wrap, so a long
  paragraph held on one line is not small.
- **Still refused**, as a doc the session may not tweak alone:
  - a generated file: `docs/generated/`, a feature's `archive/`, `plan-done.md`, `tasks-done.md`, and any file whose first five lines
    say `DO NOT EDIT`;
  - a pool map's `.notes.md`, which the engine reads (the delta's `ENGINE_DIRS` counts it as engine);
  - a file under a `fixtures` directory, which a test reads;
  - an edit that changes a quotation: a `>` line, or a span in straight, curly or corner quotes, from the old text that is missing
    from the new. A straight-quoted value after `=` and the quotes inside a code span do not count. The GM's SOURCE blocks stay
    `source_block_hooks`'.
- **Still refused, by how it is written**: a Write (the whole file) and a shell write. Only the Edit tool states its old and new
  text, so only an Edit can be judged small.
- **What the refusal says**: for a `.md` doc refused for how it was written (a Write, a shell write, a larger edit, a changed
  quotation), it opens with the reason and then the small-edit route with its limits; a builder's route and the escape come after.
  So the session reads the cheap way in the error itself, not "brief a builder", which is the GM's question of enforcement. A file
  refused for what it is (generated, a pool map's notes, a fixture) takes no small edit, so its refusal names what changes it and
  a builder instead (message-check's FAIL of the first wording, which offered the route there too).
- **Untouched**: a spec's `spec.md` and `plan.md` stay with rule (a) and the `spec-cycle` agent, as the feature's contract; files
  that are not `.md` stay with (b) or (d).

Falsifier for (h): a doc edit filed this way that a later check refuses or reverts (a broken link, a stale term, a check owed on
the page), or the knobs passing an edit a builder's review would have caught. Either moves the knobs down or adds the file to the
refused list.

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

**Never refused:** a small Edit of a `.md` doc ((h)), `request.md`, `tasks.md`, the reviewer notes, their coverage ledger, the review ledger, the git directory,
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
