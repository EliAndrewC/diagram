# How we work, and why: the process decisions with their reasoning and numbers - part 2 of 10

Part 2 of [process-decisions.md](../process-decisions.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T32).

## Decided (continued)

### Two tiers of checking: a fast one in the builder's tree, the full gate once where work reaches main (TRIAL, from 2026-11-26)

**Question.** Where does the full rigor run - at a builder's tree, at the session clone, or where work reaches main?

**Adopted as a trial, round two of the worktree fixes** - the GM, 2026-11-26: *"we are undergoing extremely rigorous checks at
the point where a builder in a work tree is bending over backwards to make sure that absolutely nothing wrong can land in the
session clone, when in fact the correct place for that level of rigor is checking whether something in the session clone can
land back in the main checkout and in the main branch on GitHub"*; and, asked whether round two runs under it and at what
count: *"Yes, I agree that round two should run under two-tier checking as described. And yes, I agree that we should start it
at 3 builders with a batch of 4 if the first goes well."*

**The arrangement.** FIRST TIER, in a builder's pool tree: `make builder-checks CRATE="..."` - the changed crates' tests, lint
and format; a changed guard's own hook suite; no coverage build, no hook-suite fan-out. The builder ENDS at its report and is
not kept (*"being able to close out builders as they complete has some advantages from a simplicity and design perspective. So
I want to be wary of needing to keep them around for any reason"*). STAGING *(history, the session clone's)*: `make carry`
brought each finished commit into the session clone, and `scripts/sync-with-main.sh backup` pushed the clone's head to
`backup/<session>` after every carry, deleted when its work landed on main, the GM's words of that day:
*(history)* (*"pushing to a `diagram-backlog` branch to ensure work is not lost"*). SECOND TIER: `make land` over the batch - one full gate, one push. A
gate failure is repaired by whoever is cheapest (the tooling for format, the session or a small fresh agent for a lint finding
or an uncovered line, a fresh builder briefed from the plan section, the commit and the failure for anything larger). The plan
review stays where it is. *Since 463's cutover (2026-12-02) the staging is the branch `staging`: a hand-in goes onto it, the
correctness tier promotes it to `develop` and the lane lands `develop` on `main` ([`worktrees.md`](../../process/worktrees.md), "The three
branches and the switch").*

**The second tier's threshold** (the GM: *"your suggestion for the threshold seems sensible for now"*): the gate runs when the
pipeline DRAINS - a batch of builders has reported and been carried in - with the next batch started beside it; always before
the session stops; and at a ceiling of about six tasks or ninety minutes staged without a gate (GUESS knobs). Reasoning: with
one session, waiting costs little that grows - the deferred checks name their file, repairs grow in step with the batch and do
not interact, and the one real cost, work standing only on this machine, is met by the backup branch - but there is nothing to
gain by waiting past a moment when the gate is free. With several sessions main moves under the staged work, and a gate that
runs continuously on a snapshot may be the better form (trial 458 weighs it; feature 459 is the several-sessions arrangement).

**REVERSED the same night - coverage stays in the second tier only.** The paragraph below records an amendment the session
made on its own reading and the GM then questioned: *"Why is a builder's closing step also running coverage? Like, isn't the
whole point of running coverage later that it's not really that much of a problem if we have a few coverage failures that we
have to fix later? I mean, our goal is not to minimize that happening. Our goal is to maximize task throughput."* The session
had decided on the wrong number: it counted batch gates that failed, where the goal is tasks through. By that goal the
amendment costs each builder 7 to 111 s on its own critical path (about a minute of a 17 to 35 minute run, on every builder),
to save repairs that block no builder: a failed batch gate delays the landing on main, while the builders go on from the
clone's HEAD, which already holds the carried work. What a gate failure does cost - a fixer's tokens and the session's turns -
was not measured against that minute, and is not throughput unless the session is the bottleneck, which was not shown. So:
the first tier is tests, lint and format, as adopted; a builder runs no coverage; 451 T381 is withdrawn. Reopens only on a
measurement that the repairs after a gate hold builders back (trees idle waiting on the session) by more than the coverage
step would cost them.

**The amendment as the session recorded it (reversed, kept for its figures): the builder's closing step also runs coverage on the crates it changed** (recorded 2026-11-26 by the
session, under the GM's standing pre-approval of what the measurements support - *"I thought I already pre-approved whatever
number and arrangement of parallel builders our measurements support"* covers the arrangement; this is the session's reading,
his to overturn). Under the first tier as first built, 4 of the first 9 batch gates failed on lines no test reached (an
assertion's message on a line of its own, a closure no fixture drove), each costing a fixer or a hand repair and a second gate,
5 to 15 minutes. From 21:40 UTC each builder's brief added `make crate-checks CRATE="<its crates>"` after its first tier was
green: 7 to 111 s a builder (a warm crate 7 to 28 s; eight crates 88.5 s), and the next 6 batch gates had no coverage failure
(T274, T334 with T339 and T336, T340, T347; two of those builders' own runs caught a line the gate would have). What the
batch gate still catches is what only integration shows: a field one task added that another task's test did not set, a
recipe a hook suite the first tier does not run refuses, a test that fails only beside four other crates' tests. DECLINED
with it: the first tier flagging a multi-line assertion message (T343's first half) - coverage names those lines and more.
Falsifier: a batch gate failing on an unreached line of a crate whose builder ran its coverage, twice in a week; or the
coverage step passing a median of 3 minutes a builder. Built into the brief's block by 451 T381.

**Measurement it rests on** (2026-11-26, one tier): the full checks ran twice a task (a builder's closing checks, two to four
runs, then the landing's gate); closing checks were 63% of a small task's builder clock
(`docs/records/measurements/2026-11-26/task-route/m11-results.md`); of a three-builder run's compile minutes coverage builds were 57.9
and coverage runs 19.8 against lint 33.2 and test builds 6.2, every memory and compiler peak falling where three trees were in
a coverage build at once (`docs/records/measurements/2026-11-26/builder-count/slot-coincide.py`); in round one (three warm builders,
one tier) five landing attempts failed on something other than the task landed. Two fresh builders that day closed out others'
work, coverage gaps among them, in 8 and 22 minutes.

**What followed.** `make builder-checks` (the Makefile); the builder brief's TWO TIERS paragraph; 451 T308 builds what the
trial shows is wanted; trial 458 reads the threshold again not before 2026-11-28. **Falsifier:** against round one - builder
minutes a task and tasks landed a wall hour no better, or gate failures a batch costing more to repair than the closing checks
they replaced, or a defect reaching main that a builder's closing checks would have caught.


### Clones for sessions, pooled worktrees for builders (decided 2026-11-26; superseded by 463's layout, history)

**Superseded.** The GM's variant (b) of 2026-11-28 (feature 463: *"we are simply just going to be working out of our main
checkout, and ... all of the work trees are created off of that"*), cut over 2026-12-02 (463 T140): the session and its builders
all work in worktrees of `/diagram`, at `/diagram/.worktrees/<role>` ([`worktrees.md`](../../process/worktrees.md), "The layout"); the session
clone is parked (463 step 12). The record below is kept as it was decided, history.

**Question.** Worktrees against clones as the working copies (the talk's item 8).

**Decided** - a session works in its own clone and its builders in worktrees of it, handed out from the standing pool (451
T285). The GM, 2026-11-26: *"For the work trees versus clones, then I agree with your findings and conclusions about keeping
clones for sessions and worktrees for builders"*.

**Reasoning and measurement.** 2026-11-25: a fresh `git clone` of /diagram took 3.0 s and 615 MB, a worktree 2.2 s and 288
MB with its history shared; a cold Rust build cache is 13-14 GB either way, which dwarfs both, so what matters is whether a
copy's cache is warm, not which kind of copy it is. Converting sessions to worktrees would be a large change to tooling keyed
on the clone (the session-clone guards, the sync script) for 300 MB and under a second. 2026-11-26: a warm pool tree's first
closing checks took 43 s and 165 s against 14 to 30 minutes in cold worktrees; a renamed worktree's cache goes cold (0.11 s
to 66.5 s), so trees keep their names.

**What followed.** The defects of tooling that assumed a clone are fixed as found (451 T254-T257, T267, T271) or filed (451
T159, T275, T281, T288, T295, T297). **Falsifier:** a class of worktree defect that cannot be fixed in the tooling at
reasonable cost, or the object store sharing causing a lost or corrupted commit - then builders move to clones of their own.


### What counts as blocking time (decided 2026-11-25)

**Question.** The task time breakdown (451 T243) reports each kind of work twice: its minutes, and its BLOCKING minutes.
What makes a minute blocking?

**Decided** - the GM, 2026-11-25: *"a minute should count as blocking. When something else is waiting on it to be done before
it can be started. because that is a different standard than whether or not a different unrelated piece of work is able to be
done at the same time ... if we need to decide which of two implementations to perform, and then in order to do that, we must
perform research in order to know what is even correct, such that that research must complete prior to us beginning our
implementation work, then that research is blocking. And that research would be blocking even if there was a different
unrelated task happening in a different subagent at the same time."*

**Reasoning.** Two readings were tried and rejected the same day: a session's own idle waits summed (it booked a headless page
session's turns as blocking - 949 min, half the working time - and could exceed the clock), and the project's wall clock with
nothing working anywhere (it hides research a decision truly waits on whenever unrelated work runs elsewhere). Blocking is a
DEPENDENCY: work blocks a task when that task's next step waits on its result. Research run beside other work to clarify
wording or labels blocks nothing; research a choice of implementation waits on blocks that task.

**The second tier's blocking (451 T298)** - the GM, 2026-11-26, on booking a batch landing apart: the second tier's blocking
minutes stand on their own line, expected near zero since no new task waits on the gate - a rise is the signal that something
has begun to wait on it (a carry behind a running gate, a repair, a build slot); the words are the task line's, relaying him. So a batch's gate in flight blocks nothing
while any task's own work in flight blocks that task, and nothing beside the session's own turn; it blocks the batch - no task -
where the session waits on it alone, where it ran in the foreground, and through a repair (the session's time from a task's
carry to the landing, and what that waited on). A builder whose brief says `Blocks: none` does not make a wait on the gate
any less a wait on it alone, and where a batch's own landing run is in flight the wait is booked to it - its gate, its push -
whatever else in flight ends later (another task's leftover background loop took 12.1 min of one batch's gate waits as `wait
loops` on 2026-11-26, the window from 17:00Z, before that rule). These are defaults like the others, a GUESS at about the same accuracy; a carry
held behind a running gate and a build slot the gate holds are not yet told apart (451 T319). The rule is
`rust/gate/crates/measure/src/measure/task_time/book/tier.rs`.

**How it is measured.** The tooling cannot know the dependency from a make target, so the data carries a clue where the
session knows it: a `Blocks: <feature> T<n>` or `Blocks: none` line in a dispatch (builder, page-session brief, research pass,
review agent) and an `L7R_BLOCKS` variable on a make run; where none is given, stated defaults decide (a builder's foreground
command blocks its task; a background run only from when its task waits on it; a page session or research pass blocks
nothing unless its brief names a task). Accuracy of about 90% is enough - the GM: *"it doesn't have to be 100% exact ...
what we're looking for here is just a broad understanding of where our time goes when we are implementing tasks."*

**What followed.** 451 T243 builds it (`make task-time`); the builder brief and the page-session briefs carry the `Blocks:`
line. **Falsifier:** a sample of tasks read by hand where the booked blocking disagrees with what actually waited more than
about one time in ten - then the clues or the defaults are wrong.


### Building begins before a new feature's plan review returns (decided 2026-11-25)

**Question.** A spec-kit feature's plan review ran before any task started, and the session waited on it. May
the first task be built while it runs, once the spec review is FAITHFUL (the talk's item 6)?

**Decided** - adopted. The GM, 2026-11-25, raising it: *"if our plan review takes, let's say, 4 minutes, then we could probably
just do the first 4 minutes of implementation ... and then we can adjust ... maybe we will need to undo or change some aspects
... but that this will still save time"*; and pre-approving the item on its measurement: *"Yes I pre-approve the items in the
table above, so that you can close them out after implementing whatever the measurements say make sense."*

**Reasoning.** The wait buys nothing unless a plan review's verdict throws built work away, and it rarely does: three plan reviews in
four are CLEAR on their first round, and a BLOCKED round mostly asks for a measurement, for wording, or for code that builds on
what is there. The alternative weighed was the rule as it stood (no code before the reviews return), which pays the whole wait
every time to save a reversal about once in fourteen blocked rounds. What the reviews protect - nothing unreviewed is ticked or
reaches main - does not depend on when the code was written, so the review still gates the TICK and the landing.

**How it was measured.** 2026-11-25, a read-only pass over `docs/records/review-ledger.md`'s MODE 4 spec-fidelity rows since 2026-11-19,
the verdict files, the plan-done notes and the `plan.md` diffs (features 449 and 451): of 301 tasks with a task-level plan
review, 224 (74%) were CLEAR on the first round; of the 69 blocked tasks whose first BLOCKED round could be read, 6 asked for a
measurement, 13 for wording or form only, 45 for code that built on what was there, and 5 (about 7%; 451 T79, T186, T46, T102
and T197, each of low or medium confidence) reversed built work; 18 more could not be read, their verdict files overwritten.
The scripts and the table are `docs/records/measurements/2026-11-25/reversals/` (`summary.txt` the counts, `table.tsv` each blocked task's class). Its limit: these are task-level plan reviews, where the code already preceded the review; a
feature's first plan review is taken to behave alike, and the falsifier is what tests that.

**What followed.** The root `CLAUDE.md`'s "Development workflow" line and its full text in `docs/process/spec-kit-and-reviews.md` now say
a spec is reviewed before implementation, the plan review gates ticks and landings, and that once the spec is FAITHFUL a feature's first task may be BUILT while its plan review runs, the
builder adjusting to the verdict. No guard refused building before the review, so none changed: `scripts/gates/review-gate.sh`
refuses the PUSH, `make tick` and `scripts/gates/plan-gate.sh` the TICK, decide-first (`rust/guard/src/guards/pair_hooks/review.rs`)
holds a task's CHECKS and not its code, and the plan hold (`rust/guard/shared/src/checks/planhold.rs`) holds the plan block under
review and not the code. Open question for the GM: extending the early build to the SPEC review would amend constitution XVI ("reviewed against the GM's own words before
implementation begins") and needs his explicit word and a measurement of first spec reviews (ruled by spec-fidelity 2026-11-25). The audit entry is `docs/process/audits/building-before-review-clears.md`. **Falsifier:** on a later sample, the share
of BLOCKED rounds that reverse built work passing about one in five - then the wait is cheaper than the rework and the old
order comes back.
