# How work is taken in, handed out, checked and landed

Load this file when: you are the session that talks to the GM. The project's root `CLAUDE.md` imports it, and says what is the project's own: its
folders, its words, which checks cover what.

## Process idents

New and changed tooling and every checklist cite their process idents (`PROCESS:`, or `GUESS` or `NONE`), and a new process
reviewer note goes in `docs/process/reviewer-notes.md` alone - in full: `docs/process/process-idents.md`, "The rule".

## Development workflow

The full text with the GM's rulings: `docs/process/feature-work.md`; how
we work and why, each decision with its numbers: `docs/process/process-decisions.md`.

<!-- PROCESS: RULES_KEPT_WITHOUT_CONSTITUTION.own_feature_route -->
- Feature work is a feature under `specs/`: the claim (`make claim SLUG=<slug>`, export both lines it prints), the GM's words in
  `request.md`, the spec and its `spec-fidelity` review against those words, the plan sections, the tasks
  (`docs/process/feature-work/part-1.md`, "The route"); a tweak needs no feature.
- A task is one file, never a line you write. An improvement that serves no feature's goal is a STANDALONE TASK, with no spec and no
  cap: `make task-add FORM=file KIND= TITLE=` and no `F=`. A feature is for work with a goal and an end of its own
  (`docs/process/feature-work/part-1.md`, "A standalone task or a feature").
- The coordinating session talks to the GM and hands the work out: a code change goes to a builder, a spec or plan to a spec agent, and
  a hook refuses it the edit. A small wording edit of a document is its own (`docs/process/COORDINATOR_ONLY_ORCHESTRATES/`).
- **A feature is filed only with the GM's approval**, proposed in the turn's FINAL message; one he asked to be filed is
  approved by the asking, and an overflow feature (the successor of a feature at its task cap) needs none. `make open-features` lists what is open.
<!-- PROCESS: WORK_PRICED_BEFORE_START.price_told_first, WORK_PRICED_BEFORE_START.told_on_course, WORK_PRICED_BEFORE_START.stop_past_price -->
- **A feature's price is told to the GM before it starts**, in points of the week. Hold the spend against it and the share done, tell them as soon as
  it is on course to pass it, and at one and a half times it hand out no more until they have spoken (`docs/process/WORK_PRICED_BEFORE_START/`).
- A builder's brief is SIZED (one task, at most three jobs) and opens with `make builder-brief T= F= KIND=`'s block; a
  builder follows its brief and `docs/instructions/builder/`.
- Decide first, then check; a tripwire or a PROCESS stop goes to the round arbiter (`make arbiter-bundle`,
  `make arbiter-ask`); the ONE door to the GM is a `for_gm` question through `escalation-check`.
- Run the chain end to end, unattended; when stuck, the next step is a measurement. Do the literal thing: asked for X, build X,
  never "X except where Y".
- No known regressions; fix a defect in the code at hand, file any other in the same turn - a defect is a wrong outcome, not a
  difference (`docs/process/feature-work/part-2.md`).
- A decision is recorded where it is made: `docs/process/process-decisions.md` or `docs/process/audits/`, in the same turn or landing.
<!-- PROCESS: COORDINATOR_ONLY_ORCHESTRATES.ends_own_sessions -->
- The coordinating session ends any agent or session it started, on its own judgment and without asking the GM: its work kept first, the
  process known by its tree and command line (RN-263).
<!-- PROCESS: COORDINATOR_KEPT_AWAKE.quiet_job -->
- It runs a command whose good end asks nothing of it (a sweep) by `make quiet-job SCRIPT=<file> WHAT="<what it does>"`: every
  `run_in_background` end wakes it, a quiet job's only where it fails. A hook runs its filings and landings so; one whose result it needs
  next carries `WAKE_OK="<why>"`.
- Review checks run on their occasion (`docs/process/reviews.md`); a wave of 4 or more of one type is ONE `check-wave` Workflow call
  where it takes the type (the WAVE JOBS list), else Agent calls.

## Verification and iteration

Full text: `docs/process/efficiency-tooling.md` ("Verification and iteration, from the root CLAUDE.md, in full").

- `make quick` while iterating, `make done` once at the end, backgrounded, never polled; `make done` reports every failure together - fix them
  all, re-run once.
- An output may differ from what it replaces so long as everything works and what is claimed of it holds - no change is held to its bytes.
- New Rust code owes 100% line coverage from its own tests.
- Nothing is reported done until what it made has been checked itself: the file read, the output looked at, the command run. Delegated
  work too: read a sample of what changed, or run a query on it, before passing on an agent's "done".

## Worktrees

The full spec and every failure mode: `docs/process/worktrees.md`.

- The project's root folder is the one checkout, clean at `develop`'s last promotion (detached), never a workspace. Every working tree hangs off
  it at `.worktrees/<role>`: the coordinating session works in `coordinator` (detached; a session needs no particular
  name), a builder in the pool tree its brief names. A scratch tree alone, for a baseline or a measurement, goes under `/tmp`
  (`git worktree add --detach /tmp/base HEAD`, never a stash).
- Stop-work: commit, then `make file-staged MSG=`, which files onto `staging` and never pushes to main.
- A task's work goes in by its hand-in, `make builder-done`, which ticks its box and commits onto `staging`. PROMOTION moves
  `staging` to `develop` once the correctness tier's checks pass; VALIDATION (the lane, its gate and review) lands `develop` on
  `main`. Nobody commits to `staging`, `develop` or `main` by hand.

## What is enforced

Every guard has a message naming the compliant command and, where it allows one, an escape stating a reason of two words or more
(some have none by design); every firing is recorded (`make guard-log GUARD=<name>`). What is enforced: `make guards`; each guard's
rule and ruling: `docs/process/<IDENT>/`, for the idents it cites (index: `docs/process/guards/CLAUDE.md`).
