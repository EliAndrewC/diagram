# Feature 463: a develop branch - the standard two-tier layout in place of the session-named clone

**Feature Branch**: none (main, in a session clone) - what this feature proposes to change

**Created**: 2026-11-28

**Status**: Not started - filed at the GM's request, held until he says to begin ("don't actually start on it until I tell you to")

**Affects**: tooling

**Approved**: the GM, 2026-11-28, "So can you file a completely separate feature for it?"

## Why

The GM's words are `request.md`, whole. In short: a clone named after its session is "a weird historical artifact of how we got
here"; it dates from several sessions working at once (GM 2026-09-07, feature 197), and one coordinating session a container needs
none of it. He may point other people, or his day-job sessions, at this repository, and a standard, idiomatic layout serves them
where a one-off does not. He asked whether a `develop` branch - builders landing into it, it performing the second tier of landing
into `main` - is the more standard way to do what feature 461 does, and said it was a question, not a decision.

## What it proposes

One layout, to be MEASURED before it is built (see "Order of work"):

- `/diagram` stays the clean checkout of `main`: the host reads rendered maps from it, and it shows landed state.
- One worktree named `develop`, on the branch `develop`, is the coordinating session's workspace - no clone, no session name.
- A builder's worktree comes off `develop`, on an ordinary task branch, in place of a detached tree and a private done ref
  (`refs/l7r/done/<feature>-<task>`).
- A builder hands in by merging into `develop` after its own crate checks (the first tier), and meets a conflict there, while it
  still holds the context.
- The full gate (the second tier) checks the tip of `develop`; green, `main` fast-forwards to it; red, the tip is fixed forward by
  one fix-up and gated again - the GM's "6 tasks landed, so let's fix all the coverage issues all at once" (461's request,
  2026-11-28).

## User stories

### US1 - a reader from outside recognizes the layout (P1)

Someone who knows git but not this project opens the repository and finds `main`, `develop`, task branches and worktrees, each
doing what its name says.

**Acceptance**: the documents that describe where work happens (`CLAUDE.md`, `docs/session-clones.md` or what replaces it) name no
session-named clone and no private ref as a stage of landing; a session needs no particular name to work.

### US2 - the layout is chosen by measurement, not by taste (P1)

Before any guard or script moves, the `develop` layout is run beside feature 461's lane as it stands once its fixes of 2026-11-28
are in, over the same hand-ins.

**Acceptance**: the comparison states the BASE builders branch from as its first variable - `origin/main` (feature 461's phase 2,
its knob `HAND_IN_BASE`, chosen because "a hand-in would build on work the lane may yet eject", 461 plan D3) against the staging
branch - and counts on the one side the tasks that waited on a landing before they could be briefed and the conflicts met only at
the lane, on the other the work broken by a staged change that later failed the full gate (the GM, 2026-11-28: "What exactly are
our builder work trees branching off of? ... that affects how much it even matters that the landing takes a while to land on
main"). Beside it, a recorded comparison of four measures - changes reaching `main` an hour; the time from a red gate to `main` moving
again; conflicts met by a builder at hand-in against those the lane returns as repairs; tokens a landed change - each given with
how much was going on. `develop` is taken where it does at least as well on throughput and tokens and clearly better on recovery
and conflicts, without a stuck tip holding work longer than the lane's ejections do; otherwise the layout stays and this feature
closes with the comparison as its result.

### US3 - nothing that protects main is lost (P1)

**Acceptance**: `main` still moves only on a green full gate over exactly what lands; no history is rewritten; a hand-in that
conflicts or fails its own checks never reaches `develop`.

## Requirements

- **FR-001** The comparison of US2 is made and recorded before any change to a guard, a script or a document of the layout.
- **FR-002** If taken: the coordinating session works in a `develop` worktree on a `develop` branch; builders in worktrees on task
  branches off it; `/diagram` remains the checkout of `main`.
- **FR-003** If taken: a hand-in merges into `develop` after the builder's first-tier checks; the second tier gates the tip of
  `develop` and fast-forwards `main` on green; a red tip is fixed forward, never left.
- **FR-004** If taken: every guard, script and document that names a session clone, forbids a branch or bases a hand-in on
  `origin/main` is migrated together, each guard's suite proving its new rule.
- **FR-005** `main`'s protections of US3 hold throughout, the migration included.

## Success criteria

- **SC-001** (FR-001): the comparison exists, with its four measures and the load beside each (US2).
- **SC-002** (FR-002, FR-003, FR-004): if taken, a session with any name lands work through `develop` to `main` end to end, and no
  document names the old layout as current (US1).
- **SC-003** (FR-005): no landing reaches `main` without a green gate over it, before, during and after (US3).

## Order of work

1. Not before the GM says to begin, and not while feature 461's lane is being repaired.
2. The trial of US2, against the fixed lane, before 461 T120 (the batch fix-up) is built: where `develop` is taken, T120 becomes
   "fix forward on `develop`".
3. The migration, only if the trial takes it.

## Decisions and labels

- The layout above is the session's proposal in answer to his question: a GUESS at the better shape until US2 measures it.
- What "a stuck tip" costs (a bad change on `develop` holding what is behind it) is the known price of this shape, the reason merge
  queues exist; UNMEASURED here until the trial.

## Out of scope

- Several coordinating sessions at once in one container (the case the session-named clone was built for).
- Feature 461's own tasks, which finish as they stand unless the trial changes T120.

## Review history

- 2026-11-28: filed at the GM's request; not yet reviewed (a spec is reviewed before implementation begins, and none has).
