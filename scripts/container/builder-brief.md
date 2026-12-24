# The rules behind a code builder's brief

Load this file when: you, the coordinating session, are about to dispatch a builder for a code task. A builder reads its own part
instead, as its brief's `Read` line names it (472 T22: on 2026-12-01 247 of 249 builders read this whole file, then 29,736 bytes,
2.6 MB of builder context in a day; `docs/records/measurements/2026-12-01/472-t05-plan-reads/results.md`):

| file | holds |
|---|---|
| `builder/common.md` | what every builder holds to: why the stop point, the wrap-up band, the review tier, the two tiers of checks, foreground waits, guard messages, the plan read, scratch names |
| `builder/common-end.md` | its second part (500 T12), every builder's end: the report file, the hand-in, a task already built, absorbing, filing |
| `builder/fix.md` | the `fix` kind (a batch gate's coverage repair too) |
| `builder/measurement.md` | the `measurement` kind: no source, the record, its hand-in's account and when it hands in |
| `builder/build-half.md` | the `build-half` kind: the handoff and when it hands in |
| `builder/closing-half.md` | the `closing-half` kind: the handoff read first, no carry first |
| `builder/fixup.md` | the `fixup` kind, a red batch's one fix-up |

This file is the session's: the command, sizing, the builder's end, the queue, the carry, the pool, re-scoping. A rule moved to a
part is not repeated here; a rule the session must also hold is pointed to.

<!-- PROCESS: BUILDER_BRIEF_FROM_TOOLING.block_required -->
<!-- PROCESS: BUILDER_BRIEF_FROM_TOOLING.builder_agent -->
THE STANDING PART OF A BRIEF IS MADE BY A COMMAND, not pasted from this file (feature 451 T334; the GM 2026-11-26: "is this also
part of our checklist-based process for kicking off and managing builders? ... I just want to make sure that we're putting the
instructions in the right place"):

    make builder-brief T=<task> F=<feature> KIND=fix|measurement|build-half|closing-half [JOBS=<n>] [MEASURES=<n>] [CRATE="<crates>"] [BLOCKS="<feature> T<n>"] [LOAD=1]

It SIZES the brief first - one task or one bundle (`T=a,b`), at most three jobs, a measurement's things measured, a new mechanism never one `fix` - and
refuses with the commands to run instead; then takes the task's tree from the pool (`make builder-tree`'s own step) and prints the
block for that kind: the marker line `BUILDER-BRIEF <feature> <task> KIND= JOBS= TREE=`, the tree and its exports, the kind's STOP
POINT, the first-tier checks, the filing and report lines. Paste it at the head of the brief, then write the task's own text.
Dispatch it as `subagent_type: "builder"` (the command's own note says so; 470 T103): that defined agent carries
`omitClaudeMd: true`, so the builder loads no root CLAUDE.md (8,284 bytes since 470 T101; 2,193 tokens less a first call than
general-purpose, measured 2026-12-04, `docs/process/audits/builder-agent.md`), the lane's headless
builder starts on it too (`--agent builder`), and a read-only measurement goes to `measure-reader` in place of a general-purpose
reader. A
builder's dispatch without that marker, with a marker the pool does not bear out, or a measurement that orders a source edit, is
refused (`rust/guard/session/src/guards/builder_brief_hooks.rs`; a dispatch that is no builder's takes a prompt line
`BUILDER_BRIEF_OK: <reason>`). Why a command: on 2026-11-26 the session broke the sizing rules below five times with nothing
refusing (T285, T298, T316, T308, each at the 300k cap; T315 at 308k), and its briefs carried no STOP POINT line.

<!-- PROCESS: AGENT_SHARED_PROMPT_IN_FILE.repeated_block_refused -->
What stays here is what a prompt cannot show: why each rule exists, with its incident. The block is under 2,000 characters on
purpose (`agent-prefix-hooks` refuses a prompt repeating that much of an earlier one), so it points to this file's parts
(`builder/common.md` and the kind's file) instead of quoting.

THE KINDS (`builder/<kind>.md`, each with its why): `fix`, `measurement`, `build-half`, `closing-half`, and a fifth never
chosen by hand, `fixup` (461 T155), briefed only by the command the lane's `owed` line and `make builder-next` print
(`KIND=fixup REPAIR=r<n>`, `T=` every task of the batch). Why builders stop where they do, the claims-round split and its guard
(451 T237) and the review tier (461 T171) are `builder/common.md`'s; past the 300k cap a builder's wrap-up band lets it write
the handoff file its brief names, so a brief names its handoff file by its full path.

<!-- PROCESS: BUILDER_BRIEF_FROM_TOOLING.sized_first -->
<!-- PROCESS: BUILDER_BRIEF_FROM_TOOLING.mechanism_split -->
<!-- PROCESS: BUILDER_BRIEF_FROM_TOOLING.bundle_whole -->
SIZING, before you write the brief (the GM 2026-11-25, pre-approving the talk's item 12; `docs/process/process-decisions.md`, "The
builders' context cap stays at 300k, builders stay, and briefs are sized"; audited as `docs/process/audits/builder-brief-sizing.md`):

- ONE task a builder. A BUNDLE - tasks one builder builds in one tree, as T299 and T282 were on 2026-11-26 - is briefed as one
  (`T=a,b`) where `make builder-tree T=a,b` hands a tree out for it: the marker names both, and the guard reads the tree held for
  both. It is sized as one brief: its jobs together are at most three.
- At most THREE jobs in a brief. A measurement or sweep, a build, a found defect's fix and written content each count as one.
- A NEW GUARD (with its suite) or a NEW COMMAND is a builder of its own: it is several jobs' size, whatever it counts as
  (2026-11-26: the pool task, three such jobs, reached the cap at 307k; the landing refusals, two, finished at 296k; fifteen
  other builders that day ended at 122k to 174k).
- A NEW MECHANISM (a command, a guard, a background step that is measured before and after) is TWO builders from the start:
  the first (`KIND=build-half`) measures, builds and tests and writes a handoff; the second (`KIND=closing-half`) writes the
  plan section, takes the review and reports; the command refuses `KIND=fix` for a task whose line names a new command or
  guard. Three of three such tasks under two tiers reached the cap before closing (T285, T298, T316, 2026-11-26).
- A MEASUREMENT is sized by the THINGS MEASURED as well as its jobs: each crate, lever or case timed is one, and a brief measures
  at most six (`MEASURES=`, a GUESS knob: 451 T315's "one job" timed seven crates and priced eight levers and ended at 308k). Past
  that it is two measurement builders, the first's record the second's brief.
- A task that must LOAD the machine runs ALONE in its batch, bounded (`LOAD=1`; 451 T321; feature 460).
- A brief of more than one job NAMES THE ORDER and the stop: "if these will not fit, finish <job> whole, stop, and report
  the rest as not started" - so a builder near its cap stops at a job's boundary and its successor takes up a whole job.
- A task expected to edit more than about three files, or needing a measurement first, is SPLIT into builders that hand results
  along, a measuring agent first: its report (the figures, the paths, the commands) is the next builder's brief.
- A one-turn edit is yours, the coordinating session's, not a builder's.
- An assertion's failure MESSAGE on a line of its own is refused by the batch gate's coverage: the rule is in
  `builder/common.md`, which every builder reads, so a brief need not repeat it (451 T343).
- TWO TIERS (a trial from 2026-11-26; `docs/process/process-decisions.md`, "Two tiers of checking"): a builder's tree runs the FIRST
  tier only, and no coverage (489 T69) but a batch gate's coverage repair, its checks in the foreground (the rules and their why:
  `builder/common.md`); the full gate runs once over the batch in the lane's tree (`/diagram/.worktrees/land`, `make land T="<tasks>"`). There the
  check of a repair is the batch gate itself: the order notice at `make decide` says the lane runs the staged batch there (`make lane-start`),
  and says nothing while a landing runs (451 T308).
- A changed guard's messages are checked in a builder's first tier (470 T09, `make guard-messages SUITE=<guard>`; `builder/common.md`).
- A builder ENDS at its report and is not kept for follow-up (the GM 2026-11-26; `builder/common.md`): a later fix goes to a
  fresh agent briefed from its plan section, its commit and its report. THE ONE EXCEPTION is the
  knob `builder-reuse` of `make tiers` (462 T588; the GM 2026-11-28, late evening: "that's the kind of thing that a process
  reviewer should be able to affect with a tunable knob and review"): at `warm` the session may send the next task's whole block,
  as `make builder-brief` printed it (its stderr says so), to a builder that has reported, by `SendMessage`, its cached context
  kept; a repair's or a fix-up's builder stays fresh (461 T16). At `fresh`, the default, this rule stands. The value moves only
  by its record (`make tiers SET=builder-reuse=<fresh|warm> REASON=`); each brief's line of the pool's log carries it (`reuse`)
  and `make task-time`'s builder-reuse section counts builder minutes, tokens and cache reads under each
  (`docs/process/audits/builder-reuse.md`).
- THE REPORT IS A FILE, THE FINAL MESSAGE THREE LINES (464 T104; `builder/common.md`): the coordinating session relays the
  headline and reads the file only where it flags a need - a refusal, an unmet stop point, something owed.
- THE BUILDER HANDS IN ITSELF (461 T43; `make builder-done`, its conflicts and refusals, and when each kind hands in:
  `builder/common.md` and the kind's file).
<!-- PROCESS: LANDING_ONLY_IN_LANE.lane_tree_only -->
- AT A BUILDER'S END, your steps in this order (451 T394): where the builder has not handed in (a builder stopped short), `make builder-done T=<task(s)> F=<feature> MSG="<the commit's subject>" [GUARD="<guard-edit reason>"]`,
  as `builder/common.md` says; THEN THE NEXT DISPATCH (`make builder-brief` for the queue's next task no tree holds, the one `make builder-done` printed,
  or `make builder-next`); the lane lands it (`make lane-start`; a hand-in starts it), carrying the commit itself
  (`make carry FROM=<the tree> COMMIT=<the commit>` by hand, or after a carry stopped), while the next builder works; `make land` is refused outside the lane's tree (461 T97). Never a hand `git commit` in a pool tree (nor a hand `git add` but a hand-in's conflict's paths), and never the
  carry before the dispatch: measured 2026-11-27, the three warm trees stood idle 23% of an eight-hour window with the queue never
  short, because the tree waited on the carry, its conflicts, the gate and the landing
  (`docs/records/measurements/2026-11-27/tree-idle/results.md`). `make builder-trees` lists every done commit not yet carried, each with
  its carry. The SAME task's next builder (its closing half) needs no carry first either (461 T09, plan D14; 451 T398 made it wait):
  its handout applies the task's done commit onto its tree's base uncommitted (the no-commit carry, `make builder-tree` saying
  `it builds on`), and its `make builder-done` supersedes that ref - one ref, one commit of both halves. An apply that does not end
  verified (a conflict) hands no tree out and names the carry to run first. A done commit is also carried by `make carry COMMIT=<sha>` alone (451 T397).
- A TASK FOUND ALREADY BUILT IS ITS BUILDER'S TO CLOSE (468 T104): a brief's "check develop first" line names `make builder-done
  T= F= ALREADY_BUILT="<commit or evidence>"` - the builder withdraws it onto `staging` and frees its tree from that tree, so the
  session runs no `make builder-tree-release`, `make task-withdraw` or `make file-staged` for it. The standing block holds no room
  for the line (its 2,000-character cap), so the brief's own prose carries it; `common.md` tells every builder.
<!-- PROCESS: POOL_TREES_KEPT_BUSY.queue_file -->
<!-- PROCESS: POOL_TREES_KEPT_BUSY.idle_pick -->
<!-- PROCESS: POOL_TREES_KEPT_BUSY.decision_clears -->
<!-- PROCESS: BUILDER_SCHEDULING_POLICY.one_ranking -->
<!-- PROCESS: BUILDER_SCHEDULING_POLICY.departure_refused -->
- THE QUEUE IS A FILE, AND THE TOOLING NAMES THE NEXT TASK (451 T313, T395, T297): `specs/<feature>/queue.txt` holds one entry a
  line, in the order to hand out - `<task[,task]> <kind> [jobs=] [measures=] [load=1] crates=<dirs|-> files=<paths|-> [waits=<T<n>,GM[:<f>#<row>],lane:<batch|repair>,alone,session>]
  [note=...]` - a lane condition is `lane:<batch|repair>`, which ends on its own when that batch lands (468 T94) - written by `make queue-add`, which on an open entry's own tasks and kind amends its line: `WAITS=` adds waits, `FILES="+<path> -<path>"` adds and drops paths (490 T60). `make queue` lists it with each state computed (landed, built, in
  flight, waiting, READY); `make builder-next`, and `make builder-done`'s first step, print the next READY entry (the scheduling policy's pick, `docs/settings/builder-policy.txt`, 461 T82, FR-011: `make builder-brief` refuses a departure from it; an open task no line names that the policy ranks first is named before it, with its `make queue-add`) whose crates and
  files overlap no task holding a tree, with its exact `make builder-brief` command and each entry passed over. Paste that command whole: its `ENTRY=<k>` is
  logged beside the take, so the `make builder-done` line names the entry it ends (a successor on the same tree inherits it). An entry is ONE
  dispatch: a mechanism is two lines (its build half, its closing half), a line stays until its task is landed, and a task that
  needs another builder gets another line. No Stop is held over a free pool tree and a READY entry (477 T633 retired that
  demand): the lane's runner briefs the run list as trees free, and the watchdog wakes an idle session naming a free tree's pick
  (`make watchdog`); where the pick should wait, RECORD why - its queue line's `waits=` (`make queue-add ... WAITS=`) or `make
  pool-hold`; one that can start only after a date by its line's `(waits: 2026-12-25T00:00Z)` or `make pool-hold TASKS= UNTIL=
  REASON=` (a `[perf]` task's the hold alone), which end by themselves (501 T51). A run-list task already at work is stopped by `make run-stop T= F= REASON=`, never by a kill (494 T49).
- A builder's commit reaches the carry's tree by `make carry FROM=<its worktree> [COMMIT=<sha>]` run in the carry's tree, the one
  `scripts/gates/l7r-gate.sh layout carry-tree` names (the coordinator's tree, `/diagram/.worktrees/coordinator`, since the cutover; 463 T069, 451 T292), never a hand `git cherry-pick`: `make land` refuses a carry-over left unfinished.
- TWO code builders at once, each in a REUSED worktree (its build cache warm); three or four at once only for batches that
  compile nothing (`docs/process/process-decisions.md`, "Two code builders at once"; `docs/process/audits/parallel-builder-count.md`).
- The memory sampler starts with a handout: `make builder-tree` starts the repository's sampler (its log under the git common directory) where none runs, and the hand-started
  shell loop of 2026-11-26 is retired - `make sampler` says whether it runs, `make sampler-report` reads a batch's window (451 T274).
- A builder that ABSORBS a filed task writes `Built here: T<n> - <what was built>` in its section (451 T307 part 2,
  `builder/common.md`), and its hand-in ticks T<n> `built inside` it (494 T79); one left open under its ticked host is a line of
  `make owed`, naming its `make tick`.
- A builder FILES what it found, from its own tree (451 T289; `builder/common.md`, with the measurement). Do not write
  "do not file tasks" into a brief. A builder reads its plan sections by `make plan-section` alone (451 T499, T501; the same file).
<!-- PROCESS: BUILDER_TREES_FROM_POOL.made_by_pool -->
<!-- PROCESS: WHO_MAY_WRITE_WHERE.pool_trees -->
- A builder's tree comes from `make builder-tree T=<task> [F=<feature>]` and nothing else: it prints the tree's path for the brief, `make land` releases it, and a hand `git worktree add` is refused (451 T285).
- A warm handout's pre-warm no longer cuts a build (451 T336): it finishes the crate in flight in its build slot (never given back mid-build: a slot let go became a compile beside the slots' count, 470 T42), and yields between crates (a build past `L7R_PREWARM_HUNG`, fifteen minutes, is killed as hung, 470 T18), so hand trees out with it on (no `L7R_PREWARM=0`); what that costs a builder's first run is in `builder/common.md`.

Why: of 97 builders briefed since 2026-11-24, a brief of 4 or more jobs handed off 52% of the time against 16-22% at 1-3 jobs;
4 or more files edited, 39-45% against 22% at three or fewer; a brief that began with a measurement, 46% against 25%. A one-turn edit by the
coordinator costs about half a small builder's tokens (0.3-0.4M against 0.65M); past 5 minutes or several files it costs about
1.5M, so that work goes to a builder (`docs/records/measurements/2026-11-25/talk-measures/`, `m1b.txt` and `m2b.txt`). The three-job and three-file
limits are GUESS knobs set where the measured rate steps up.

The block's second line, `Blocks:` (451 T243, the GM 2026-11-25: "a minute should count as blocking. When something else is
waiting on it to be done before it can be started"), is written on the dispatch's event-log line and read by `make task-time`:
the task named is the one this builder's time blocks (`BLOCKS="<feature> T<n>"`); with `none`, the command's default, the
builder's own task. A command takes the same clue as `L7R_BLOCKS=<feature>:T<n>` (or `none`) before its `make`.

## Re-scoping a builder in flight (for the coordinating session)

A message sent to a builder with `SendMessage` reaches it. None was lost of the 220 located, 2026-11-12 to 11-27. It arrives
at one of two moments, and the result's first words say which. "Resuming agent" means the builder's turn had ended: it was
waiting on a background job, stopped by a usage limit, or done. It gets the message as a user turn within about a second.
"Message queued for delivery ... at its next tool round" means the builder is mid-turn. The message is attached after the
last tool result of its current round: median 6 s, and 1.5 s when the result says a running call was moved to the
background. An advisor call holds it until the call ends, up to about 4.5 minutes (all 10 delays over a minute). On
2026-11-26/27 builders took up 14 of 14: 12 at their next step or at the point the message named, one already doing it, one
already done. So do not resend a queued message: the result itself says, if the builder finishes first, "wait for that
notification before resending". Write a re-scope to survive an advisor call's few minutes: as a stop at the next boundary, or
as branches the builder picks from what it has built ("if job 2 is not yet built, do not start it"), never as "stop what you
are doing now". A withdrawal stops the builder's own edits, but not an agent or job it already launched in the background
(T381's plan review ran on after TaskStop), so name what to stop and expect a late notice from it. A message after the
builder's report resumes a finished builder, which the brief's "ends at its report" rule keeps for a question it asked.
Measured in `docs/records/measurements/2026-11-27/message-delivery/results.md` (451 T297).
