# Feature 463: a develop branch - a standard layout in place of the session-named clone

**Feature Branch**: none (main; in a session clone until this feature's migration, which replaces that clone with a worktree off
the main checkout)

**Created**: 2026-11-28

**Status**: Done 2026-12-06 - every task ticked or moved (step 11 to 476); its GM review box stays open, rows 463#0 and 463#1 (the shakedown's go, which 476 T01's queue line waits on) not yet answered; it was: Done 2026-12-06 - every task ticked or moved (step 11 to 476); its GM review box open, 463#0 and 463#1 unanswered; it was: Started 2026-11-28 (evening) by the GM's word - "since we're doing it now, we might as well just do all of it now, right?" - and built with feature 461's FR-012; its hold ("don't actually start on it until I tell you to") is lifted by those words

**Affects**: tooling

**Approved**: the GM, 2026-11-28, "So can you file a completely separate feature for it?"

## Why

The GM's words are `request.md`, whole, and for his decision on the three branches feature 461's `request.md`, its sections
"The GM, 2026-11-28 (evening): option 3, as three branches" and "his three branches confirmed". In short: a clone named after its session is "a weird
historical artifact of how we got here"; it dates from several sessions working at once (GM 2026-09-07, feature 197), and one coordinating session a container needs
none of it. He may point other people, or his day-job sessions, at this repository, and a standard, idiomatic layout serves them
where a one-off does not. He asked whether a `develop` branch - builders landing into it, it performing the second tier of landing
into `main` - is the more standard way to do what feature 461 does, and said then that it was a question, not a decision.

That evening he decided both halves. The process: three branches, feature 461's FR-012 ("let's go with option 3"). The layout
(`request.md`, "The GM, 2026-11-28 (evening): do all of it now - the layout with the three branches"): "whether we are now
even going to be working out of a clone of our main checkout, or if we are simply just going to be working out of our main
checkout, and that all of the work trees are created off of that. I assume that that is what we will be doing, just since
that sounds more standard"; and, told the layout was this feature's and not started,
"I think that having all of that happen as part of this build rather than later makes sense. I had asked for it as a separate
feature back when we weren't going to be doing any of this. But since we're doing it now, we might as well just do all of it now,
right?"

## What feature 461 carries, and what this feature builds

Feature 461 (FR-012, US7, its task T126) builds the process: `staging` and `develop`, the correctness tier between
them, the `develop` to `main` tier, the two base knobs and the tiers' knobs, the counts under both settings, and - by the GM's
words after that, the same evening (461's request file, "The GM, 2026-11-28 (evening): the staged branches pushed as backups
only when work is stuck, if at all") - a backup push of `staging` and `develop` to origin only when work has stood without
reaching `main`, if at all. That push is built (461 T145, `rust/gate/crates/land/src/land/backup.rs`), and `staging` and
`develop` are on origin today, at the commits its record `l7r-lane/backup-push.json` names (observed 2026-12-01, method: `git
ls-remote origin staging develop` against that record). This feature designs none of that.

This feature builds the layout those branches live in: where the repository is checked out, where each worktree hangs, what the
coordinating session's workspace is, and every guard, script and document that names the old layout (FR-002, FR-004), with the
move from the one to the other (FR-007, FR-008).

## The layout

The GM named two variants in his question: (a) a clone named `develop` on the `develop` branch; (b) no clone, worktrees off the
main checkout. He chose (b), in the words quoted under Why. The layout:

- No session-named clone, and no clone at all: `/diagram` is the one checkout, clean and on `main`. The host reads rendered maps
  from it, and it shows landed state.
- Every worktree is created off `/diagram`: the coordinating session's, each builder's, each tier's (feature 461's correctness
  tier and its `develop` to `main` tier).
- The coordinating session's workspace is one of those worktrees, of a fixed, standard name - no session name anywhere.
- A builder's worktree is on an ordinary task branch off the base 461's knob sets (`develop` under its staged setting), in place
  of a detached tree and a private done ref (`refs/l7r/done/<feature>-<task>`).
- The branch names a reader meets in the checkout and the documents are `main`, `develop` and `staging`, each doing what feature
  461's FR-012 says of it. On origin a reader sees `main`; `staging` and `develop` appear there only as the pushes 461 makes for safekeeping when
  work has stood (the GM, 2026-11-28 evening: "I don't think that we need to do anything silly like push them every time
  something lands on either one ... heck, I don't even know if we need to push them at all"). This feature requires nothing more
  of them on origin.

## User stories

### US1 - a reader from outside recognizes the layout (P1)

Someone who knows git but not this project opens the repository and its documents and finds a main checkout, worktrees off it,
the branches `main`, `develop` and `staging`, and task branches, each doing what its name says.

**Acceptance**: the documents that describe where work happens (`CLAUDE.md`, `docs/session-clones.md` or what replaces it) name no
session-named clone and no private ref as a stage of landing, and describe the main checkout, its worktrees and the three
branches by name; a session needs no particular name to work; no worktree of the build hangs off anything but `/diagram`.

### US2 - the layout is the GM's choice, made; feature 461's counts inform the knobs, not the layout (P1)

The GM chose the layout (variant (b)) and its time (now, with feature 461's build). Feature 461's US7 still counts, under the
staged setting and under `origin/main`: the time from a hand-in to `develop` and from `develop` to `main`, the tasks that waited
on a landing, the conflicts met at hand-in against those returned later, and what broke for building on work a later tier
refused. Those counts go to the GM and the process reviewer.

**Acceptance**: the layout is built without waiting on those counts; what the counts inform is feature 461's knobs - whether
each base stays at its staged setting or returns to `origin/main`, what each tier checks and how often it runs - and the layout
serves either setting of each (FR-006). The feature closes on no threshold.

### US3 - nothing that protects main, and nothing of a running session's work, is lost in the move (P1)

The layout changes under a session that is working: the coordinator's workspace moves from a clone to a worktree while the lane
has a log, the pool has trees, the build caches are warm and builders may have handed work in.

**Acceptance**, each holding before, during and after the migration:

- `main` moves only on a green run of the full gate over exactly what lands.
- No history is rewritten: every commit reachable from `main`, `develop`, `staging` or a builder's hand-in before a step is
  reachable after it; no rebase, squash, amend or force push is part of any step.
- A hand-in that conflicts or fails its own checks never reaches `develop`.
- The lane's log: every row written before the move is readable after it, at the place the tools then read, and the counts of
  feature 461's US7 run across the move without a gap or a double count.
- The pool's trees: a builder's tree with work in it - committed and not handed in, or uncommitted - is still there after the
  move with that work in it, or the move waits for it; no tree is removed while it holds work found nowhere else.
- The build caches keyed by a tree's name: a tree that had a warm cache before the move has one after it, or the cold rebuilds
  the move costs are counted and stated in the migration's record before the step that causes them lands.
- Hand-ins in flight: a hand-in made and not yet on `main` when its step begins reaches `main` or is returned to its builder as a
  repair by feature 461's rules; none is dropped, and none has to be made a second time because the workspace moved.

## Requirements

- **FR-001** Met, and kept as history: the process change and the base are built in feature 461 (FR-012, US7); this feature
  changed no guard, script or document of the layout before the GM said to begin it, which he did on 2026-11-28 (evening) in the
  words of the Status line. No hold remains.
- **FR-002** The layout is variant (b): `/diagram` is the clean checkout of `main` and there is no session clone; the
  coordinating session works in a worktree of a fixed, standard name created off `/diagram`; builders work in worktrees created
  off `/diagram`, on task branches off the base feature 461's knob sets; the tiers' worktrees are created off `/diagram` too.
- **FR-003** - withdrawn by the 2026-11-28 evening amendment (the process change is feature 461's FR-012).
- **FR-004** Every guard, script and document that names a session clone or forbids a branch is
  migrated, each guard's suite proving its new rule, and a guard and the layout it guards change in the same step. Its list, made
  at plan time, names the command that
  produced it. It is walked outward from the functions the layout passes through: `l7r_shared::builder_pool::hand_in_base`, the
  session clone's path resolver, `no_branch_hooks.rs`, `main_tree_hooks.rs`. Makefiles, shell scripts and registries that hold a
  name as a string are included, and no list is cut short by `| head`.
- **FR-005** `main`'s protections of US3 hold throughout, the migration included.
- **FR-006** In every layout, the migration included, the base builders branch from stays a recorded choice and a knob
  (`HAND_IN_BASE` today, or what replaces it), so that the process reviewer can review it, reconsider it, tweak it and measure it
  (the GM, 2026-11-28: "I would still want the process reviewer to be able to review and consider and maybe even tweak and
  measure").
- **FR-007** The migration loses nothing of a running session's work (US3): the lane's log, the pool's trees, the build caches
  keyed by a tree's name and the hand-ins in flight each come through as US3's acceptance says, and the plan names, for each of
  the four, where it lives before and after and the check that shows it came through.
- **FR-008** The order: the layout's migration goes last, after feature 461's three branches run (a hand-in has passed from
  `staging` through `develop` to `main` under FR-012); it is made in steps, each landing green on its own through the route to
  `main` then in force, the session able to work between any two of them.

## Success criteria

- **SC-001** (FR-001): no guard, script or document of the layout changed before the GM's word of 2026-11-28 (evening); met at
  this amendment, shown by the history of the files FR-004's list names.
- **SC-002** (FR-002, FR-004): a session with any name lands work through feature 461's branches to
  `main` end to end from a worktree off `/diagram`, no session clone exists, and no document names the old layout as current
  (US1).
- **SC-003** (FR-005): no landing reaches `main` without a green gate over it, before, during and after, and no step of the
  migration rewrites history (US3).
- **SC-004** (FR-006): the base can be changed with one knob and is recorded with why, under the new layout as under the old
  (US2).
- **SC-005** (FR-007): after the migration the lane's log holds every row it held before, each pool tree that held work still
  holds it, each hand-in in flight has reached `main` or gone back as a repair, and the caches are warm or their cold rebuilds
  are counted in the migration's record (US3).
- **SC-006** (FR-008): the first step of the migration lands after a hand-in has gone through all three of feature 461's
  branches, each step's landing is green by itself, and between any two steps a hand-in lands through the route to `main` then
  in force (US3).
- **SC-007** (FR-003): the withdrawn requirement stays withdrawn - this feature builds no process change; feature 461's
  FR-012 carries it.

## Order of work

1. Feature 461 builds the three branches (its FR-012, T126) in the layout as it stands, and they run: a hand-in passes from
   `staging` through `develop` to `main`.
2. This feature's plan: FR-004's list with its command, and FR-007's four places before and after.
3. The migration, last, in steps that each land green on their own (FR-008): each tree created off the main checkout, the
   coordinator's workspace moved, each guard with the layout it guards, the documents, and the session clone retired once nothing
   reads it.

## Decisions and labels

- Variant (b) is the GM's choice, not the session's proposal. It is READ from two passages of his, and the reading is stated so
  that a review can test it: "I assume that that is what we will be doing, just since that sounds more standard" (of working out
  of the main checkout with all the work trees created off it) is taken as his choice of (b) over (a), and "we might as well just
  do all of it now" as his word to build it. He framed the first as a check of his understanding; the session had answered that
  the layout was this feature's and not started, and he then said the second.
- Variant (a), a clone named `develop`, is not taken: his own words name working out of the main checkout as "more standard", and
  (a) keeps a clone.
- The coordinating session in a WORKTREE off `/diagram`, with `/diagram` itself kept clean on `main`, is the session's reading of
  his "working out of our main checkout, and that all of the work trees are created off of that": the checkout is the repository
  every tree hangs off, and the session edits in a tree, since the host reads rendered maps from `/diagram` and a landing must
  find it on `main`. Its ground in `request.md`: the session's answer to his question ("`/diagram` stays the clean `main` checkout ...
  one worktree ... is the coordinator's workspace") and his reply, "Okay, that sounds good". A reading in which the session edits
  in `/diagram` directly is not built. The worktree's name is the plan's
  to give: a CONVENTION, a knob.
- The migration going last (FR-008) is the session's ordering, a CONVENTION: his words set that it is built with this build, not
  where in it. The reason: the three branches are proven in the layout the tools know before the ground under them moves.
- What a held tier costs (work behind a red at either of 461's tiers) is the known price of this shape, the reason merge queues
  exist; it is counted by feature 461's US7, not here.
- (a) against (b) was never a matter for the counts; they inform feature 461's knobs (US2).

## Out of scope

- Several coordinating sessions at once in one container (the case the session-named clone was built for).
- Feature 461's own tasks, T120 and FR-012's among them, which 461 builds; this feature changes none of them.
- Whether and when `staging` and `develop` are pushed to origin: feature 461's backup push (built; both on origin today, as
  stated under What feature 461 carries), by the GM's words in 461's request file, "The GM, 2026-11-28 (evening): the staged
  branches pushed as backups only when work is stuck, if at all", quoted under The layout.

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
- 2026-11-28 (evening), the second amendment, after the GM's "we might as well just do all of it now": started; the layout is
  his variant (b), read from his "I assume that that is what we will be doing" (the reading labeled); FR-001's hold restated as
  met; US2, SC-001, SC-002, the order and the labels restated with nothing waiting on his word or on 461's counts; US3 extended
  to a running session's work through the migration (FR-007, SC-005) and the migration ordered last (FR-008, SC-006); `staging`
  and `develop` on origin left to 461's backup rule, by his later words. Owes its own review pass.
- 2026-11-28 (evening), the second amendment's round 1 (spec-fidelity): CHANGES REQUIRED, 2 items (the citation of 461's plan
  D16, not landed; SC-006 missing FR-008's last clause), applied.
- 2026-11-28 (evening), the started-now amendment's round 2: FAITHFUL.
- 2026-12-01: amended - the backup push of `staging` and `develop` restated to today's state (built, both on origin), in place
  of "owed by T126's plan, not landed"; the "last section" and "last blocks" pointers to the two request files restated as
  their headings, both files having grown since. Owes its own review pass.
- 2026-12-01, round 1 (spec-fidelity, the plan and this amendment; the amendment faithful): CHANGES REQUIRED, 9 items (the
  census's parent derivations put in units; handout priority put to the GM; rolling line keyed on preconditions; sizing relabeled,
  split put to him; research-pointer precondition dropped, 467 T28 cited; the restore named the same pause; D1's departure from
  his heard answer; pages clone's role to a worktree; step 11's test count dated), applied.
- 2026-12-01, round 2 (spec-fidelity, the plan): CHANGES REQUIRED, 1 item (research_pointers.rs in T4; U1 re-runs all four),
  applied.
- 2026-12-01, round 3 (spec-fidelity, the plan): CHANGES REQUIRED, 1 item (467 T28 paragraph made past tense), applied.
- 2026-12-01, round 4 (spec-fidelity, the plan and this amendment): FAITHFUL.
- 2026-12-01, round 1 (spec-fidelity, tasks.md): FAITHFUL.
- 2026-12-01: amended - SC-007 added for the withdrawn FR-003, in the form 377's SC-006 takes, so spec-lint is clean for
  T001's check. Owes its own review pass.
- 2026-12-01, the SC-007 amendment's round 1 (spec-fidelity, on fb57471edd): FAITHFUL.
- 2026-12-01, the tasks.md amendment's round 1 (step 3's and step 4's tasks, spec-fidelity, on dedbbe215b): CHANGES REQUIRED,
  4 items (T37 waits on Q1, T035; T38 withdrawn, T043 on L0; Q2's count made 152; the load figure's method marked), applied.
- 2026-12-01, the tasks.md amendment's round 2 (spec-fidelity, on 9890cfe093): CHANGES REQUIRED, 1 item (the sizing's 151 made 152),
  applied.
- 2026-12-01, the tasks.md amendment's round 3 (spec-fidelity, on 1348959585): FAITHFUL.
- 2026-12-01, the step 6 tasks amendment's round 1 (T115 to T121 answering T029, plan.md and tasks.md, spec-fidelity, on
  86ce855dc6): FAITHFUL.
- 2026-12-02, the plan.md Q1 amendment's round 1 (Q1 restated to T79, D8's diagram-research exception, T37's step-12 clause,
  spec-fidelity, on 6e0c2150af): FAITHFUL.
- 2026-12-05, the steps 12 and 13 reorder amendment's round 1 (plan.md, tasks.md and migration.md, spec-fidelity, on
  1d0138d7e3): CHANGES REQUIRED, 3 items (kept list: live readers only; park.rs restore message, T188; migration.md T37 hold
  restated), applied.
- 2026-12-05, the steps 12 and 13 reorder amendment's round 2 (spec-fidelity, on ab5711eed8): FAITHFUL.
