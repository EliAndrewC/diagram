# The pilot: COORDINATOR_ONLY_ORCHESTRATES in the new layout

Feature 483 T03, 2026-12-08, built on staging at 08bc7d63ca. This note is for the GM's morning review. It says what the new layout
is, where each part of the old `decision.md` went, what was found about the ident outside its directory and what was done with it,
and how "no fact lost" was checked. Nothing here is a rule yet: the other 103 idents keep the old layout until the GM has reviewed
this one (spec FR-001).

## The new layout

`docs/process/COORDINATOR_ONLY_ORCHESTRATES/` now holds:

- `CLAUDE.md` (1,533 bytes) - the rule card. Its first line is the ident and its one-line summary. Then the rule in three
  sentences, the guard and its seven refusals as bullets, the escapes, the trigger, and an index of the other files, each with when
  to load it. It holds no reasons. Claude Code loads it whenever a file in the directory is read with the Read tool.
- `why.md` (10,931 bytes) - the reasons, opening "Load this file when: changing, disputing or re-measuring the rule." It holds the
  two incidents behind the rule, what each rule refuses and passes in full, what the guard counts as a write and what it does not
  see, how the escapes are shaped, how the guard was checked before it landed, and pointers to what is kept elsewhere. The GM's
  words are pointed to (file and heading), not quoted, but for five words that are the rule itself ("supposed to be
  orchestration and talking to me").
- `history.md` - append-only. Its 2026-12-07 entry is unchanged; a new 2026-12-08 entry records this move and holds the dated
  rulings that sat inside the old table cell, each under its own date, oldest first (2026-11-28 to 2026-12-07).
- `ident.json` - unchanged but for the new `summary`: "The coordinating session talks to the GM and orchestrates; agents and
  builders do the work" (90 characters).
- `measurements/` - unchanged (484 T10 moved it in).
- `decision.md` - removed.

The one code citation, in `rust/guard/src/guards/coordinator_hooks.rs`, was rewritten by `make process-cite` into two lines: this
ident with its summary, then `WHO_MAY_WRITE_WHERE` bare on a line of its own.

Choices made in the writing, for the GM to keep or change:

1. **why.md also holds the rules in full**, not only the reasons. The card names each refusal in a few words; the detail a person
   changing the guard needs (which git forms count as a write, what is NOT SEEN, what is never refused) went to why.md, because the
   card must stay small and the old decision.md held all of it. A separate file for the mechanism (a third file) was the other
   option; it would make the layout larger for every ident.
2. **The card names the guard file and its tests live in why.md**, to keep the card near 1.5 KB.
3. **Rule (f) was added.** The guard has seven rules, (a) to (g); the old decision.md, moved verbatim from the guard table, carried
   six and skipped (f), a hand-briefed subagent's edit (470 T13, 2026-12-02). The card, why.md and history.md now carry it, marked
   as written from the code.
4. **One ambiguity settled by the code.** The old text listed "...`docs/records/review-ledger.md` and its git directory" among the
   files the coordinator keeps; "its git directory" there was the last of that kept list, as the guard's `kept()` shows (it lets
   `.git` through). why.md now lists the git directory among the kept files and under "Never refused".
5. **The summary** is 90 characters, over the "about 80" aim and under the 120 limit, and holds no snake_case or CamelCase word, so
   `make lint-fix` will not quote anything in it (plan D5's risk).

## Where each block of the old decision.md went

The old file (7,649 bytes) was a heading, a "The decision" paragraph and an "Its guards" table of one row, whose rule cell was one
line of about 7,000 characters. Its blocks and their places:

- **Heading** ("the coordinating session orchestrates and does not build") - CLAUDE.md's first line, now the summary.
- **"The decision" paragraph** - the rule, the dispatches and the escapes: CLAUDE.md, "The rule" and "Escape". "A promise to do
  better next time is not enforcement": CLAUDE.md's rule. "The GM, 2026-11-28 and 2026-11-30" and the record of his words: why.md,
  "Where the GM's words are".
- **The rule cell, in order:**
  - the opening (461 T129, the GM's 2026-11-28 words, the incident of two amendments and five carries) - why.md, "The first
    incident"; history.md, 2026-11-28. The quote is pointed to, not copied.
  - (a) spec and plan writes, 464 T84, the 8 refusals - why.md, "(a)"; history.md, 2026-11-29 for 464 T84.
  - (b) code writes, plan D13 - why.md, "(b)".
  - (c) carries, the `--abort` family, the `sync-in` pointer - why.md, "(c)".
  - (d) every other file, 461 T255 and the GM's 2026-11-30 words, the kept files (479 T02, T18), the hand-fix tasks (464
    T118/T133, T130, 461 T254), `lane-end-carry-tries.md`, 461 T260's shell writes and the free discard - why.md, "The second
    incident"; history.md, 2026-11-30 and 2026-12-06/07.
  - (e) scripts over the logs, `ONE_LINE_COMMANDS`, 461 T260, what counts as a mention - why.md, "(e)"; history.md, 2026-11-30.
  - what counts as a Bash write and the 461 T148 git forms - why.md, "What counts as a write".
  - "WHY all of them" (461 T148: 4 single-file writes, 37 merges, 431 paths, the 17:03:53Z miss) - why.md, same section;
    history.md, 2026-11-29.
  - NOT SEEN - why.md, "NOT SEEN, and why".
  - (g) scratchpad reads, 470 T102, the 20,886 bytes of 2026-12-04, `SCRATCH_READ_OK` - why.md, "(g)"; history.md, 2026-12-04.
  - Never refused - why.md, "Never refused".
  - the escapes, the ten-minute permit, why the two do not cover each other (10 plan.md and 2 code refusals), mentions opening no
    permit - CLAUDE.md, "Escape" (short); why.md, "How the escapes are shaped" (full).
  - the replay (817 calls, 110 refused: 49, 37, 24) - why.md, "How it was checked"; history.md, 2026-11-28.
- **The mechanism cell** - the guard file: CLAUDE.md, "Enforced by"; the test script and its link: why.md's opening.

## What was found outside the directory, and what was done with it

The search, at 08bc7d63ca: the talk-through's answer D's candidates, and `git grep -n COORDINATOR_ONLY_ORCHESTRATES -- docs dev
specs` (`dev/` no longer holds process files; 484 moved them to `docs/`). The grep had 33 hits in 15 files, 3 of them in the
ident's own directory. Nothing was moved in; everything is pointed to, for the reason given with each.

- **docs/process/process-decisions.md** (160,511 bytes) - no entry of its own for this ident. Two lines of its dated measurement
  list name it (this directory's `measurements/2026-11-29/` and `docs/records/measurements/2026-11-30/461-t203/`), and its
  2026-11-25 decision on the builders' context cap holds the older ruling that builders do the code and the coordinator keeps a
  one-turn edit. Pointed to from why.md: each is one line or one entry in a list of many decisions, and the 461-t203 measurement
  also serves the gate's write lock.
- **docs/gm-rulings.md** (21,053 bytes) - no row about this ident; both of the GM's quotes are in
  `specs/461-landing-lane/request.md`, so no entry was added there.
- **docs/process/audits/coordinator-guard.md** (5,919 bytes) - the guard's audit entry: falsifier, threshold, cost, cadence and what
  was weighed and not taken. Pointed to: it also audits `spec-amend` and `spec_commit_hooks.rs`, and the audit register reads it in
  place. `docs/process/audits/delegating-to-builders.md` (2,254 bytes) is pointed to beside the 2026-11-25 decision. Also seen:
  `docs/process/audits/review-cycle-agents.md` names 461 T129 in a sentence about another guard; not pointed to.
- **Arbiter rulings** - of 73 arbiter files, one line names the guard: `specs/464-develop-to-main-tier/arbiter.jsonl` line 7, an
  over-refusal escaped with `COORDINATOR_EDIT_OK`. Pointed to: it is a ruling on a batch, kept with its feature.
- **docs/process/WHO_MAY_WRITE_WHERE/decision.md** - carries the same guard row word for word (the guard cites both idents).
  Listed and NOT touched (FR-001); the rollout will have to decide whether that row is cut to a pointer here.
- **The other grep hits** - measurement tables of 481 and 484 (`groups.tsv`, `measurements-units.tsv`, `paths.tsv`, `refs.tsv`),
  484's `moved.md`, 481's archived T20, and 483's own spec, plan, tasks, queue and request.md. They are records of other tasks'
  work, not facts about the rule; left in place, not pointed to. request.md is the GM's words and is never moved.

## How "no fact lost" was checked

As 481's SC-002: every task number, plan decision, date and time, figure, CONSTANT and backticked name in the old decision.md
(153 distinct tokens) was looked up in CLAUDE.md, why.md and history.md together:

```
OLD=<the old decision.md, from git show 08bc7d63ca:docs/process/COORDINATOR_ONLY_ORCHESTRATES/decision.md>
{ grep -oE '[0-9]{3} T[0-9]+(/T[0-9]+)?' $OLD; grep -oE '\bT[0-9]+\b' $OLD; grep -oE '\bD[0-9]+\b' $OLD;
  grep -oE '20[0-9]{2}-[0-9]{2}-[0-9]{2}( [0-9:]+Z)?|[0-9]{2}:[0-9]{2}(:[0-9]{2})?Z' $OLD; grep -oE '\b[0-9][0-9,]*\b' $OLD;
  grep -oE '\b[A-Z][A-Z_]{3,}\b' $OLD; grep -oE '`[^`]+`' $OLD | tr -d '`'; } | sort -u > facts
while IFS= read -r f; do grep -qF -- "$f" new || echo "MISSING: $f"; done < facts   # new = CLAUDE.md + why.md + history.md
```

The first run found 3 missing (a path written relative, a `sed -n` form broken across a line, "NOT SEEN" recased); fixed, the
second run found 0 of 153 missing. The prose was then read clause by clause against the list above.

The pointers to the GM's words (SC-002): each heading named in why.md and history.md was opened in
`specs/461-landing-lane/request.md` and holds the words (a section read by heading, the quoted text found once in each). The
2026-11-30 words sit under the 2026-11-29 (evening) heading there; why.md says so.

## The other measures

- history.md: `git diff` shows only lines added after the 2026-12-07 entry (0 lines removed or changed).
- `git diff --stat`: the pilot's directory, `rust/guard/src/guards/coordinator_hooks.rs`, this note and 483's tasks.md and
  plan.md; no other ident's directory. Folded in (a finding of this task, filed and folded by `make task-add FOLD_INTO=T03`):
  `coordinator_hooks/logs.rs`'s header and one test label in `tests/hooks/test-coordinator-hooks.sh` called the log rule (d); the
  guard and the card call it (e), and both now say (e).
- `make process-cite IDENT=COORDINATOR_ONLY_ORCHESTRATES`: first run 1 citation rewritten and split; second run 0 rewritten, 1
  already right.
- check-process-idents over the tree: 104 idents (1 new layout, 103 old), 157 citations in 112 files, none owed - passes.
- `make claims-owed KIND=process`: 134 process claims owed, every one `new` (no claim has an index row yet), the two of
  `coordinator_hooks.rs` among them. `make claims-triage KIND=process`: no claim owed a triage (a triage is only for an indexed
  claim whose page moved). `make claims-bundle KIND=process OWED=1`: 134 claims; its `idents/COORDINATOR_ONLY_ORCHESTRATES/` holds
  CLAUDE.md, why.md and ident.json, the card byte-identical to the tree's.
