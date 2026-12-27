# The root CLAUDE.md, round 1 (T09, 2026-12-22)

**Verdict: 5 findings; not clean.** Two are statements the tree does not bear out (2, 3), three are things a new session needs and is not
told (1, 4, 5). Read: `CLAUDE.md` at staging's `fb20ab2ac6`, 136 lines, every statement. The reader wrote none of it and did not open
`sweep/`, the writer's commit body or its hand-in; the commit's subject line was seen in `git log`.

## Findings

1. **The coordinating session is not told that it hands its work to builders.** (Missing.)
   - The sentences: "a tweak is done directly"; "fix a defect in the code at hand"; "`make quick` while iterating, `make done` once at the
     end"; "the coordinating session works in `coordinator`".
   - Opened: `docs/process/COORDINATOR_ONLY_ORCHESTRATES/CLAUDE.md` and `rust/guard/session/src/guards/coordinator_hooks.rs`. In the
     `coordinator` tree the main session is refused a write under `rust/` or `scripts/`, of a `spec.md` or a `plan.md`, and of any other
     file but the few it keeps (`tasks.md`, `request.md`, `queue.txt`, the reviewer notes, the ledger). A small Edit of a `.md` passes.
     Neither the root file nor `scripts/container/append-system-prompt.md` says so: a search for "orchestrat" finds no line in either.
   - What it costs: a session asked for a one-line engine fix reads that it may do it, and is refused at the edit.
   - Put right by: one line under "Development workflow": the coordinating session talks to the GM and hands work out; a code change, a
     spec or a plan goes to a builder or a spec agent, a small wording edit of a document is its own
     (`docs/process/COORDINATOR_ONLY_ORCHESTRATES/`). "A tweak is done directly" then says whose hand does it.
   - **T13**, applied: a line under "Development workflow"; "a tweak is done directly" is now "a tweak needs no feature", which says nothing
     of whose hand.

2. **"Every guard has a message naming the compliant command, and an escape stating a reason of two words or more": not every guard has
   an escape.** (Untrue.)
   - Opened, each saying in its head comment that it has none, or none for some of its refusals:
     `rust/guard/tree_rules/src/guards/wakeup_hooks.rs`, `claims_file_hooks.rs` and `repo_safety_hooks.rs` (a force push, a history
     rewrite: "The first two have no escape"), `rust/guard/session/src/guards/agent_model_hooks.rs`, and
     `rust/guard/run_state/src/guards/blocked_fetch_hooks.rs` and `engine_freeze_hooks.rs`.
   - What it costs: a refused session looks for an escape that is not there.
   - Put right by: "and, where it allows one, an escape stating a reason ...; some have none by design".
   - **T13**, applied, in the words given.

3. **"Every worktree hangs off it at `/diagram/.worktrees/<role>`": a scratch worktree for a measurement does not.** (Untrue.)
   - Opened: `rust/guard/run_state/src/guards/builder_pool_hooks.rs`, whose refusal says "A scratch worktree for a measurement goes
     outside both, under /tmp"; `docs/process/feature-work/part-4.md`, which takes a baseline with `git worktree add --detach /tmp/base HEAD`.
   - What it costs: a session that follows the sentence makes its baseline tree under `.worktrees/` and is refused.
   - Put right by: "Every working tree hangs off it ...; a scratch one, for a baseline or a measurement, goes under `/tmp`." This answers
     part of finding 4 too.
   - **T13**, applied: a scratch tree goes under `/tmp`.

4. **Four documents send their reader to this file for a rule it does not hold.** (Missing here, or stale there.) The sweep is not shown
   to have broken any: the phrases quoted below were searched for in the file before it (`6f96a39153^`), and that lacks them too.
   - `l7r/diagram/CLAUDE.md`, line 6: "the regression baseline in a detached worktree" is the root file's; so says
     `docs/guidance/engine/pool.md`, line 117. The root file says "No known regressions" and nothing of a baseline.
   - `research/CLAUDE.md`, line 6: the root's "Research" section holds "archive first, bundles, the write cap, `make lines`/`append`, the
     download list" and "is not repeated". The root section holds none of the five.
   - `docs/process/approach-checklist.md`, line 25, quotes "Room before packing": 0 hits.
   - `docs/guidance/engine/gate.md`, line 206, quotes "record a decision to ACCEPT a limitation": 0 hits.
   - Put right by: the baseline said here in a clause (finding 3's); the other three aimed at the document that holds the rule, for
     research `docs/guidance/research/research-doctrine.md`.
   - **T13**, applied, all four. The baseline is said in the root file with its command, so `l7r/diagram/CLAUDE.md` and `pool.md` now point
     at a rule that is there. `approach-checklist.md` names `research-doctrine/part-4.md`, and `gate.md` names `research-doctrine.md`.
     `research/CLAUDE.md` no longer had the sentence when this task began: a search for "archive first, bundles" finds nothing.

5. **The switch that leaves the map code out of the checks is not named.** (Missing.)
   - The sentence: "The research and claims switches (`make switches`, `docs/process/switches.md`) change what binds." No other switch is
     named as doing so.
   - Run: `make switches`. `map-work` stands at `off` since 2026-12-17: the process checks leave out `rust/mode_a` and `rust/phases`, and
     `make quick` skips its building-programs check. A search for "map-work" finds nothing in the root file, `l7r/diagram/CLAUDE.md`,
     `pool/CLAUDE.md`, any `CLAUDE.md` directly under a folder of `rust/`, or `docs/guidance/engine/loop.md`.
   - What it costs: a session that changes the engine can take a green `make done` as saying its change works. The switch's own text says
     each skip names `map-work`, so a careful reader of the output would see it.
   - Put right by: a clause in "Verification and iteration": a green check covers the map code only where `make switches` shows `map-work`
     at `on`.
   - **T13**, applied: a line under "Verification and iteration".

## Three likely changes, tried

- **A guard's message changed**: "Folders" names `rust/guard/`, whose own file names the parts. Reached at once, but the main session may
  not make the edit (finding 1).
- **An engine stage changed**: the table sends to `l7r/diagram/CLAUDE.md`, which sends back here for the baseline (finding 4) and is silent
  on `map-work` (finding 5).
- **A research page written**: the table sends to `research/CLAUDE.md`, whose table names the file for each job; its pointer back here
  finds none of what it lists (finding 4).

## What was opened and stands

- **Paths**: each path the file names was listed and is there, but `development-secrets.ini`, absent from this tree because git ignores it,
  as the file says. The private archive's address was not opened.
- **Commands**: each make target named is in the Makefile. Run: `canon`, `guards`, `guard-log`, `open-features`, `tunables`,
  `research-backlog`, `switches`, `tiers`. The rest were looked up and not run: they write, or run a gate.
- **Folders**: the 12 tracked top-level folders are all in "Folders", and nothing listed there is missing; so are `rust/`'s seven.
- **Loading by itself**: `pool/CLAUDE.md` and `tests/CLAUDE.md` import `l7r/diagram/CLAUDE.md`.
- **`make canon`** searches the two `setting/` folders (`CANON_ROOTS`, `rust/gate/crates/record/src/record.rs`).
- **House style**: the hook corrects dashes and spellings and stops at quotations (`docs/process/HOUSE_STYLE_CORRECTED/CLAUDE.md`); the
  caste rule stands in `l7r-style.md` as said; the kanji triangle stands under "Labeling rule" in `docs/guidance/maps/usage/part-1.md`.
- **Workflow**: the route and its order, the GM's approval and the overflow exception, the brief's three jobs, the one door to the GM, the
  agents' models and the wave of 4, each found in a document or guard that holds it.
- **Worktrees**: `/diagram` is on `main` with a clean `git status`; the stop-work route by `hand-in-base` is as
  `docs/process/worktrees/part-2.md` has it. No check that reads a commit for a secret was found: a search of `rust/`, `scripts/` and
  `.claude/` for three usual token shapes gave nothing.
- **`rust/parked/`**: its own file says the same of the GM's word.
- **Not tested further than reading**: the general rules of conduct (decide first, run unattended, check what was made), which state what to
  do and not what the tree holds.

## The rest of the brief

- **Sentences to cut**: none found. **A manual, or a repeat**: none; the rules said here are short and name their full text.
- **A top-level folder needing a file**: none; `.claude/`, `.tooling/`, `specs/` and `legacy-hand-authored-pool/` have none, and "Folders"
  says enough of each.
- **"Mode A" or "Mode B"**: none; `mode_a/` is a folder's name in code.
- **Lines a tool reads**: the `container-mounts` line stands unchanged, and the file held no `PROCESS:` comment to lose. The headings
  "Worktrees" and "Research" stand. The sweep dropped the words "Session clones"; no guard's message was found that still says them.
