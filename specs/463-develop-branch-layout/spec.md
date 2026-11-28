# Feature 463: a develop branch - a standard layout in place of the session-named clone

**Feature Branch**: none (main, in a session clone) - what this feature proposes to change

**Created**: 2026-11-28

**Status**: Not started - filed at the GM's request, held until he says to begin ("don't actually start on it until I tell you to")

**Affects**: tooling

**Approved**: the GM, 2026-11-28, "So can you file a completely separate feature for it?"

## Why

The GM's words are `request.md`, whole, and for his later decision the last blocks of feature 461's `request.md`. In short: a clone named after its session is "a weird historical artifact of how we got
here"; it dates from several sessions working at once (GM 2026-09-07, feature 197), and one coordinating session a container needs
none of it. He may point other people, or his day-job sessions, at this repository, and a standard, idiomatic layout serves them
where a one-off does not. He asked whether a `develop` branch - builders landing into it, it performing the second tier of landing
into `main` - is the more standard way to do what feature 461 does, and said it was a question, not a decision.

## What feature 461 now carries (2026-11-28, evening)

The process change and the builders' base are feature 461's FR-012 (the GM, 2026-11-28 evening: "let's go with option 3 ... a
staging branch, a develop branch, and a main branch"): builders merge into `staging` and branch from `develop`. US2's base
comparison is 461 US7's counts. This feature keeps US1, the layout's names and documents, and the GM's choice between his two
layouts.

## What it proposes

The GM named two variants: (a) a clone named `develop` on the `develop` branch; (b) no clone, worktrees off the main checkout, a
`develop` branch as the second tier. The proposal below is (b)'s form, for the layout alone - the branches and what moves between
them are feature 461's FR-012:

- `/diagram` stays the clean checkout of `main`: the host reads rendered maps from it, and it shows landed state.
- One worktree with a fixed, standard name is the coordinating session's workspace - no clone, no session name.
- A builder's worktree is on an ordinary task branch off the base 461's knob sets (`develop` under its staged setting), in place
  of a detached tree and a private done ref (`refs/l7r/done/<feature>-<task>`).
- The branches an outside reader meets are `main`, `develop` and `staging`, each doing what feature 461's FR-012 says of it.

## User stories

### US1 - a reader from outside recognizes the layout (P1)

Someone who knows git but not this project opens the repository and finds `main`, `develop`, `staging`, task branches and
worktrees, each doing what its name says.

**Acceptance**: the documents that describe where work happens (`CLAUDE.md`, `docs/session-clones.md` or what replaces it) name no
session-named clone and no private ref as a stage of landing; a session needs no particular name to work.

### US2 - the process change and the builders' base are measured in feature 461, and the GM chooses the layout (P1)

Feature 461's US7 builds the three branches and counts, under the staged base and under `origin/main`: the time from a hand-in to
`develop` and from `develop` to `main`, the tasks that waited on a landing, the conflicts met at hand-in against those returned
later, and what broke for building on work a later tier refused. Those counts go to the GM and the process reviewer.

**Acceptance**: this feature's own choice - whether the session-named clone gives way to a standard layout (US1), and which of
the GM's two variants - is weighed on his stated aim, a standard and idiomatic layout, with 461's counts before him; the GM
decides. The feature neither migrates nor closes on a threshold.

### US3 - nothing that protects main is lost (P1)

**Acceptance**: `main` still moves only on a green full gate over exactly what lands; no history is rewritten; a hand-in that
conflicts or fails its own checks never reaches `develop`.

## Requirements

- **FR-001** Carried by feature 461 (FR-012, US7): the process change and the base are built there, now, with their counts under
  both bases; this feature changes no guard, script or document of the layout before the GM says to begin it.
- **FR-002** If the GM takes the layout: the coordinating session works in a worktree of a fixed, standard name; builders in
  worktrees on task branches off the base feature 461's knob sets; `/diagram` remains the checkout of `main`.
- **FR-003** - withdrawn by the 2026-11-28 evening amendment (the process change is feature 461's FR-012).
- **FR-004** If the GM takes the layout: every guard, script and document that names a session clone or forbids a branch is
  migrated together, each guard's suite proving its new rule. Its list, made at plan time, names the command that
  produced it. It is walked outward from the functions the layout passes through: `l7r_shared::builder_pool::hand_in_base`, the
  session clone's path resolver, `no_branch_hooks.rs`, `main_tree_hooks.rs`. Makefiles, shell scripts and registries that hold a
  name as a string are included, and no list is cut short by `| head`.
- **FR-005** `main`'s protections of US3 hold throughout, the migration included.
- **FR-006** In every layout, the migration included, the base builders branch from stays a recorded choice and a knob
  (`HAND_IN_BASE` today, or what replaces it), so that the process reviewer can review it, reconsider it, tweak it and measure it
  (the GM, 2026-11-28: "I would still want the process reviewer to be able to review and consider and maybe even tweak and
  measure").

## Success criteria

- **SC-001** (FR-001): no guard, script or document of the layout has changed before the GM's word, and the session's
  recommendation on the layout has gone to him with feature 461's counts (US2).
- **SC-002** (FR-002, FR-004): if the GM takes the layout, a session with any name lands work through feature 461's branches to
  `main` end to end, and no document names the old layout as current (US1).
- **SC-003** (FR-005): no landing reaches `main` without a green gate over it, before, during and after (US3).
- **SC-004** (FR-006): the base can be changed with one knob and is recorded with why (US2).

## Order of work

1. Not before the GM says to begin, and not while feature 461's lane is being repaired.
2. Feature 461 builds the process change and the base (its FR-012); this feature waits on its counts and on the GM's word.
3. The migration of the layout the GM takes (FR-002, FR-004), only once he has taken it.

## Decisions and labels

- The layout above is the session's proposal in answer to his question: a GUESS at the better shape until the GM chooses, with
  feature 461's US7 counts before him.
- (a) against (b) is not measured by US2. The choice is the GM's, with the session's recommendation and why.
- What a held tier costs (work behind a red at either of 461's tiers) is the known price of this shape, the reason merge queues
  exist; it is counted by feature 461's US7, not here.

## Out of scope

- Several coordinating sessions at once in one container (the case the session-named clone was built for).
- Feature 461's own tasks, T120 and FR-012's among them, which 461 builds; this feature changes none of them.

## Review history

- 2026-11-28: filed at the GM's request.
- 2026-11-28, round 1 (spec-fidelity, MODE 2): CHANGES REQUIRED, 7 items - the trial untied from 461 T120; the taking of the
  layout left to the GM, the process change alone judged by the measures; the builders' base decided on its own counts; FR-006
  and SC-004 (the base a knob the process reviewer can reach); his first variant named; FR-001's trial under the guards' escapes
  or in a scratch clone; FR-004's list walked from the functions the layout passes through.
- 2026-11-28, round 2 (spec-fidelity-verify, MODE 3): CHANGES REQUIRED, 3 items - three passages that still had the trial or the
  measures choose (Order of work 3, US2's heading, the first label) restated to the GM choosing.
- 2026-11-28, round 3 (spec-fidelity-verify, MODE 3): FAITHFUL.
- 2026-11-28 (evening): amended after the GM's "let's go with option 3" - the process change and the base carried by 461's
  FR-012; this feature keeps the names, the documents and the layout choice. Owes its own review pass.
- 2026-11-28 (evening), the amendment's round 1 (spec-fidelity-verify): CHANGES REQUIRED, 6 items - FR-003 withdrawn; FR-004,
  SC-002 and two labels restated to what 461 carries; the title and US1 naming three branches.
- 2026-11-28 (evening), the amendment's round 2: FAITHFUL.
