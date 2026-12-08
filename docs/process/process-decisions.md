# How we work, and why: the process decisions with their reasoning and numbers

**Load this file when:** you are about to change how work is organized - running builders, landings, claims rounds or page
sessions in parallel; clones against worktrees (decided 2026-11-26, superseded by 463's layout); starting work before a plan
review is final; the tooling's run time; long-running against small features; what must be a spec-kit feature - or the GM
asks why we work the way we do, or reopens one of these questions.

*Reading the dated records (463 T165):* each entry keeps the words of its day. Where one written before 2026-12-02 names the
session clone as the place work is carried into and landed from - its builders' trees, `make carry` into it, its backup
branch, a gate repaired in it - that is history: since 463's cutover (2026-12-02, T140) every tree is a worktree of the
checkout `/diagram` at `/diagram/.worktrees/<role>`, and work reaches main through `staging`, `develop` and `main` by name
([`worktrees.md`](../guidance/process/worktrees.md), "The layout" and "The three branches and the switch").

The GM, 2026-11-25: *"we also want to make sure that these decisions are stored somewhere that the next time we talk about
them, then it will be obvious to that new other session where it is that they can go in order to [look] up this reasoning
and measurement and such."*

Each decision is recorded here once it is made: the question, the GM's words deciding it, the measurements it rested on
(each dated, with its method and the command that reproduces it), the alternatives weighed, and what followed - a task
filed, a rule changed (where), or nothing and why. A later session that reopens a question starts from its entry and
re-measures with the same command before arguing for a change.

## Open: the talk before the port resumes (449 T437)

The questions raised by the GM on 2026-11-25 (fourteen that day), are listed with their context and the measurements each needs in
`specs/449-rust-codebase/port-talk-agenda.md`. The figures come from `make task-time` (the task time breakdown, 451
T243) and `make where-time`. When the talk decides an item, its entry moves here, and the agenda keeps one line pointing
at it. The fresh session that holds the talk starts from `specs/449-rust-codebase/port-talk-handoff.md` (what landed
overnight, what is closed under the pre-approval, what is the GM's to decide, how to restore a new container).

## The audit register (451 T259)

Every optimization or procedure that costs time or tokens has an entry under `docs/process/audits/` (one Markdown file each: what it is
for, the measurement that justified it with its date and command, its falsifier and threshold, its cost source in `make task-time`,
when it was last audited and its cadence). `make audits` lists them, the overdue first. A decision here that adds such a mechanism
adds its entry; the push refuses a new guard module, threshold constant, gate-chain target, landing step (a push check, a
`make land` phase, a landing gate script, one more first-pass refusal, or a script newly called from `make land`'s or
`make land-tooling`'s recipe or the push's scripts, 451 T269) or agent file without one. An option declined (the next section) gets a
`kind: declined` entry, its falsifier what would reopen it, audited on its cadence like the rest; the mechanisms in force that
no entry names yet are `make audits`' BACKFILL list (451 T260).

## Decisions NOT to do something are recorded the same way (the GM, 2026-11-25)

The GM: *"We should also make sure our processes record decisions about what NOT to implement for future reference in the
same way we record decisions about the processes and tooling we DO implement."* An option weighed and declined gets an entry
here like any decision: the question, the option, the GM's words or the measurement that declined it (dated, with its
reproducing command), and **what would reopen it** - the measurement or change that would make it worth doing (the declined
option's falsifier). A later session that wants the option starts from its entry and shows the reopening condition holds.
This file is loaded on demand, so a declined option recorded here costs no auto-loaded context (the user-level rule to drop
"we considered X" from auto-loaded docs still holds for those files).

### Declined so far

- **Raising the builders' context cap to 600k** (declined 2026-11-25 on measurement: across 61,271 builder turns since
  2026-11-19, time a wash at every size from 300k to 800k and tokens favoring the handoff, 33% fewer at 300k; method in
  specs/449-rust-codebase/port-talk-agenda.md item 12). Reopens if the handoffs' re-read minutes exceed the slow-turn minutes
  they save by more than noise AND tokens stop favoring the handoff.
- **A terse output style for the main session** (not adopted 2026-11-25: the main session is about 8% of output tokens, most of
  it reasoning, briefs and commands, and the GM likes the conversational style). Reopens if the main session's visible reply
  tokens become a significant share of the day's output. The GM, 2026-11-26: *"I affirm the
  decision to keep the current output style given how little it appears to matter."*
- **Shallow clones** (not adopted 2026-11-25: a clone's git history is 404 MB; the disk was the build caches). Reopens if the
  object store grows past a gigabyte or so.

- **Three build levers for disk and time** (declined 2026-11-26 on measurement, the talk's item 9; the GM's pre-approval of
  2026-11-25 adopts a lever only where no build or test time is lost beyond noise). Measured on a worktree of main, 22 cores,
  the gate family (28 crates) and the guard family, cold and a one-file warm rebuild, median of 3:
  `docs/records/measurements/2026-11-26/build-levers/` (`m9-results.md` the table and each command, `m9-run.sh` the runner).
  - *Line-table debug info* in place of today's none (`rust/Cargo.toml` `[profile.dev] debug = 0`, 451 T246, already the
    lighter setting): cold +12-14%, warm +1-25%, target disk +76-114%. Reopens if a tool comes to need DWARF (coverage does
    not: it instruments).
  - *Incremental builds off* (`CARGO_INCREMENTAL=0`): target disk -81%, cold -5-9%, but a one-file rebuild 55 s to 363 s
    (gate) and 24 s to 100 s (guard). Reopens only for a tree that builds once and is thrown away.
  - *A shared compiler cache* (sccache 0.13.0, installed, unused): 0 hits of 18 cacheable calls in a fresh target directory
    after priming, cold +23%, no disk saved (guard family only). Reopens if a run shows hits across worktrees - why a fresh
    directory misses was not found.
  - *Dropping a tree's coverage build at each landing*: free for a worktree that ends at its landing (the sweep already takes a
    removed worktree's build directory, 451 T245); for a tree that lands again each drop costs a cold coverage build, up to
    512 s against 123 s warm, to free about 41 GB (the session clone) and 24 GB (the landing tree). Declined under the
    pre-approval, and by the GM's own word, 2026-11-26: *"I agree that time is more important than disk space, and we
    definitely want those extra 6 minutes more than we want the 65G"*. Reopens only on his word.
  - THE PRINCIPLE, for every disk rule (the GM, 2026-11-26, on an idle cache the host session's scan had found): *"the guiding
    principle is still time saved is more important than disk usage. So we definitely don't want to clean things up if it is
    going to cost us time later."* A cache is evicted for being unreusable (its tree removed, its hashes no live build
    configuration can produce) or under real disk pressure (below 20% free), never for being idle (451 T278, T301). What the
    measurement found instead: 20 of cover-gate's 21 GB of incremental data is stale variants (the sweep keeps 16 a crate,
    after 12 idle hours); pruning them sooner is 451 T278.

- **Building the fix beside its reproduction** (declined 2026-11-26 on measurement; the GM's question that day: *"whether
  the tasks that we are looking at, where we have a known failure, are things where we already have enough information to be
  working on the fix ... while a different worktree is reproducing"*). Over 47 defect fixes of 2026-11-24..26 (42 builder
  chains; `docs/records/measurements/2026-11-26/split-reproduction/m16-results.md`, its scripts beside it): the diagnosis in the brief was
  confirmed in 18, narrowed or widened in 13, wrong in 8 and no defect in 3; the reproduction is 2 to 4 minutes of a 34-minute
  median; a split would have saved 4 to 38 wall minutes of 1,440 builder-minutes (0.3% to 2.6%) for about 480 extra
  builder-minutes, about 200 of them thrown away. A brief that states its cause as fact was still wrong one time in six; the
  15 tasks whose cause an earlier builder had measured were never wrong but had the least reproduction to skip. What the
  measurement found instead: 65% of builder-minutes fall after the fix is first written (the plan section, review rounds,
  checks, rework) - 451 T308. Reopens if reproduction comes to be a large share of a task (a class of defect that takes tens of
  minutes to reproduce) - then for that class only, and only where the cause is already measured.
- **The escalation check on Sonnet** (not adopted 2026-11-26 on its trial; the GM had pre-approved it *"if your measurements
  show that it is just as effective"*). By the project's model-trial method, four recorded drafts replayed three times a tier
  (`docs/records/measurements/2026-11-26/escalation-levers/m14-results.md`): Sonnet cut a question the recorded verdict had sent to the
  GM, and that he did answer (the aqueduct's banks), in 3 of 3 runs - the strict rule is no such miss - and it was not cheaper:
  2.7 times the input tokens and 2.7 times the seconds. Reopens on a new trial after the check itself is made steadier (next
  entry's finding), with drafts that hold several recorded CUTs.
- **The escalation check on a narrower bundle** (not adopted 2026-11-26 on the same trial; pre-approved *"if the metrics we
  gather demonstrate their effectiveness"*, the rule being that its verdicts do not change). Input fell 42% and 69% on the two
  drafts tried, and item rulings were no further from the recorded verdict than the full-repository control, but three catches
  the full runs made were lost in every bundle run (two of them gaps in how the bundle was built). Reopens with a bundle
  builder that takes whole heading sections and always includes the decision entry and the pre-approval paragraph, tried again.
  THE FINDING THAT MATTERS MORE, open for the GM: on its pinned tier the check agreed with its own recorded rulings on 53% of
  items across twelve replays and cut something the recorded verdict had sent to him in 5 of 12 runs - the filter that decides
  what reaches him varies run to run.
- **A merge driver for a feature's `tasks.md` and `plan.md`, and one file a task** (declined 2026-11-26 by the GM: *"every
  circumstance under which I would have multiple sessions running is one in which they would be working different features"*).
  Within one session `make carry` keeps both sides (451 T289); across sessions no two append to one feature's files. One file a
  task stays a question of how features are laid out, for the structural discussion, not of conflicts.
- **A session's own edits in a pool tree ("worktrees always")** (declined 2026-11-26, talked through with the GM): the rule is
  one writer a tree, not everything in a worktree - the clone is the session's tree and must exist as the place work is carried
  into and landed from; a tree for a one-line edit would add a handout, a carry and a release to the cheapest changes; the
  danger was two writers in one tree, which one writer a tree removes (451 T302). Reopens if the session's own edits come to
  collide with carries or gates in the clone. *(History: since 463's cutover, 2026-12-02, the session's own tree is itself a
  worktree, `/diagram/.worktrees/coordinator`, the pool's reserved `coordinator` entry; the session still edits there, never in a
  pool tree, so one writer a tree stands.)*
- **Keeping a builder alive for follow-up** (declined 2026-11-26 by the GM: *"being able to close out builders as they
  complete has some advantages from a simplicity and design perspective. So I want to be wary of needing to keep them around for
  any reason"*): a later fix, a gate failure or even a design that proved wrong, goes to a fresh agent briefed from the plan
  section, the commit and the report. That day two fresh builders closed out others' work in 8 and 22 minutes while the
  originals had ended at 230k to 296k of their 300k. Reopens if a fresh builder is measured to cost markedly more than the
  original would have on a class of follow-up.
- **Five levers on a builder's test run** (declined 2026-11-26 on 451 T315's measurement; the session's reading, on the GM's
  standing rule that a lever is built where the numbers show it pays): the tests' temp files on an in-memory disk (at most
  0.3 s a run of the `land` crate, and the container's `/dev/shm` is `noexec`), an empty git template (under 0.02 s), a shared
  fixture repository copied per test (0.04 to 0.13 s), more test threads (already 22; no gain at 44) and a faster linker (under
  0.25 s of a build). Alone, a gate crate's tests run in 0.8 to 1.9 s and its build after a one-line edit in 0.8 to 2.9 s; the
  seconds a builder loses are elsewhere - a 2.3 to 4.0 s build waited up to 57.3 s for a build slot beside two builders (filed
  as T347), and the guard crates lose 5 to 7 s a run to a timer test, stray processes and the tool's own start (T339, T340,
  T341). This CORRECTS the session's earlier reading that the tests' own run time dominates a builder's test run. Reopens for
  a crate whose tests pass about 10 s alone with most of it in repository setup. Audit: `docs/process/audits/declined-test-run-levers.md`.

## Decided

### The builders' report has a fixed format (decided 2026-11-26)

**Question.** A builder's report enters the coordinating session's context and is re-read on every later turn (the talk's item
14). Would a fixed short format be shorter with nothing lost?

**Decided** - adopted: `scripts/container/builder-report-format.md`, read by a builder at its stop point. The GM, 2026-11-25:
*"Yes I pre-approve the items in the table above, so that you can close them out after implementing whatever the measurements
say make sense."* (item 14's report format, adopted if shorter with nothing lost), and 2026-11-26: *"The first two already
have my pre-approval if the metrics we gather demonstrate their effectiveness"*.

**Measurement** (2026-11-26, read-only over the coordinating session's transcript; `docs/records/measurements/2026-11-26/report-format/`,
`m14r-results.md` the tables, `m14r-reports.py` and the scripts beside it the method): 38 builder reports of 2026-11-25/26,
median 4,415 characters (about 1,100 tokens at four characters a token, uncalibrated), range 1,459 to 14,469 - the agenda's
"2k-5k tokens" was high. By what the session went on to USE: the state, what was built, the plan review's verdict and open
objections, candidates (16 of 19 filed) and caveats were used; the list of modified paths never was (0 of 32: `git add -u`),
nor a passing check's own line (0 of 26), nor "how to test" (0 of 5). Fourteen reports re-expressed in the format: the eight
longest came to 55% of their length, four typical to 69%, two short to 98%; no used item lost after one correction (a first
draft's six-row table cap lost rows the session had relayed to the GM, so the first table is kept whole). The saving is small:
each report is re-read over a median 204 turns, the 38 cost 2.0% of the session's input tokens, and the format saves about
0.74% of input raw, a tenth of that weighted for cached reads. Pasted into every brief it would cost about half its saving,
which is why it is one file read once.

**What followed.** The builder brief's "Then report" line points at the file. **Falsifier:** a report in the format from
which the session lacked something it needed (a successor's brief written without an objection, a file left out of a commit,
a candidate unfiled) - counted over the next twenty reports; one such loss in twenty reopens the capped fields.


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
correctness tier promotes it to `develop` and the lane lands `develop` on `main` ([`worktrees.md`](../guidance/process/worktrees.md), "The three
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
all work in worktrees of `/diagram`, at `/diagram/.worktrees/<role>` ([`worktrees.md`](../guidance/process/worktrees.md), "The layout"); the session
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

**What followed.** The root `CLAUDE.md`'s "Development workflow" line and its full text in `docs/guidance/process/spec-kit-and-reviews.md` now say
a spec is reviewed before implementation, the plan review gates ticks and landings, and that once the spec is FAITHFUL a feature's first task may be BUILT while its plan review runs, the
builder adjusting to the verdict. No guard refused building before the review, so none changed: `scripts/gates/review-gate.sh`
refuses the PUSH, `make tick` and `scripts/gates/plan-gate.sh` the TICK, decide-first (`rust/guard/src/guards/pair_hooks/review.rs`)
holds a task's CHECKS and not its code, and the plan hold (`rust/guard/shared/src/checks/planhold.rs`) holds the plan block under
review and not the code. Open question for the GM: extending the early build to the SPEC review would amend constitution XVI ("reviewed against the GM's own words before
implementation begins") and needs his explicit word and a measurement of first spec reviews (ruled by spec-fidelity 2026-11-25). The audit entry is `docs/process/audits/building-before-review-clears.md`. **Falsifier:** on a later sample, the share
of BLOCKED rounds that reverse built work passing about one in five - then the wait is cheaper than the rework and the old
order comes back.

### A plan review's later rounds: what a script can see is refused at decide; the verdict stays on the whole section (decided 2026-11-26)

**Question.** Under two tiers nothing runs beside a plan review round, and more than half of the tasks took two or more. What is
each later round owed for, which causes can `make decide` refuse before a review is dispatched, and can a verdict be kept across a
section edit that changes no decision (a digest over the decisions rather than the section)?

**Decided** (feature 451 T308's plan-review part; the builder's, on the measurement, the plan review ruling on it). Built: decide
refuses the GM's words quoted on the task's own line of tasks.md that request.md does not hold, and two figure forms the lint did
not read (a `k`/`M`-suffixed count, "N-odd <unit>"); it says, with the dispatch, which later edits void the verdict - any edit of
a reviewed section not yet committed, a typo-scale one kept only once it is (proved by a test; the tolerance for an uncommitted
section is filed as 451 T337); the T55 order notice names `make builder-checks` to a builder. DECLINED: the digest over decisions, and "N of M" read as a count.

**Reasoning.** Of 56 later rounds (169 minutes), 26 were a real objection (78.6 minutes), the review doing its job; 16 followed an
edit after a CLEAR (31.5); 8 a NOT-REVIEWABLE return (40.6, and 20.6 more in the unreviewable rounds themselves); 4 an unfiled
found-and-left id (11.0; 8 rounds, 23.0 minutes, counting every round with that root, closed since by 451 T289); 2 a section edited while it was reviewed
(7.4). The mechanical share is the NOT-REVIEWABLE one: today's decide refused none of those sections. The digest over decisions
was declined because none of the 132 reviewed sections marks a decision in a form a script can read (no `**D<n> - ` line, no
Decisions block), so a kept verdict could cover a changed decision - the one thing the plan gate promises cannot happen - and
because it would have saved at most 5 rounds, 6.1 minutes (the touch-ups and the filed ids; 9 of the 16 were real changes). "N of
M" was declined on its replay: 47 unlabeled sentences in 26 of 124 reviewed sections, of which the reviews objected to 1. What
would reopen the digest: sections that mark their decisions, so a test can show a changed decision line voids the verdict.

The task-line refusal, replayed as built over the 77 tasks' first-round sections, refuses 11: 6 whose first review said his
words were missing, 3 whose words stood uncommitted in the builder's request.md (the replay's artifact) and 2 false refusals,
each cured by correcting the task line - accepted against a round of minutes for each of the 6.

**How it was measured.** 2026-11-26, from the coordinating session's `spec-fidelity` subagent transcripts for feature 451,
2026-11-24 to 26 (135 rounds over 79 units), each later round classed by hand from the round before it; each candidate rule replayed
over the sections those reviews read. The record, its scripts and every round's row: `docs/records/measurements/2026-11-26/plan-review-rounds/`
(`t308-results.md`).

### The builders' context cap stays at 300k, builders stay, and briefs are sized (decided 2026-11-25)

**Question.** Builders kept hitting the 300k context cap and handing off, each handoff a fresh builder's re-read (the talk's
item 12). Raise the cap, drop builders for the coordinating session's own hands, or change what a builder is given?

**Decided** - the cap stays at 300k, builders stay, and a builder's brief is sized. The GM, 2026-11-25: *"Yes I pre-approve the
items in the table above, so that you can close them out after implementing whatever the measurements say make sense."* (item
12 as pre-approved: the cap stays at 300k; builders stay unless the coordinator doing the work itself costs fewer minutes and
tokens per landed task). Raising the cap to 600k is the declined entry above ("Declined so far").

**Reasoning.** The cap is not what costs: from 300k to 800k the time is a wash and the tokens favor the handoff, so a higher
cap buys nothing. What predicts a handoff is the size of the brief - the jobs in it, the files it will edit, a measurement at
its head - so the lever is the brief. And the coordinator's own hands are cheaper than a builder only for the smallest work: a
one-turn edit, and no further, because everything the coordinator writes is re-read on each of its later turns. So three
rules: one task a builder and at most three jobs a brief; a task past about three files or opening on a measurement split into
builders that hand results along, a measuring agent first; and a one-turn edit done by the coordinating session itself.

**How it was measured.** 2026-11-25. The cap: across 61,271 builder turns since 2026-11-19 (634 general-purpose builder
transcripts since 2026-11-18), time a wash at every context from 300k to 800k (within 2.5 min) and tokens favoring the handoff,
33% fewer at 300k and 62% fewer at 800k (`docs/process/BUILDER_CONTEXT_CAP/measurements/2026-11-25/ctxcap/`). The brief (the M1 method,
`docs/records/measurements/2026-11-25/talk-measures/` `m1.py` and `m1b.py`: the 97 general-purpose builders dispatched since 2026-11-24,
each brief's jobs counted and its transcript read for a handoff - refused at the cap, a handoff written, or context at 290k or
more; 27 of the 97, 28%): a brief of 4 or more jobs handed off 52% of the time (12 of 23) against 16% at 1-2 jobs (4 of 25) and
22% at 3 (11 of 49); 4 to 8 files edited 39% and 9 or more 45%, against 22% at three or fewer; a brief that began with a measurement 46%
(6 of 13) against 25%. The coordinator (the same directory, `m2b.txt`): a one-turn edit costs about half a small builder's tokens, 0.3-0.4M against
0.65M with the brief and the report counted; past 5 minutes or several files it costs about 1.5M. Caveats: the six one-job
briefs handed off half the time (3 of 6), so the job count is a rule of thumb and not a law; the groups are
small; and whether builders beat no builders PER LANDED TASK - the condition in the pre-approval - is still unmeasured as
such (`docs/process/audits/delegating-to-builders.md` stays open, its three-way comparison owed), builders staying on the one-turn
figures alone.

**What followed.** `scripts/container/builder-brief.md` gained its SIZING rule, read before a brief is written, and the root
`CLAUDE.md` one line pointing at it. No guard: the rule is the coordinating session's judgment of a task's size, which a hook
cannot count without firing on correct work. Tightened 2026-11-26 on the GM's word ("go ahead and make whatever
tweaks you think are necessary there to the process of handing things off based on these measurements, findings, and
guesses"): a new guard or a new command is a builder of its own, and a brief of more than one job names the order and where to
stop. The day's figures: one of about fifteen builders reached the cap (the pool task, 307k, three jobs of that size) and one
ended at 296k (two), the rest at 122k to 174k - about 7% against the 28% before sizing; the two additions are a judgment from
those two cases, labeled GUESS, and trial 457 re-measures the rate. The cap's guard and constant are unchanged. The audit entries are
`docs/process/audits/builder-brief-sizing.md` (new) and `docs/process/audits/builders-context-cap.md` (its measurement brought up to these
figures). **Falsifier:** over a week of builders briefed under the rule, measured by the M1 method, the handoff rate not
falling below about one in five (it was 28%) - then sizing the brief is not the lever, and the task's own size or the cap is
looked at again.

**Amended 2026-11-27: a wrap-up band** (451 T417, T352). The GM: *"Does it make sense to enforce such an abrupt cutoff?  Like I
understand wanting to hand off to a new builder, but if our builders are prevented from even finishing their handoff, then is
that really the most efficient thing to do?"* The cap's figures above priced NEW work against a fresh builder; none looked at a
builder with a few mechanical commands left. The night's three cases, of about 35 builders: T315's (308k) could not dispatch its
plan review's second round and T325's (310k) could not run `make plan-delta`, `make claims-triage` or file the task it had found -
in both the coordinating session ran those steps - while T359's closing half (311k) had two code fixes owed, which a fresh builder
rightly took. So from the cap to a ceiling, `WRAP_UP_CEILING_TOKENS` (340k, a GUESS knob), a builder may run only its stop point's
own steps - `make decide`, `plan-delta`, `plan-verdict`, `claims-triage`, `claims-owed`, `task-add`, `task-withdraw`,
`builder-checks`, `git status` and `git diff`, a read, the one plan review's dispatch, and its handoff's Write - each recorded as
the guard's `wrap-up` rule; code and any other dispatch stay refused, the refusal saying what is left; past the ceiling the guard
is as before. The handoff's exit also takes the file the builder's brief names (`<task>-build.md`, `done-pending-<task>.md`), which
it refused before (T352). Still the cap at 300k: the band is for finishing, never for new work. **What would reopen it:** a builder
in the band spending more than a few turns there (the guard log's `wrap-up` passes, counted by agent), or a fresh builder
measured cheaper than the band for the same remaining steps; either is `docs/process/audits/builders-context-cap.md`'s second falsifier.

### Two code builders at once, in reused worktrees; three or four only for work that compiles nothing (decided 2026-11-26)

**Question.** How many builders run at once, each in its own worktree, landings still one at a time through main (the talk's
items 1-5 and 7)?

**Decided, and to be re-measured** - two code builders at once is what was measured to shorten total time, in worktrees
that are REUSED so their build caches are warm. The reuse is now the tooling's (451 T285): `make builder-tree` hands a builder a tree of the standing pool (`/diagram/.worktrees/b<N>` since 463's cutover; the session clone's, history), `make land` frees it with its cache in place, and a guard refuses a hand-made worktree and the removal of a pool tree or its cache. Two is NOT a memory cap (three fit; below) and not the conclusion: the GM,
2026-11-26, *"wouldn't it be better to address that with some synchronization rather than pre-emptively limiting builders just
in case?"* - so the count is re-measured at three and four once the warm pool (451 T285) and the build slot (451 T284) are in,
and the number recorded then is the largest that still shortens total time. Both halves of the
pre-approval's condition are measured: total time (below) and peak memory under a margin (the memory paragraph below). Three or four
at once only for batches that compile nothing (comment and doc edits, page work) is the arrangement beside it. The session
first recorded that second rule as outside the pre-approval; the GM, 2026-11-26: *"I thought I already pre-approved whatever number and arrangement of parallel builders our measurements support."* So the
arrangement is covered too, as far as the measurements support it - and for three or four they support it only weakly: on
2026-11-26 the comment batches ran three and four at once for 52 wall minutes with nothing failing and 2.44 tasks landed per
wall hour (three and four together, against 2.02 at two), on work not comparable to code tasks, with memory unsampled. It
stands on that, with its own falsifier below. Items 2-5 and 7 (a landing,
a claims round, a page session or a plan review beside the next build) were run this way through the night and are covered
by the same default; none has a measurement of its own. The GM, 2026-11-25: *"Yes I pre-approve the items in
the table above, so that you can close them out after implementing whatever the measurements say make sense."* (items 1-5 and
7 as pre-approved: the standard count is the largest that the 1-4 test shows still shortens total time with peak memory under
a margin).

**Reasoning.** Two is the largest count the data supports, and only weakly: tasks landed per wall hour rose from 1.71 with one
builder to 2.02 with two (1.18x), while pace per builder was between level and 1.6x depending on the measure. Most of what a
builder lost at two was not the second builder but its fresh worktree - 21 of 22 code builders at two ran in a new, cold tree
against 1 of 16 at one - and contention itself was about 1.2x on a later closing-checks run. So the lever beside the count is
the warm tree. Three and four were not tested on comparable work (52 wall minutes, 8 of 10 builders on comment or doc edits),
so they are allowed only where nothing compiles. Memory is the unmeasured half of the pre-approval's condition: the container's
limit is 10 GiB with no swap (cgroup `memory.max`; `free` shows the host's 15 GB), `memory.peak` has touched it at some time in
30 hours with no OOM kill, and the peak during the 3- and 4-at-once runs was not recorded. Alternatives weighed: one at a time
(the queue is the cost: 385 of a day's minutes waiting on builders, the agenda's context) and three code builders as the
standard (untested, and unsafe to adopt blind against a 10 GiB limit).

**How it was measured.** 2026-11-26, read-only, over this session's builder dispatches from 2026-11-25 12:00 to 2026-11-26
06:10 UTC, each builder's concurrency taken from the other builders alive across its life, with the make targets' spans from the
guard's event log: `python3 docs/records/measurements/2026-11-26/builder-count/m1-concurrency.py -v` (the table and caveats:
`m1-results.md` beside it). Under load at two: hook suites 1.67x, rust lint 2.3x, rust test and coverage runs 1.27x; a
builder worktree's first closing-checks run 142 s against 62 s (one builder) and 76 s (two) for a later run. Caveats: small
groups; tasks differ in size; the one-builder baseline is 8 landings; both code builders at three ran a different model from
every builder at one; one builder alone in a fresh tree against one in a warm tree (the control that separates cold cache from
contention) was not run.

Memory, measured 2026-11-26 12:39-13:19 UTC with two code builders compiling and testing the guard crate (451 T268 and
T272) and a landing's gate beside them for part of it, sampled every 10 s from the container's cgroup (236 samples,
`docs/records/measurements/2026-11-26/builder-count/mem-samples-two-builders.log`): anonymous memory median 1.9 GiB, 95th percentile
5.7, peak 6.3 GiB against the 10 GiB limit - no sample over the 7 GiB margin, no OOM kill, 4.4 s of memory stall in 40
minutes; `memory.current` reached 9.5 GiB, which is page cache and is given back. Load median 32 and peak 67 on 22 cores. Three
code builders were then run the same day (13:37-14:27 UTC; 451 T269, T270 and T271, each cold-compiling in a fresh worktree,
two landings' gates beside them; 292 samples, `mem-samples-three-builders.log` beside the other): anonymous memory median 2.5
GiB, peak 6.4 GiB - the same peak as two, no sample over 7, no OOM kill, 6.1 s of memory stall. The session had first
concluded, without running it, that a third builder would pass the margin; the run says otherwise: the peak follows how many
heavy compiles coincide, not the number of builders. Checked 2026-11-26 from `memory.stat` that anonymous is the in-use figure
here: shmem 0 (`/tmp` is on disk), unreclaimable slab 0; the rest of `memory.current` is page cache, which is given back.
What three builders do cost is PROCESSOR: load median 42 and peak 94 on 22 cores, up to 46 compilers at once, and a first
closing-checks run of 14 to 30 minutes in those cold trees (about a minute warm and alone).

ROUND ONE, three builders in WARM pool trees, one tier of checking, no build slot (2026-11-26, 451 T281, T284 and T295;
`mem-samples-round1-three-warm.log` beside the others, one sample every 10 s, 317 samples 15:43-16:36 UTC): over the 190
samples to 16:15, while all three builders were alive, anonymous memory median 1.1 GiB and peak 3.9 GiB, load median 16.0 and
peak 52.2, at most 22 compilers at once, no OOM kill, 15 s of memory stall; over the whole file the load median is 13.8 and
the anonymous median 1.0. A builder's first closing-checks run took 191 to 531 s and its final one 55 to 74 s. Against the
cold run above, warm trees roughly halved memory and load.

The build slot (451 T284, 2026-11-26; audited as `docs/process/audits/build-slot.md`). What coincides at those peaks was then read from
the same samples joined with the checks' `Phase` lines (`docs/records/measurements/2026-11-26/builder-count/slot-coincide.py`): all
twelve of the highest memory samples and seven of the eight highest compiler counts fell where all three trees were in a
COVERAGE BUILD at once, the machine ran three compiling steps at once for 1,396 of the run's 2,602 s, and one tree's own closing
checks never ran two compiling cargo calls at once. So each cargo call of the checks that compiles (a coverage build, a test
build, a `cargo test`, clippy, a stage's `cargo run`; not `cargo fmt`) now holds one of `L7R_BUILD_SLOTS` machine-wide slots
(`rust/gate/crates/rustc/src/rustc/slot.rs`: a `flock` under `~/.cache/l7r-build-slots/`, freed when its holder dies, no
daemon), a builder's checks and a landing's gate alike, and a wait is booked by `make task-time` as `waiting on a build slot`.
The count is 2, a GUESS: the third coinciding compile is the measured peak and added load, not throughput, on 22 cores. Chosen by
the building session under the GM's words above; not yet measured is whether it shortens three builders' closing checks, which
is the re-measurement this entry owes at three and four builders (falsifier: slot waits plus compile exceeding the unslotted
compile minutes, or closing checks at three builders no faster with it than at `L7R_BUILD_SLOTS=0`). Not covered: the wrapper's
own tool build and a hook suite's guard build, which were not at the peaks (at most 2.6 GiB and 13 compilers where no check's
phase ran).

The small lane (451 T347, 2026-11-26; the same audit). A test build the checks can tell compiles its crate alone - its
dependencies' files and their times unmoved since the same build last passed in that target directory - takes a lane of its
own, `L7R_BUILD_SLOTS_SMALL` wide (1, a GUESS: 0.19 to 1.42 GiB a build against the 1.6 GiB left beside two wide builds), and
never a wide slot: with both wide slots held it waited 60 s before and 1 to 2 ms after
(`docs/records/measurements/2026-11-26/small-build-memory/lane-results.md`). Chosen by the building session; the day's `waiting on a
build slot` minutes with the lane live are not yet read.

**What followed.** `scripts/container/builder-brief.md`'s SIZING paragraph names the count; the frictions of running several
were fixed by 451 T245-T247 and T252-T257, with T271 (shared scratch and plan-review bundle directory) open. 451 T274 keeps the sampler as
tooling (the first run was a hand-started loop): every `make builder-tree` starts the repository's one sampler (its pid file in the git common directory) where none runs, and
`make sampler-report` gives a window's figures by the count of pool trees held (`docs/process/audits/memory-sampler.md`). The audit entry is
`docs/process/audits/parallel-builder-count.md`. **Falsifiers:** down to one - over the next 20 code tasks at two in warm trees, tasks
landed per wall hour at or under 1.71, or a later closing-checks run over 1.5x its one-builder median; up to three - a planned
run of six or more compile tasks at three landing more per wall hour than at two, pace per 10k output tokens within 15% of the
pace at two, and anonymous memory's peak at or under 7 GiB of the 10; three or four on non-compiling work - the next such
batch, sampled (451 T274), passing 7 GiB anonymous or landing no more per wall hour than two at once.

### A free pool tree is not left idle: the builders' queue is a file code reads, and a Stop over a free tree and a READY task is refused (decided 2026-11-27)

**Question.** The session kept three builders rolling by hand, a freed tree handed straight to the next task from a prose
queue (`queue.md`). Should the tooling keep the pool full, and how, when a Stop-time nudge of exactly this kind was retired
four days earlier (451 T183)?

**Decided** - built as 451 T313 with T395 and the first half of T297 (audited as `docs/process/audits/pool-idle-queue.md`). The GM,
2026-11-26: *"what you are doing sounds like something that we want our tooling to actually enforce. Because otherwise you
just have to remember to keep our tasks in flight"*. The queue is `specs/<feature>/queue.txt`, one dispatch a line, each
state computed and never typed (`rust/guard/shared/src/builder_queue.rs`); `make queue` lists it, `make builder-next` and
`make builder-done`'s first step name the next READY entry (the scheduling policy's pick, `docs/settings/builder-policy.txt`, 461 T82, FR-011: a `SCHED_OK: <the pick's name> <ground>` line passes it over, and `make builder-brief` refuses a departure from it) whose crates and files overlap no task holding a tree, with its
`make builder-brief` command; and the coordinating session's Stop is refused while a pool tree stands free, fewer than
`L7R_BUILDERS` trees are held and such an entry exists (`rust/guard/src/guards/pool_idle_hooks.rs`), its escape a line of the
final message that starts `POOL_IDLE_OK: <reason>`.

**Measurement** (2026-11-27, read-only over the session's transcript and the 451 event log;
`docs/records/measurements/2026-11-27/tree-idle/results.md`, `tree-idle.py` the method): from 2026-11-26T17:00Z to 2026-11-27T01:00Z
the three warm pool trees stood idle 336 of 1,440 tree-minutes (23%) with the queue never short - 170 with the session in
its own turn, 105 with a landing running, 46 with the session stopped, its turn ended. This is the BEFORE figure only: the
mechanism is not measured running, and the same table over a like window is 451 T401's.

**This reverses a retirement, and why the later words govern.** 451 T88's rolling-dispatch Stop block ("a builder slot is
free") was retired by 451 T183 (D10) on the GM's 2026-11-23 question whether such hooks were the right approach against a
check that "does nothing and adds nothing to the context if we are still active", after 23 of the session's turns since 14:42
that day were spent only answering such blocks. The GM's words on T313 are three days later and ask for the enforcement by
name. What is different this time: T88's block read the transcript and fired whenever a slot was free and a task was open,
which under a ruling that held new work was every Stop; this one fires only where a tree is free AND the written queue holds
an entry that is READY (waiting on no task, no carry and not on the GM - a held queue is written `waits=GM`, once, in the
file) AND that entry overlaps nothing in flight, and it names the one command that ends the block. Where the session means
the tree to stay free it says so in one line, recorded.

**Deliberately thin.** The GM is weighing whether the primary session becomes a pure orchestrator. The guard therefore holds
no state and reads nothing of its own: all it judges is one function of the queue module, which the gate's commands read too,
so where the coordination moves the rule moves with the queue.

**The count.** `L7R_BUILDERS` defaults to 3, the three warm trees the session ran on 2026-11-26 - a GUESS knob, not a ruling
on "Two code builders at once" above, which stands as decided and "to be re-measured" at three and four. The guard keeps
whatever count is set; it settles none.

**Accepted limitations**, chosen by T313's builders (the audit entry has each with its cost): an entry is told built by the
`make builder-done` line that NAMES it (`ENTRY=` from `make builder-next`, logged by `make builder-brief`), a done line naming
none counted as before - T416's misfires, built here after the plan review's first round; the next entry is an open performance
task's first (FR-013), then the queue's order; a carry finished by hand
reads as waiting until the next `make builder-done`; a held tree whose task the queue does not list is named and holds
nothing back. Unbuilt of T313's line: the second tier's gate proposed at trial 458's threshold (451 T415), and the overlap
named at a handout made by hand (451 T408).

**Falsifiers** (GUESS knobs, both; either reopens it): the tree-idle table over a like window still showing the three warm
trees idle more than 15%; or `POOL_IDLE_OK` written on more than 1 in 5 of the coordinating session's Stops of a day
(`make guard-log GUARD=pool-idle` against the day's Stops) - the sign that the block is being answered and not acted on,
which is what retired T88's. A decision that the primary session only orchestrates reopens where the rule lives, not the queue.

### make task-time's lane booking reads its tagged lines once (adopted 2026-12-02, 472 T26)

472 T10's callgrind profile of `make task-time` put 14.2 G of its 50.5 G instructions in one collect: `book::lane::book` scanned
every line of the read-back for each lane run, twice a report (366 calls, 52.5 M SipHash lookups). Indexing the tagged lines by
their tag once (`rust/gate/crates/measure/src/measure/task_time/book/lane.rs`) cut the whole run from 52,352,442,951 to
38,061,343,508 instructions (-27.3%), `hash_one` from 12.20 G to 2.51 G and `gathered::booked` from 23.35 G to 8.94 G, with
`lane::book` gone from the top 40 (`make callgrind CMD="measure task-time --root . --since 2026-11-27T02:00Z --until
2026-11-27T05:00Z --back 6h"`, REF 20d3dbf69d then the change, back to back, 2026-12-02;
docs/records/measurements/2026-12-02/callgrind-472-t26-task-time/). The two reports differ only in the pool's settled builder count (4,
then 5), a live setting another session changed between the runs. The other levers T26's line named - a cheaper hasher (FxHash) on
the events' maps - were not taken: with this scan gone, `hash_one` is 6.6% of the run, and the largest share left is the
transcripts' reading (`read_subagents`, 10.97 G in the change's own profile,
`docs/records/measurements/2026-12-02/callgrind-472-t26-task-time/4270dd7143/inclusive.txt`). Reopens if a later profile shows the hashing back above a fifth of the run.

### make task-time's batch listings and pool holds are read once (adopted 2026-12-02, 472 T29)

472 T26's profile of `make task-time` put 3.74 G of its 38.06 G instructions in `book::tier::Batch::listed`, called from
`Ix::tiered` for every run and agent over every batch's tasks, and 2.90 G in `held::retask`, which scanned every pool hold, with a
`format!` per hold of the line's tree, for each `Phase` line. Indexing the batches' listings by (feature number, task) once
(`tier::listings`, kept on `Ix`) and the holds by tree once (`rust/gate/crates/measure/src/measure/task_time/held.rs`) cut the
whole run from 38,218,154,101 to 32,536,909,175 instructions (-14.9%): `Ix::tiered` from 3.92 G to 0.13 G inclusive, `retask`
from 2.95 G to 1.04 G, the listings' build 2.3 M; the two reports are byte-identical (output sha256 21985e537d...)
(`make callgrind CMD="measure task-time --root . --since 2026-11-27T02:00Z --until 2026-11-27T05:00Z --back 6h"`, REF 66981284ad
then the change as an unreferenced commit object db1ef7eb18, back to back, JOBS=2, 2026-12-02;
docs/records/measurements/2026-12-02/callgrind-472-t29-task-time/). `Batch::listed` stays for its other callers (`top.rs`,
`progress.rs`), each a scan per landed task, not per run. Reopens if a later profile shows `retask` (now mostly its per-line
`clone` and `t0` reads) above a tenth of the run.

### The direct route lands over a batch awaiting its fix-up; the fix-up is folded, not waited for (decided 2026-12-02, 468 T61)

On 2026-12-02 the correctness tier's direct route of a `[blocking]` hand-in (check-592, -602, -605, -611, -619: 474 T28, 468 T57,
463 T122, 463 T125, 474 T34) put `develop` on main while the develop-to-main batch before it awaited its fix-up, and the lane ended
that batch as superseded within 3 s (lane-75, -78, -79, -80, -83; `.git/l7r-lane/lane.jsonl`). Each fix-up had been asked 8 to 21
minutes before (03:05:57Z to 03:27:20Z, 04:00:07Z to 04:17:07Z, 04:21:51Z to 04:32:51Z, 04:40:25Z to 04:48:16Z, 05:01:30Z to
05:11:51Z), and the batches' gates ran 13.7 to 15.5 minutes (lane-73, -84, -85 `beside` lines). DECIDED: the route does not wait.
Waiting would hold a blocking hand-in for the fix-up's rest and one more gate - about 20 to 35 minutes on those figures - and three
of the five blocking hand-ins were themselves the carries of the batch before, so a carry would wait on the batch whose fix-up it
follows: the bootstrap deadlock 468 T44 was built against, and against the GM's words that file the route ("this is blocking
EVERYTHING", 461 T232). What the supersession cost is answered by 468 T58's fold: the superseded fix-up's reds join the next fix-up
the lane asks, and a commit its builder handed in is parked and named as that builder's head start
(`rust/gate/crates/lane/src/runner/run/fixup/fold.rs`). The cost kept: the superseded builder's work is redone from that head start,
and the batch's non-blocking changes reach main ungated by its `make done`, as the route's module doc already accepts. Declined:
waiting for an open fix-up's arrival (the delay above); landing only up to the blocking commit (a commit no check ran alone,
`snapshot/direct.rs`'s doc). Reopens if a superseded fix-up's reds are not answered by the next fix-up (the fold missing them), or
if a fix-up builder's head start is lost twice in ten supersessions.

## What counts as a regression in the regression rate (471 T18, decided by the coordinating session, 2026-12-02)

The GM asked for the ratio of new defects filed to tasks landed as a process metric, warning that "like all metrics it can be
misleading and gamed in unhealthy ways if we're not careful" (2026-12-02). Measured by hand for 2026-12-01 19:00Z to 12-02 05:00Z:
8 regressions among 94 filed, against 175 closed (about 1 in 22). 471 T15's builder found no reliable text rule telling a regression
apart in a task title. DECIDED: a `REGRESSES=<commit or task>` tag at `make task-add`, and beside it a cross-check against
under-tagging - the `[bugfix]` lines filed in the window that name a commit sha landed in the same window, counted apart and listed
when untagged; lines neither rule classifies are listed as unclassified, never dropped. Declined: a title-text heuristic alone (no
rule separates a regression from a pre-existing defect found nearby); the tag alone (lowered by leaving it off, the gaming the GM
warned of). Reopens if the untagged sha-named count runs above the tagged count for a week, or the unclassified list exceeds a fifth
of the filed.

### For the process reviewer: kinds of new task, counted apart - four examples, the reviewer's own categories (the GM, 2026-12-05)

The GM, 2026-12-05 (dictated), for the process reviewer's notes: "oftentimes, we will have a feature or a set of tasks within
a feature where one or more of the initial tasks is to perform an assessment or a review or take some measurements or do some
design work or gather requirements or whatever it is in order to be able to file a bunch of other tasks. so anytime that
happens, we're gonna find ourselves in a situation where we completed one task and then we opened 10, or sometimes more than
that. sometimes we complete a task and then file a new feature that has 50 tasks already filed." ... "if we make five bug
fixes, and in the course of making those five bug fixes, we realize as part of landing on main that we introduced two new
bugs, then that is an important ratio to understand. but that is different from us fixing five bugs and then having a linting
error. And that situation, as well as the other one, are different from us fixing five bugs and then realizing that there is
another bug that was already present that we had never noticed. and all of those situations are extremely categorically
different from fixing five bugs as the initial part of a feature and then as the initial part of that same feature, filing 10
more tasks that the feature had asked to be filed once we were at the appropriate place for it. So we should make sure that
whatever measurements we're taking or metrics that we are using to decide what is us doing well versus doing poorly kind of
recognizes the inherent differences between these things."

The GM, the same afternoon: "To be clear, I am NOT saying those are the ONLY categories - those were examples. The process
reviewer might need to periodically assess the categories for itself, including when creating them in the first place!" So
the four below are his EXAMPLES, not a fixed list: the reviewer sets its categories itself when it first builds its metrics,
and reassesses them periodically.

The four examples, and what tells them apart today:
1. **A regression**: a defect a change we landed introduced. The `[regresses: <ref>]` tag and its cross-check above (471 T18)
   already count it apart.
2. **A landing finding of no defect**: a lint, a wording or a format red met at the gate or a tier review and mended in a
   fix-up. Most never become a task (468 T152 refuses a trivial filing), but a carried review finding does (468 T178, T192,
   T195 and T196 are tier-review findings, a mix of this kind and the first).
3. **A pre-existing defect found nearby**: present before the change, never noticed (463 T180-T186, old "clone" wording that
   step 10's builders found). Nothing marks it yet.
4. **A planned filing**: tasks a feature asked to be filed once an assessment, measurement, design or earlier step reached
   the right place, e.g. 463 T034-T036 (write steps 11-13's tasks; step 11 alone is about 68 units) or a feature filed with
   its tasks. Nothing marks it yet, so today's opened-against-closed counts treat it as growth.

So the open-against-closed ratio this session has quoted (2026-12-05: 463, 18 open at the day's start, 13 closed, 9 filed and
still open) mixes all four. What would change it: the process reviewer's metrics, which this entry hands it; a task to tag the
third and fourth kinds at `make task-add` (as REGRESSES= tags the first) is the reviewer's to file or decline.

## The memory line reserves less than the runners' whole peaks; the count is not the peak's lever (470 T40, decided by the measuring session, 2026-12-02)

Memguard killed the correctness tier's runner twice on 2026-12-02. The first kill came at 01:40Z, at 9.53 GiB shared on the
sampler. The second came at 08:43Z, at 9.78 GiB, with 5 trees, the tier's run and lane-87's gate. 470 T38 then reserved 1.6e9
bytes under the 6.00 GiB handout line for each runner. That puts the line at 3.02 GiB with both idle.

The samples from 2026-12-01 to 12-02 were measured in `docs/records/measurements/2026-12-02/470-t40-mem-peaks/results.md` (its
`peaks.py`, `out.txt`). Each figure is over an idle floor of 2.48 GiB:

| party | p99 | max |
|---|---|---|
| one builder | 2.07 | 4.56 (unattributed) |
| the tier's run alone | 2.93 | 3.29 (1.68 of it the runner process) |
| the lane gate alone | 3.79 | 4.28 |
| both runs together | 4.14 | 4.18 |

The worst coincident sum was 9.78 GiB. The highest sample without a memory stall was 9.33 GiB.

**N.** No builder count fits under 9.3 GiB on the strict sum of peaks: 2.48 + 3.29 + 4.28 is 10.05 with no builder at all. The
runners as measured together leave room for 1 builder. The observed maxima allow 2: counts 0 to 2 never passed 9.3, while 3
reached 9.74.

**The count is a weak lever.** A held tree adds a 0.2 to 0.3 GiB median, and the peaks are not monotone in the count: 4 trees
reached 8.32 GiB and 6 reached 7.67. Both kill bursts were 20-22 rustc with 4 cargo at once, past the 2 wide and 1 small build
slots, and rose from about 6 GiB to the kill within 86 to 96 s. That is faster than any step-down window.

**DECIDED.**

- **The reserve.** `RESERVE_BYTES` goes to about 0.97e9 bytes (0.9 GiB) each, which puts the line at 4.20 GiB with both runners
  idle. The trailing 180 s then read past the line on 0.9% / 2.1% of samples at 2 / 3 trees, against T38's 25.6% / 30.6%, which
  steps the count toward 1. The runners' compile peaks share the builders' slots, so reserving them whole on top counts them
  twice. Filed as 470 T41, since this measurement changes no source.
- **The other knobs.** `REFUSE_FRAC` stays at 0.6 and `MEM_LINE_DOWN_S` at 180 s.
- **The peak's own levers.** These are filed as 470 T42 (the compiles that run outside the slots at the bursts) and 470 T43 (the
  tier runner's resident growth, 1.25 to 1.68 GiB over its life).

**Declined.**

- **The literal sum of peaks as the rule.** It allows no builder at all.
- **Raising `REFUSE_FRAC` instead of lowering R.** It is shared with the handout's refusal.
- **A shorter `MEM_LINE_DOWN_S`.** The bursts are under 100 s, and a window short enough to catch them would chase every compile.

**Reopens** if a kill comes with 2 or fewer trees held and the reserve at 0.97e9, or if 470 T42 lands and a burst past the slots
still reaches 9.3 GiB. 470 T100 (2026-12-04) found no burst past the slots in 32.6 h, the peak 8.50 GiB, every holder slotted
(its entry below).

## The workspace coverage build is the one holder past the wide slot's budget; the slot count stays (470 T45, decided by the measuring session, 2026-12-02)

470 T42 found that at the 08:42Z kill every recorded compile held a slot, so T45 measured each build-slot holder kind's memory
against `slot.rs`'s 2.0 GiB a wide build before any further slot or builder-count change. The record is
`docs/records/measurements/2026-12-02/470-t45-holder-peaks/results.md` (its `holders.py`, `out.txt`). It covers 3,939 holds of 20 s or
more, 2026-12-01T02:37Z to 12-02T10:2xZ, from the `Phase` lines against the sampler's `shared.used`. Each figure is the GiB a
hold added over the 30 s before it, with no other wide holder beside it:

| holder | p90 | max |
|---|---|---|
| the workspace coverage build (`cover.rs` `build()`, 10 to 30 crates at `-j` 22) | 4.85-5.23 | 4.85-5.23 (median 3.3-4.7; a build of 10 or more crates adds 0.5 to 5.2) |
| every other wide kind (tool, test, small coverage builds, pre-warm) | 1.18-1.90 | 1.53-2.69 |
| unslotted test runs, coverage runs, hooks suites (mean, OLS) | - | -0.01 to 0.09 |

The workspace coverage build is live in 3% of the samples, but in 7 of the 8 at or past 9.3 GiB and 16 of the 17 at or past 8.6.
It was the only wide holder at 19:27Z on 12-01 (9.74 GiB). It held a wide slot through the 08:42Z kill (9.78), beside t269's test
build. The 01:40Z kill (9.53) had no coverage build, and 12 to 19 of its rustc have no line: a killed holder writes none.

**DECIDED.**

- **The lever.** A coverage build of 10 or more crates takes both wide slots and runs at `-j 10` (GUESS knobs, from 0.24-0.29 GiB a
  concurrent rustc). Priced worst sum: the 4.5 GiB base under the bursts + 2.9 + the small lane's 1.42 = 8.8 GiB. Filed as 470 T48,
  since this measurement changes no source; a killed holder's missing line as T49, the script as a `measure` subcommand as T50.
- **The slot count stays at 2 wide and 1 small.** Every other wide kind's 90th percentile fits 2.0 GiB, and two are CPU-limited
  (461 T249). Without a coverage build the highest sample with its holders recorded is 8.60 GiB.
- **`slot.rs`'s budget is restated** on the measured base: 4.5 GiB under the bursts (T40's 2.48 floor, the tier runner's 1.6, and
  0.2-0.3 a tree), not 1.4 GiB of sessions. The base's next lever is 470 T43.
- **The builder count is not the lever** (as T40 found).

**Declined.**

- **Both wide slots for the coverage build with `-j` left at 22.** 4.5 + 5.23 + 1.42 = 11.2 GiB. The 12-01 19:27Z sample, with
  the coverage build the only wide holder, reached 9.74.
- **`-j 6` in one wide slot.** 10.3 GiB at the other kinds' maxima, 9.5 at their 90th percentiles.
- **One wide slot.** It halves compile throughput, and the coverage build alone still reaches 9.7.
- **A 1.69 GiB wide budget, which caps every wide build.** It makes every build pay for one kind.

**Reopens** if, after the lever lands, a rerun of `holders.py` shows the workspace build past 3.0 GiB, or a sample past 9.3 GiB
with none live.

## The build-slot line moves to 6.0; reading only builder-caused waits waits on a live holder census (470 T65, decided by its builder, 2026-12-02)

470 T62 gave each step down back on its own reading, but it barely moved the mean builder count (2.24 to 2.34). The reason is that
`SLOT_LINE` (3.0 wait minutes a tree-hour, a GUESS from 461 T244) sits under the floor's own reading. With 2 pool trees held, the
median reading was 3.9, over the line in 54% of 615 samples; with 3 trees it was 5.2. The record is
`docs/records/measurements/2026-12-02/470-t65-slot-line/results.md` (its `replay.py`, `bycount.py`, `mem.py` and their `.out` files). It
replays 470 T62's rules over 2026-12-02 00:00-13:38Z (4,628 samples) for each option.

While builders waited, 37% of the waiting was on slots held by the correctness tier (20%), the lane (13%) and the coordinator's
clone (5%). No step down frees those.

The mean stepped count for each option, from the recorded readings (in brackets, with the readings scaled to the replayed count):

| option | mean count |
|---|---|
| the line at 3.0 | 2.34 (2.33) |
| 3.9 | 2.42 (2.35) |
| builder-caused waits at 3.0 | 2.58 (2.58) |
| 5.2 | 2.69 (2.63) |
| an hour's falsifier | 2.71 (2.71) |
| **6.0** | **2.94 (2.80)** |
| builder-caused at 3.9 | 3.00 (2.78) |
| 6.7 | 3.07 (2.93) |
| no slot down | 3.46 (3.34) |

**DECIDED.**

- **`SLOT_LINE` goes to 6.0**: a builder waiting 10% of its time, where 3.0 meant 5%. It is still a GUESS knob. It sits just
  above the 3-tree median (5.2), so the slot reading no longer holds the count at the floor on waits a step cannot remove.
- **It is about the builder-caused line restated on all waits.** At 2 to 4 trees, other builders caused 0.49 to 0.59 of the
  reading, so 3.0 builder-caused is about 5 to 6 overall.
- **The down and the mirrored up both read the new line.** No other knob moves.
- **Memory is unchanged.** The compiles are bounded by the slots (2 wide, 1 small), priced at 8.8 GiB worst after 470 T48. A
  tree adds 0.2 to 0.3 GiB (470 T40). The memory downs are first in `Reason::ALL` and step the count whatever the slot line
  says; in the replay at 6.0 they fired 5 times (7 modeled), against 2.
- **Every sample past 9.3 GiB on 12-01..02 had the workspace coverage build live.** That is T48's lever.
- **Found: the count does not hold the trees.** At a stepped count of 2, the pool held 3.9 trees on the mean (6,793 samples,
  12-01..02), the most of any count. Filed as 470 T66.

**Declined.**

- **Builder-caused waits only, at 3.0 (2.58), or at 3.9 (3.00 static, 2.78 modeled).** The sampler would have to know who held
  the slots during each wait. A hold's `Phase` line is written at its end, so a hold still running at the sample is unseen (470
  T49's gap). A live `/proc/locks` census of the slot files would be a new reader of its own, and 6.0 prices as well.
- **The hour's falsifier as a rule (2.71).** It hunts: 39 steps in 13.6 h. And the step down held up on the record: the reading
  an hour after was lower for 8 of 11 slot steps (12-01..02).
- **No slot down (3.46).** It drops the one guard against the 12-01 21:27-21:57Z saturation, when the readings ran 24 to 48.
- **3.9 (2.42).** It is the floor's median, so the floor is still over it half the time.

**Reopens** if the falsifier's slot clause fires at 6.0 (a slot step whose reading an hour later is no lower), or if hand-ins a
clock hour at 3 or 4 builders are no better than at 2. Builder-caused waits come back when 470 T49's start marks land.

## The stepped builder count bounds the trees held, at the handout (470 T66, decided by its builder, 2026-12-02)

At a stepped count of 2 the pool held 3.9 trees (470 T65). The cause was not the three paths the brief named. The handout never
read the count: `make builder-tree` refused only a NEW tree past the pool's cap (the recorded count, never lowered), so a free
warm tree went out whatever the step. `make builder-next`'s "N of M builders in flight" and the Stop guard's idle rule read the
count; nothing held a handout to it. The record is `docs/records/measurements/2026-12-02/470-t66-held-vs-count/results.md` (`replay.py`
over the pool's log, `replay.out`): 2026-12-01..02, 478 takes.

- 325 takes (68%) found the builders' trees held at or past the count the handout read: 150 ordinary, 137 on `SCHED_OK`, 34
  repairs or fix-ups, 2 measurements, 2 with no brief. 311 of them read a count of 2.
- No tree stayed held past its hand-in: 1,016 `done` lines, each released the same second.
- Trees held, time-weighted, at a count of 2: 3.90 (19.7 h); at 3: 3.80 (12.1 h).

**DECIDED.**

- **The count bounds trees held, not builds running.** Every reading that steps it (memory, process slots, host io, another
  container, build-slot waits) is caused by builders at work, and a builder at work is a tree held. Builds running are already
  bounded where they start, by the build slots and the memory line (470 T25, T38). The handout is the one place to say no
  without stopping work.
- **A new tree is refused while the builders' trees held are at or past the count** (`builder_tree/count.rs`), a free warm one
  too, with a `count-refused` line on the pool's log. A tree the tasks hold is handed back. A builder in flight keeps its tree:
  a step down is a builder fewer from the next handout, never a builder stopped.
- **A repair or fix-up the lane owes takes a tree past the count**, read as 470 T28's yield reads it (`repairs::offer`).
- **`SCHED_OK` and measurements are counted.** `SCHED_OK` departs from the policy's pick, not from the count; a measurement
  holds a tree and may build.
- **No escape.** The count steps back up by itself, a hand-in frees a tree, and `make builders-set` is the recorded count's
  door.

Replayed under the rule, each deferred take keeping its hold's length: trees held at count 2 go from 3.90 to 2.13, at 3 from
3.80 to 2.96, all hours from 3.01 to 2.11. The 369 deferred takes wait a median 600 minutes in that replay. This is an upper
bound and not a forecast: it keeps every hold's length, but a hold at fewer builders waits less on slots, and a session at the
count briefs nothing new rather than queueing.

**Declined.**

- **Bounding builds running** (a per-builder build gate on the stepped count). The slots already bound concurrent compiles at
  2 wide and 1 small, and a gate inside a builder's run would hold a builder mid-task, which is the waiting a step down exists
  to remove.
- **Lowering the pool's cap with the step.** It would drop no warm tree, but it would refuse only cold trees, which is the bug.
- **Exempting `SCHED_OK` briefs.** They were 137 of the 325 takes past the count.

**Reopens** if hand-ins a clock hour fall at the count against 470 T65's 2-builder figure, or if a lane repair waits on the count.

## make hooks-changed keeps a shared module's direct readers; the closure is declined (467 T49, decided by its builder, 2026-12-02)

467 T38 made a changed shared module (`rust/guard/shared/src/<m>`) select the guards whose own module reads `m` directly
(`rust/guard/src/suite_tools/deps/own/readers.rs`), leaving a guard that reaches `m` only through another shared module to the crates'
tests and the develop-to-main promotion's full `make hooks-test`. T49 asked whether a regression ever slipped through such an indirect
reader before widening. MEASURED 2026-12-02 over the lane's `l7r-lane/lane.jsonl` (every batch `run` event, its `red` list) and
`l7r-hooks-failed/`: of 115 promotion runs since 461 T182 started the tier (2026-11-29 05:09Z), 9 of them since T38 landed
(2026-12-01 23:38Z), five were red in a hook suite and none of those was a guard module's suite: `l7r-gate.sh` (lane-25, 28, 29: the
gate binary's freshness), `l7r-guard.sh` (lane-30: the detached build's 0.3 s timing) and `sync-with-main.sh` (lane-31: a lock). The
correctness tier's own `hooks-changed` was red 39 times, each caught before develop. Over the 16 shared modules changed on develop
since T38 (`git diff --name-only aeea20dc6b develop -- rust/guard/shared/src`), the closure over the shared modules' own reads makes
40 to 57 of the 57 modules under the guards' directories indirect-only readers for 12 of them (`builder_auto` and `lane_log` 57, `tree`
and `shape` 40; `tool` 31, `layout` 29; method: `readers.rs`'s pattern over each guard's module and each shared module, closed over),
reproducing T38's 55 of 60: widening is the full run. DECIDED: no change, direct readers only; zero slips in 115 promotions against
a selection that would run every suite. Declined: the closure (the full run this tier exists to avoid); depth 1 without `protocol`,
`log` and `session` (23 to 44 guards, T38's figure, and no slip to answer). **Reopens** when a promotion's full run is red in a guard
module's suite whose own module and direct reads the change left alone, while it changed a shared module the guard reaches
indirectly. The check is the same: the batch `run` events' `red` lists, then that batch's delta against the guard's reads.

## The workspace coverage build stays at -j 10: it costs no wall time and fits a wide slot (470 T51, decided by its builder, 2026-12-02)

470 T48 ran the workspace coverage build (10 or more crates) at `-j 10` holding both wide slots. Its wall-time cost was a GUESS.
T51 read the lane gate's `cover-build` Phase lines after T48 reached the lane's tree (11:00:52Z by its reflog) against the -j 22
baseline, and reran T45's `holders.py` over the same window. The record is
`docs/records/measurements/2026-12-02/470-t51-cover-jobs/results.md` (its `cover_builds.py`, `out.txt`, `holders-out.txt`).

| | builds | median | range |
|---|---|---|---|
| -j 22, every tree, to 10:19Z | 89 | 78.2 s | 9.3-515.1 s |
| -j 22, the lane gate | 62 | 92.2 s | 26.2-515.1 s |
| -j 10, the lane gate, 11:00Z to 19:25Z | 9 | 80.3 s | 46.2-542.0 s |

Memory: with no other wide holder beside it, the build added 1.83 GiB at the median and 1.95 at most (T45: 4.85-5.23). No sample
reached 8.0 GiB (highest 7.41, with no coverage build live), and no memguard kill fell in the window.

**DECIDED.** `L7R_COVER_JOBS` stays at 10; `cover.rs`'s doc records the measurement.

**Declined.**

- **A raise.** There is no wall time to win back. Past j = 11, T48's priced sum (4.5 + 0.29 j + 1.42) passes memguard's 9.3 GiB.
- **A cut.** Memory is already inside a wide slot's 2.0 GiB, and a lower -j has no wall-time measurement.

**Reopens** if 20 or more -j 10 lane builds give a median past 115 s (1.25 times the lane's -j 22 median), or a memguard kill
falls with a workspace build live.

## The workspace coverage build takes one wide slot, not both (470 T76, decided by its builder, 2026-12-03)

470 T48 had the workspace coverage build (10 or more crates, -j 10) hold BOTH wide slots. T76 priced the change on observed sums
first, then ran a cold 29-crate build in one slot beside other trees' wide holders. The record is
`docs/records/measurements/2026-12-03/470-t76-one-wide-slot/results.md`, audit entry `docs/process/audits/cover-one-wide-slot.md` (its `470-t76-pairs.py`, `470-t76-waits.py`, `470-t76-run.sh`,
`pairs-history.txt`, `pairs-run1.txt`, `run1-samples.txt`, `waits.txt`, `holder-peaks.txt`).

- **Observed.** After T48, samples with a workspace build alone peaked at 7.32 GiB shared, and samples with two other wide holders
  peaked at 7.82. With no other wide holder, the build added 1.63 GiB at the median and 3.29 at most. Before T48, the -j 22 build
  beside another wide holder reached 9.78.
- **Live.** A cold build ran in one slot for 718 s, with another wide holder beside it (mostly a `l7r-gate` tool build) in 67
  samples: p50 5.48, max 7.70 GiB. No kill fell.
- **The cost of the hold.** 20 builds held both slots for 49.6 minutes, and inside those spans other trees waited 177.3 of the
  window's 1,007.4 slot-wait minutes.

**DECIDED.** The build takes one wide slot at -j 10. `L7R_COVER_EVERY_SLOT=1` (default 0) gives back T48's hold.

**Declined.**

- **Keep the hold.** It prices past the kill only on a sum of maxima (7.32 + 3.21). The same sum prices any two wide holders past
  the kill, and they peaked at 7.82 in 2,271 samples.
- **Delete `take_every`.** It is kept as the knob's path.

**Reopens** if a memguard kill falls, or a sample passes 8.6 GiB, while a workspace build and another wide holder are live. This
change is itself the reopening that 470 T69's entry below names; 470 T82 re-read it and kept 0.7 (that entry).

## The handout's memory line moves to 0.7 of the cap (470 T69, decided by its builder, 2026-12-02)

470 T25 set `REFUSE_FRAC` at 0.6, a GUESS, and 470 T40/T41 priced the line on samples that held the workspace coverage build's
bursts. 470 T48 (10:44Z) then held that build to the wide slots. With both runners idle the line stood at 4.19 GiB, and it refused
a third builder at 4.76. T69 read the 3,544 samples from 10:45Z to 21:14Z. The record is
`docs/records/measurements/2026-12-02/470-t69-refuse-frac/results.md` (its `price.py`, `out.txt`).

- **The peaks.** No sample passed 7.82 GiB at any count of trees held (1 to 6). None was over 8.6, and no memguard kill fell.
- **The rise.** A sample's next 15 minutes rose least where the reading was highest: 4.43 GiB at most from 3.0-3.5, 1.78 from
  6.0-6.5, 0.86 from 6.5-7.0. A band's top plus its max rise plus one tree's 0.30 stays at or under 8.61 in every band to 7.0.

**DECIDED.** `REFUSE_FRAC` goes to 0.7. The line runs from 5.19 GiB (both runners idle) to 7.00 (no reserve). The share of
samples open to a handout rises from 77.5% to 95.3%. The sampler's 180 s step-down fires on 0.0% (0.4% at 0.6).

**Declined.**

- **0.75.** Its line reaches the 7.0-7.5 band, which has 7 samples.
- **The worst rise moved to the line.** It puts the 4.50 rise that followed a 3.3 reading on top of the line, which the bands
  show never happens. It refuses even 0.6 (9.35).
- **The observed peak after a handout.** It is 8.12 at every f, so it cannot choose between them.

**Re-read after 470 T76** (470 T82, 2026-12-03). T76 freed the second wide slot at 00:47Z. T82 ran T69's `price.py` over the
4,365 samples from 00:48Z to 13:27Z: `docs/records/measurements/2026-12-03/470-t82-refuse-frac-reread/results.md` (`out.txt`, `pairs.txt`).
A workspace build ran beside one or two other wide holders in 136 samples, at most 7.09 GiB. The window's peak was 7.39 (T69:
7.82), and no kill fell. Every band's top plus its max rise plus one tree stays at or under 8.18, and 0.7 opens 97.7% of samples.
**Kept at 0.7.** Declined: 0.75, which adds 1.1 points of open samples on a 7.0-7.5 band of 15.

**Reopens** if a memguard kill falls with the line at 0.7, or a sample passes 8.6 GiB. 470 T100 re-read it over 2026-12-03T03:43Z
to 12-04T12:20Z: peak 8.50 GiB, no kill, so 0.7 is kept (the next entry).

## No compile runs outside the build slots; the tree-level memory lines are not the throughput lever (470 T100, decided by its builder, 2026-12-04)

The GM, 2026-12-04: *"I'm just wondering what our RAM usage is if not compiling"*. The session's reading of 32.6 h of samples
found idle flat at 3.08 GiB, and every rise over 0.5 GiB came with rustc. It also found 7% of the samples "with no slot held"
running rustc, among them the largest rise: 2.87 to 8.50 GiB, 2026-12-04 06:58-07:01Z. 470 T100 asked which compiles bypass the
slots, and whether the handout's line should then limit compiles rather than trees. The record is
`docs/records/measurements/2026-12-04/470-t100-slot-bypass/results.md` (its `bypass.py`, `out.txt`).

- **No bypass.** The sampler's `held` is the pool trees held, not the build slots. Joined to the slots' start marks (470 T49),
  4,233 of the window's 4,240 compiling samples fell inside a holder's span. The 7 others were 1 or 2 rustc at 3.45 GiB at most:
  cargo's probes at a build's end. The 8.50 GiB burst was the `land` tree's gate (a lane fix-up's `beside` run, which `lane.jsonl`
  logs as `beside`, not `run`) with two wide holders and the small lane. 470 T42/T44/T46 closed the bypasses there were.
- **The lines on trees cost little.** The handout's line refused 2 handouts, which were taken 2.9 and 2.0 min later. The sampler's
  memory step-down of `builders-auto` held 2 more, by 10.1 and 10.6 min. That is 25.6 task-minutes in 32.6 h, with the count at its
  ceiling of 4 for 28.66 h. The slot-wait step-down held 3 tasks for 24.6 min.

**DECIDED.** Nothing is put under a slot, since nothing runs outside one. `REFUSE_FRAC` stays at 0.7. Moving the line from a
tree's handout to a slot's start is not built here, because it can win at most those 25.6 minutes. It is filed as 470 T104
with these figures, for the session to keep or withdraw.

**Declined.**

- **A slot census in each sample.** The marks plus the `Phase` lines already give it (`make holder-peaks`, `bypass.py`). The
  misreading was of the field's name, which the sampler's own note gives.

**Reopens** if a compiling sample past 5 GiB falls outside every slot span, or if the tree-level memory refusals and step-downs pass
an hour of task delay a day.

## An informational lane line wakes no wait; it saves wakes, not bytes (468 T129, measured by its fix-up r187, 2026-12-03)

The GM, 2026-12-03, of five wakes in 14 minutes over landed and fast-forward lines: *"That is sooooooo much output and so many
turns!"* 468 T129 writes such lines `info`: a batch landed, a filings fast-forward, and a heartbeat while the landing runner's own
batches move (`wake.rs`'s `MOVES`, narrowed by review f195). None of them ends `make lane-wait`. Each rides, summed up, with the next
line that owes an action. The record, which `python3 -I replay.py /diagram/.git/l7r-lane/lane.jsonl <from> <to>` reproduces, is
`docs/records/measurements/2026-12-03/468-t129-wake-bytes/results.md`.

- **Wakes.** Over 08:30-11:30Z 2026-12-03, 10 -> 3. Over 11:09-11:23Z, 4 -> 0. Over 2026-12-01, 194 -> 170.
- **Bytes.** About even: 3,190 before against 2,606 in wakes plus 611 carried to a later wake or prompt (+27). Every info line is
  still shown once.

**DECIDED** (by the task, the GM's complaint its ground): kept. **Reopens** if the bytes the session is shown, not its wakes,
become the cost to cut: then the summary line itself would have to shrink.

## An owed item is named only once it is due: 78,758 owed bytes and 8 held Stops in 2 h became 890 and none (468 T116, 2026-12-03)

The GM, 2026-12-03, of the hourly owed holds: *"I'm seeing this pop up so much that I expect it will be costing us a lot of tokens"*.
468 T106 names an owed item at a Stop and at a prompt only once its dated `when` has come, and a prompt otherwise carries one count
line. 468 T116 measured it in the coordinating session's own transcript, two hours of the old code (04:41-06:41Z) against the
session's last two hours (11:16-13:16Z, T106 on main since 10:58Z): `docs/records/measurements/2026-12-03/468-t116-owed-after/results.md`,
reproduced by its `replay.py`.

- **Prompt notes.** 42 notes, 69,132 bytes (1,186 or 1,876 a prompt) -> 24 notes, 890 bytes (37 or 38 a prompt).
- **Stop holds.** 8 (each the Stop's only text, so 8 turns), 9,626 bytes -> 0. The interval was per item, so nine items held a
  Stop about every 15 minutes.
- **Not seen live:** a due item's note and hold - none was due after.

**DECIDED** (by the task): T106 kept. Declined: dropping the count line too (890 bytes in 2 h; it is where an undated item stays
visible). **Reopens** if a due item's hourly hold proves as frequent as the old ones once dated items fall due (the first,
2026-12-04).

## The measurements saved before the push's measurement check, each with its decision (474 T30, backfilled 2026-12-02)

474 T15 made the push refuse a measurement under `docs/records/measurements/` that no entry here or in `docs/process/audits/` names (451 T320's rule).
The 84 saved before it, counted over develop by T15's naming rule, are named below. Each was written by the task its commit names;
the decision it bore is that task's, as its commit subject and its section in the feature's `plan-done` or `tasks-done` record state
it, and this backfill repeats only that - it adds no reasoning of its own. Where the record states no decision, the line says so.
The verdicts: **adopted** (a change built on it), **declined** (a lever measured and not built), **left for more data** (a follow-up
filed, nothing decided yet), **no decision** (a record that decided nothing - a check-first, a close-out, a cause found - and why).
A later session reopening one starts from its task's record and its results file.

### 2026-11-25 (one commit, 9d1a6f58b7: the session's measurements kept so a fresh container can pick up)

- `docs/records/measurements/2026-11-25/audit-live.txt` and `docs/records/measurements/2026-11-25/evict-dry.txt` - a disk audit (the build cache
  182.6 GB against its 100 GB budget) and a dry eviction run. **Adopted**, as the evidence of the disk budget (`docs/process/audits/disk-budget.md`,
  451 T245/T246); that entry quotes 190 GB from its own run, and whether these files are that run the record does not say.
- `docs/records/measurements/2026-11-25/task-time/` - the task time breakdown of 2026-11-24/25 (`tt24-final.log`). **No decision**: the source
  of the talk's figures (`specs/449-rust-codebase/port-talk-interrogations-draft.md`), each decision of the talk recorded in its own entry.
- `docs/records/measurements/2026-11-25/trials/` - the builders' friction notes of 451 T227-T249 (the parallel trial). **No decision** of its
  own: the record names no decision taken from these notes; the trial's count decision is "Two code builders at once" above.

### 2026-11-26

- `docs/records/measurements/2026-11-26/builder-brief-replay/` - 451 T334's replay of briefs. **Adopted**: make builder-brief and its guard.
- `docs/records/measurements/2026-11-26/cargo-hashes/` - 451 T301 part 1: a crate's 20 to 31 hashes are live build configurations, nothing
  rebuilt needlessly. **No decision** in part 1 (the task stayed open; its later parts are in 451's and 462's plan-done records).
- `docs/records/measurements/2026-11-26/carry-replay/` - 451 T300 part 1: 24 of 30 conflicting carries pass where 16 did. **Adopted**: make
  carry's by-section merge of plan.md and request.md.
- `docs/records/measurements/2026-11-26/edit-hook/` - 451 T373: an Edit's hooks, about 10 minutes a day. **Left for more data**: six levers
  filed (451 T383-T388), each decided in its own task.
- `docs/records/measurements/2026-11-26/feature-unify/` - 451 T325: one feature set per library, 58 rustc runs for 58 targets where 75 ran.
  **Adopted** (the manifests and `guard_deps/feature_sets.rs`).
- `docs/records/measurements/2026-11-26/file-overlap/` - the m15 file-overlap measurement, kept with 451 T298-T301's filing. **No decision**
  recorded against this file beyond its being kept; `rust/gate/crates/land/src/land/carry/overlap.rs` cites it.
- `docs/records/measurements/2026-11-26/tmp-clutter/` - 451 T365: TempDir::new lists the whole temp directory (5.3 s against 2.1 s).
  **Left for more data**: ten levers and findings filed; the tempdir change later built cites it (`rust/guard/shared/src/tempdir.rs`).

### 2026-11-27

- `docs/records/measurements/2026-11-27/461-t03-land-alone-callers/` - 461 T03: only a session's own clone lands alone, confirmed by reading.
  **No decision**: a confirmation (closing 451 T302 part 1).
- `docs/records/measurements/2026-11-27/461-t10-phase1/` - 461 T10: the lane's phase 1 on real work (27 hand-ins, 0 of 7 landings refused
  before a gate against 17 of 39). **Adopted** (phase 1 kept); 461 T59 and T60 filed.
- `docs/records/measurements/2026-11-27/agent-hook/` - 451 T388: an Agent call's hooks, 153 to 344 ms PreToolUse. **Left for more data**:
  451 T491-T494 filed.
- `docs/records/measurements/2026-11-27/builder-brief-clone/` - 451 T353/T360. **Adopted**: the builder-brief guard holds a hand-written
  STOP POINT brief to the marker; a brief with no STOP POINT line still passes, measured and stated.
- `docs/records/measurements/2026-11-27/carry-heads/` - 451 T419/T404. **Adopted**: make carry merges plan.md by heading line; both stopped
  carries of 2026-11-27 replay through.
- `docs/records/measurements/2026-11-27/checks-start/` - 451 T364/T341. **Adopted**: a test run ends at its program's exit; the code-views
  cache survives the launcher's touch (first build 7.5 s to 0.3 s); 451 T434 filed.
- `docs/records/measurements/2026-11-27/clone-sync-name/` - 451 T384: 630.6 to 94.9 ms median. **Adopted**; lever F (diff-index before
  status) **declined**, as it changes verdicts.
- `docs/records/measurements/2026-11-27/clone-sync-sessions/` - 451 T386: a clean Edit's reads 12,728 to 1,818. **Adopted**.
- `docs/records/measurements/2026-11-27/guard-detached-build/` - 451 T452: a guard build past its limit finishes detached (the next call
  uses it 10 of 10 times). **Adopted**.
- `docs/records/measurements/2026-11-27/hook-floor/` - 451 T439: the staleness walk as one find -newer, 4.1 ms a call less. **Adopted**; a
  kept stamp **declined** (it could miss an edit made through Bash, a fast-forward or another session); 451 T456 filed.
- `docs/records/measurements/2026-11-27/hung-test-runs/` - 451 T445: the four long test runs were pre-warm tests, already bounded.
  **Left for more data**: 451 T454 and T455 filed.
- `docs/process/COMPILER_RUNS_SUPERVISED/measurements/2026-11-27/land-test-time/` - 451 T455: the land crate's 61 to 102 s green runs not reproduced in 70 runs.
  **Left for more data**: catching one alive filed as 451 T463.
- `docs/records/measurements/2026-11-27/landing-named-files/` - 451 T294: replayed over 486 landings, refuses exactly T270's. **Adopted**;
  a modify-only carry filed as 451 T447.
- `docs/records/measurements/2026-11-27/message-delivery/` - 451 T297's second half: 14 mid-work messages all delivered. **No decision**: it
  found nothing to change; `scripts/container/builder-brief.md` states the delivery as measured.
- `docs/records/measurements/2026-11-27/plan-reads/` - 451 T499: 3.68 MB of plan text in builders' tool results. **Adopted**, as the case for
  make plan-section (451 T501; `rust/gate/crates/plan/src/plan/show.rs` cites it).
- `docs/records/measurements/2026-11-27/pool-follow-ups/` - 451 T296's four pool follow-ups. **Declined**, all four: a cache seed (260.1 s cold
  against 187.9 s seeded, for one cold tree in 35 h), a hold command and a range carry (covered by that night's tooling), the message
  re-render (left to 451 T338).
- `docs/records/measurements/2026-11-27/prewarm-keys/` - 451 T367/T411: a first test build told wide 28 of 29 times before. **Adopted**: the
  pre-warm keeps the small lane's key and runs the lint passes (17.3 s nobody waits on).
- `docs/records/measurements/2026-11-27/slot-waits/` - 451 T420: no real wide wait reached 5 s; 87.4 s of small-lane waiting with a wide slot
  free. **Left for more data**: 451 T425 and T426 filed.
- `docs/records/measurements/2026-11-27/t387-hold-writes/` - 451 T387: the check state saved only where a call changed it (0 of 22 writes
  where 22). **Adopted**; 451 T488-T490 filed.
- `docs/records/measurements/2026-11-27/t488-wave-marks/` and `docs/records/measurements/2026-11-27/t489-dead-hold/` - 451 T488/T489: a dead hold
  purged (95.4 to 7.8 ms), a wave's marks applied once. **Adopted**; 451 T496 filed.
- `docs/records/measurements/2026-11-27/t490-part-read/` - 451 T490: the hot hooks read the check state in part (37 to 18 ms). **Adopted**;
  451 T505 and T506 filed.
- `docs/records/measurements/2026-11-27/t505-wave-wait/` - 451 T505/T506: a check-wave row waits at most 6 h (a GUESS knob). **Adopted**; the
  looser scan **declined** (it saves about 1 ms, not 5 to 8); 451 T507 filed.
- `docs/records/measurements/2026-11-27/t507-part-cost/` - 451 T507: the Bash prefilters' whole-state read is 54% of a hot hook's gap.
  **Left for more data**, then built as 451 T508 (the next line).
- `docs/records/measurements/2026-11-27/t508-prefilter-stream/` - 451 T508: both Bash prefilters stream the state (7.3 to 3.4 ms). **Adopted**;
  451 T509 filed.
- `docs/records/measurements/2026-11-27/t515-prune/` - 451 T515: the cache sweep prunes inside live build directories (about 83 GB of
  246.8 GB). **Adopted**; 451 T517 filed, T518 priced.
- `docs/records/measurements/2026-11-27/t520-cache-working-set/` - 451 T520 (T518 inside): the per-tree working set priced. A shared
  third-party cache **declined** (sccache hit 0 across target directories); the rest as 451 T520's plan-done section records.
- `docs/records/measurements/2026-11-27/t533-scratchpad-take/` - 462 T533: a one-off take of landed scratch (14.61 GB). **No decision**: a
  one-off clean-up; 462 T550 filed.
- `docs/records/measurements/2026-11-27/t536-record-readers/` - 451 T536: who reads 451's large records whole, the before figure. **Adopted**,
  as the case for the records' split (`rust/guard/shared/src/speckit/archive.rs` and `rust/gate/crates/plan/src/plan/once.rs` cite it).
- `docs/records/measurements/2026-11-27/test-selection/` - 451 T342: a test selection would save 14 to 32 builder-minutes in 11.6 h. **Left for
  more data** then (three hung runs cost more than it saves; 451 T435 filed), later **adopted** as 451 T435's `make rust-test ONLY=`
  (`rust/gate/crates/rustc/src/rustc/only.rs`).
- `docs/records/measurements/2026-11-27/two-tier-trial/` - the two-tier trial's landings and task-time record (451 T308, T410). The decision
  is "Two tiers of checking" above; this is its trial data.

### 2026-11-28

- `docs/records/measurements/2026-11-28/461-t126-three-branches/` - 461 T126's measurements for the three branches. **Adopted**: the plan's
  D16 to D25 (`specs/461-landing-lane/archive/plan-done/010-T126-T126.md`), built as 461 T130-T142.
- `docs/records/measurements/2026-11-28/461-t23-lane-first-batches/` - 461 T23: the lane's first 8 batches. **Adopted** as recorded: D1 stands,
  D9 no limit to 27.4 min, D11 the clone's target kept; 461 T99-T101 filed.
- `docs/records/measurements/2026-11-28/long-task-minutes/` - where nine long tasks' minutes went, six ranked changes. **No decision** recorded
  against this file: which of its six changes were taken is not tied to it in the record (its change 5 names 462 T586 as building it).
- `docs/records/measurements/2026-11-28/small-task-floor/` - the floor of a small task, six ranked cuts. Cuts 3 and 5 **adopted** (cited by
  `rust/gate/crates/land/src/land/phase.rs`, `rust/gate/crates/checks/src/checks/file_scale.rs`, `rust/gate/crates/rustc/src/rustc/fmtfile.rs`);
  the other cuts' decisions are not recorded against this file (cut 4, the advisor call, it names as the GM's word).
- `docs/records/measurements/2026-11-28/t562-io-contention/` - 462 T562: IO contention, the levers priced. **Left for more data**: git fsync in
  test fixtures filed as 462 T563.
- `docs/records/measurements/2026-11-28/t563-fsync-tmpfs/` - 462 T563: tests' git without fsync, trialled against a tmpfs TMPDIR.
  **Adopted** (core.fsync=none in every Rust test runner); the tmpfs filed as 462 T565.
- `docs/records/measurements/2026-11-28/t565-tmpfs-wrap/` - 462 T565: the tests' TMPDIR on a tmpfs in a user and mount namespace. **Adopted**.
- `docs/records/measurements/2026-11-28/t567-lane-drop-flake/` - 462 T567: the lane-drop test failed at load behind a forked child's copy of
  the lock's descriptor. **Adopted**: the lock let go by flock -u.
- `docs/records/measurements/2026-11-28/t568-hooks-fsync/` - 462 T568: the hook suites' git without fsync. **Adopted** (hookrun.sh appends
  core.fsync=none) though four suites timed off and on showed no gain the sample can show; the record gives no further reason.
- `docs/records/measurements/2026-11-28/t573-guard-wait/` - 462 T573: a hook's call beside a good guard binary no longer waits for its build
  (L7R_GUARD_STALE_SECS, a GUESS knob). **Adopted**.
- `docs/records/measurements/2026-11-28/t575-load-flakes/` - 462 T575: a closing test browser waited for under a minute's ceiling (2 of 8 red
  runs before, 0 of 16 after); four guard tests wait on the sweep's lock. **Adopted**.
- `docs/records/measurements/2026-11-28/t579-lint-placement/` - 462 T579: lint's placement and the shared compile. **Declined** for now
  ("build neither now"); the landing tier's lint, the lint's text and its slot waits filed (462 T580-T582).
- `docs/records/measurements/2026-11-28/t584-cover-step/` - 462 T584: a red coverage run names its failing step. **Adopted**.

### 2026-11-29

- `docs/records/measurements/2026-11-29/461-closeout/` and `docs/records/measurements/2026-11-29/464-closeout/` - close-out records of boxes whose work
  stands on develop or main (461 T91, T99, T105, T106, T112, T119, T154, T158, T98 and T118 withdrawn; 464 T18, T23, T26, T34, T39,
  T47, T49). **No decision**: evidence for ticks.
- `docs/records/measurements/2026-11-29/461-t162-builds/` - 461 T162: the builds the slots do not bound traced. **Left for more data**:
  461 T207-T209 filed.
- `docs/records/measurements/2026-11-29/461-t177/` - 461 T177: none of four fix-forwards stands on develop. **No decision**: a check.
- `docs/records/measurements/2026-11-29/461-t207-tool-slots/` - 461 T207: the tool-profile builds take a wide build slot. **Adopted**.
- `docs/records/measurements/2026-11-29/461-t83-us6/` - 461 T83: US6 (SC-007) measured NOT LIKE (1.51 trees). **Left for more data**: 461
  T200-T202 filed.
- `docs/process/COORDINATOR_ONLY_ORCHESTRATES/measurements/2026-11-29/461-t92-t148/` - 461 T92 and T148, the two conditional tasks read: T92 NOT ARISEN, T148 ARISEN.
  **No decision** beside those readings (T148's follow-up in its own record).
- `docs/records/measurements/2026-11-29/rust-analyzer-off/` - 461 T157: the session's rust-analyzer plugin off (3.0 GiB RssAnon).
  **Adopted**, on the GM's word (2026-11-29): *"yes please turn it off"*; the change is outside the repository.
- `docs/records/measurements/2026-11-29/t582-lint-slot-waits/` - 462 T582: the builders' lint slot waits (21, 6.6 min), all from
  BUILDER_LINT=1. The all-passes-in-the-lane lever **declined** (its memory premise unmeasured); 462 T613 filed.

### 2026-11-30

- `docs/records/measurements/2026-11-30/461-t198-like-scan/` - 461 T198/T202: no 8 h window after the switch is LIKE the night (106 scanned).
  **No decision**: the load band fails; r34's disagreement traced to 461 T114.
- `docs/records/measurements/2026-11-30/461-t203/` - 461 T203/T191: coordinator-hooks reads a same-call diff and apply by the diff's files;
  gate-write holds three targets while a gate runs. **Adopted**.
- `docs/records/measurements/2026-11-30/461-t214-tools-share/` - 461 T214: T213's after census (own-launcher looks 61.9%, 71 misses; io full
  10.7% at five builders, past T159's 5% stop). **Left for more data**: 461 T216-T218 follow it.
- `docs/records/measurements/2026-11-30/461-t242-net-load/` - 461 T242: D12's load band restated net of the gates. **Left for more data**:
  T198 and T202 not rerun, carried to 461 T243.

### 2026-12-01 and 2026-12-02

- `docs/records/measurements/2026-12-01/462-t607-coverage/` - 462 T607: the 10 crates' coverage reds all reached by 464 T41-T43, T155.
  **No decision**: nothing left to close.
- `docs/records/measurements/2026-12-01/468-t01-t04-check-first/`, `docs/records/measurements/2026-12-01/470-t01-t03-check-first/` and
  `docs/records/measurements/2026-12-01/470-t04-t05-check-first/` - check-first records: 468 T01 done by 461 T30 and others, T04's first half
  built; 470 T01, T03, T04, T05 overtaken by 451 T285 (and 464 T62, builder-done's commit). **No decision**: the tasks were done
  elsewhere.
- `docs/records/measurements/2026-12-01/468-t15-clippy-fix/` - 468 T15: clippy --fix mends 2 of 14 batch lint errors. **Declined**: the
  lane step not built.
- `docs/records/measurements/2026-12-01/469-t05-stray-land-run.md` - 469 T05: the stray land test run was a builder by hand. **No decision**:
  a cause found, no runner outside the leak pin.
- `docs/records/measurements/2026-12-01/470-t10-brief-sizing-week/` - 470 T10: 906 briefs. **Declined**, both open sizing rules: no JOBS
  refusal on a measurement, no numbered form in EDITS.
- `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-01/472-t01-close/` - 472 T01: the close of 451 measured. CONTEXT_CAP_TOKENS **kept** at 300k (flat
  per-call speed); the rest as its record states (SC-001, SC-002 met; the D14 knob table missing).
- `docs/records/measurements/2026-12-01/472-t05-plan-reads/` - 472 T05: a builder's plan bytes after make plan-section down 89%. **Adopted**
  (make plan-section stands); levers filed as 472 T22-T24.
- `docs/records/measurements/2026-12-01/472-t06-hand-on/` - 472 T06: keeping the prefilter's bytes costs 1.5 to 2.7 ms a no-hold call against
  0.45 to 0.83 ms saved. **Declined**: not built.
- `docs/records/measurements/2026-12-01/472-t07-cover-binary-hits/` - 472 T07: T574's cover-binary key, 0 of 102 crate runs stood in. **No
  decision** recorded against this file.
- `docs/records/measurements/2026-12-01/472-t20-callgrind-task-time/` - 472 T20: 472 T10's callgrind saving not measurable through make.
  **Left for more data**: the target filed as 472 T21 (the next date's line).
- `docs/records/measurements/2026-12-02/callgrind-472-t10-task-time/` - 472 T21's make callgrind, 472 T10's saving measured (2.69 G of
  53.15 G instructions). **Adopted** (the target); the saving a record of 472 T10's change.
- `docs/records/measurements/2026-12-01/473-t08-hooks-tmpfs/` - 473 T08: each hooks suite's TMPDIR on its own tmpfs (a full run peaks at
  193 MB of shared memory). **Adopted**.
- `docs/records/measurements/2026-12-01/t02-link-heal/` - 472 T02: the gate test build's link heal on a broken cache healed (73 s). **Adopted**
  as it stands; the narrower drop **declined** (it healed 1 of 7 in 58.5 s, not taken on two tries).
- `docs/records/measurements/2026-12-01/t04-tmpdir/` - 469 T04: the four guard tests pass under a scratchpad TMPDIR (743/743). **No
  decision**: not reproduced.
- `docs/records/measurements/2026-12-02/463-t135-d4-cold-trees/` - 463 T135: step 7's eleven trees, their expected cold builds (the tool
  and guard builds 6 min a pool tree, check 13, land 12) and disk (16 GB a pool tree, about 133 GB in all against 193 free). **Adopted**
  as migration.md's D4 lines; review's and pages' lines are a GUESS (no cache standing).
- `docs/records/measurements/2026-12-02/463-t136-step7-warm/` - 463 T136: step 7's eleven trees made and warmed in turn, the two builds
  4.1 to 6.9 min a tree (57.0 min in all) and 1,752 MB a tree (19.3 GB in all), no tree left cold by the disk floor. **Adopted**
  as migration.md's measured lines under D4's expected ones: the trees stand warm for step 8's cutover; D4's minutes held, its
  disk lines are a grown cache's, not a warmed one's.
- `docs/records/measurements/2026-12-02/470-t21-page-session-tree/` - 470 T21: a page session needs nothing in a pool tree a builder lacks
  but one `make record` (5.9 s cold); its marker reaches no reader (a top-level `claude -p`, no `agent_id`); a replay of 201 page
  sessions found 0 of 4,790 writes a confinement would catch and 1,575 `/tmp` writes it would refuse. **Left for the session**: the
  confinement as 470 T79 (build or withdraw); the page sessions' scratch moved off named `/tmp` paths **filed** as 470 T80.

### 2026-12-03

- `docs/records/measurements/2026-12-03/468-t115-hook-cost-after/` - 468 T115 and T120: 468 T107's before and after hook output in the
  coordinating session, one blocked turn per Stop blocking entry (the unlanded first count gave 189 for 77 blocks). T107's four
  outputs fell from 5,423 to 2,788 bytes an hour (clone-sync's mid-task notice and the lane hold line 0, the wake notice 50 firings
  in 3 h to 5 in 2 h 22 min); blocked turns did not fall (11 in 3 h before, 12 after), every one pool-idle's, 5 of the 12 a pick
  passed over and re-held for a tree freed since. **Adopted** (T107 as built); **left for more data**: that case is 468 T130's, on
  main from 13:12Z, its after-figure **filed** as 468 T134.

### 2026-12-04

- `docs/records/measurements/2026-12-04/468-t134-pool-idle-after-t130/` - 468 T134: 468 T130's after-figure. Over the run 13:12Z-15:40Z on
  2026-12-03, 11 Stop blocks (4.5 an hour; T107 alone 5.1, before it 3.7), none a passed-over pick re-held for a freed tree (T115's
  window: 5 of 12): no pick was named twice and the session gave no `POOL_IDLE_OK`, answering with `make pool-hold` or a handout, so
  T130's comparison had no occasion to fire. Blocked bytes an hour 3,435 to 2,037 (finished-run off the Stop, 468 T131/T132). 4 of
  the 11 were tasks filed mid-run and held at once: **filed** as 468 T146 (468 T140's pause covers only a stopped run). **Adopted**
  (T130 as built).
- `docs/records/measurements/2026-12-04/470-t105-prompt-cache-order/` - 470 T105: the prompt cache order of a headless launch (Claude Code
  2.1.333, request bodies read through a logging proxy). The one shared cache point is the end of the system prompt; the user
  CLAUDE.md, git status and the brief follow it, and the working directory sits AFTER the brief, in a system-role message with the
  skills and agent lists. So a fixed launch directory, the brief's line order and `--exclude-dynamic-system-prompt-sections` (read
  12,967 -> 12,672, subdirectory launches both) buy nothing: **declined**. Moving `~/.claude/CLAUDE.md` into the system prompt and trimming the skills list and
  claude.ai connectors takes a builder's first request from 12,967 read / 18,899 written to 20,844 / 8,126 (weighted -53%), a
  tier-cycle's to 17,917 / 7,584 (-23%): **filed** as 470 T109. A pool-tree launch loads no project CLAUDE.md at all (excludes),
  and is held ~300 s at its end by a project Stop hook: **filed** as 470 T110.
- `docs/records/measurements/2026-12-04/470-t118-host-io-line/` - 470 T118: the host-io step-down's line (`HOST_DOWN_PCT` 5.0 on io full
  avg300, a GUESS), read over the sampler's 43.5 h (2026-12-03T03:43Z to 2026-12-05T02:40Z). The io is this container's own
  (own 0.93 of host over 5%; the other containers' avg60 max 3.4%). The lane's gate and the tier drive it: pool builders' checks
  alone average 0.25% avg10, and io does not rise with builder trees at work (1.71 to 1.75 mean at 1 to 3). Over 5% for 4.0% of
  samples, it predicts no slower builder: check spans at 0-6 rustc ran 0.98 of their group's median at 5% or more against 1.00
  under, and task minutes have Spearman 0.02 with it over 170 tasks (median 9.4 min at over 5% against 9.3 under 1%). The 3
  sampled step-downs left the trees at work level or higher, and io read 9.7-13.8% with none at work. So no line is set: making
  the host-io step report-only (a `host-io-report-only` knob as 470 T106's) and giving its owed steps back is **filed** as 470
  T119; the busy-container step stays deciding.

### 2026-12-05

- `docs/records/measurements/2026-12-05/468-t213-one-compile-lint-cover/` - 468 T213: clippy-driver as the cover build's workspace
  wrapper (the GM's one compile for lint and coverage), over the 32-crate joined family, two cold and two warm runs a variant.
  - **Findings:** the same as the lint passes for the code the cover build compiles. On base 0c8b665810 both name the same two
    `lane` reds. It misses binaries, the four top crates' plain libraries, the `testkit`-off `--lib` pass, the `counters`
    every-features pass and `cfg(not(coverage))` code.
  - **Cold cost:** nothing measurable (530 s against 552 s, 4,487 against 4,513 CPU s).
  - **Warm cost** (a `core` touch): +33 s wall. With its leftover passes it costs 192 s against 275 s for cover plus a
    whole-family lint. Against cover plus validation's own-crate lint it costs more CPU in both rounds (238 and 193 s against
    82 and 105 s, plus the own lint's few seconds); the wall rounds overlap (r1 102.4 against 28.1 s, r2 59.5 against 67.8 s),
    so the wall comparison is not settled.
  - **Uncapped, it breaks the cover step:** under `-D warnings` a red stops the cover build (exit 101 at 374.7 s), so it would
    need `--cap-lints warn` and the step reading the warnings.
  - **Declined** as a replacement for validation's lint, on the CPU figure (more than the own-crate lint it would replace in both
    rounds), not filed. Two rounds of the three the task asked were run, the third cut at the coordinator's word; the CPU
    verdict holds in both, the wall one is open.
- `docs/records/measurements/2026-12-05/468-t220-fixup-time/` - 468 T220: where the 27 runner fix-up builders' time went on
  2026-12-05, by class of red taken from each brief's `RED:` line. The sources were their transcripts and Phase events; nothing
  was built.
  - **Lint is not the cost.** The 7 lint-only fix-ups took 49.7 of the 349.6 builder minutes (median 8.0). The 11 red in both
    lint and coverage took 208.1 (median 17.8).
  - **The three largest shares:**
    - The builders' own `make crate-checks`: 163.3 min (47%), 90.3 of it coverage's build and run.
    - The model's own time: 68.9 min (20%), mostly writing tests for unreached lines.
    - The wait before launch: 66.1 of the 426.6 whole minutes.
  - **Filed:**
    - A lint-only fix-up checked by `make lint` and `make format` alone: **468 T226**, 23.5 min/day.
    - The builder started at the gate's early red: **468 T227**.
    - The 6 builder sessions killed and restarted by an appended red, 10.5 min: **468 T228**.
  - **Not filed:** the model's share. It is the coverage work, rooted in the GM's ruling that a builder's first tier runs no
    coverage.
- `docs/records/measurements/2026-12-05/470-t134-rebuilds/` - 470 T134's rebuild durations over the day, measured by fix-up r264 (lane-220)
  for review finding f279 from the lane's log (`jq` and `awk` over `l7r-lane/lane.jsonl`, 2026-12-06 00:15Z).
  - **Before 470 T134's lines:** a rebuild shows only as the gap from a runner's previous line to its tool-moved `stop`, which
    is an upper bound. The correctness tier had 152 such stops, median 30 s, total 135 min, longest 374 s; check-1249's was 278 s.
  - **After:** 470 T134's own `rebuilt` lines, from 23:33Z: 12 pairs, 5 of which moved the tool (2.2, 60.3, 0.0, 0.0 and 5.5 s).
  - **Adopted** as T134's measurement: from now on, a day's rebuild time is the sum of the `seconds` on its `rebuilt` lines
    where `moved` is true. Nothing filed.
- `docs/records/measurements/2026-12-05/468-t235-fixup-cover-prewarm/` - 468 T235: 468 T229's fix-up coverage pre-warm on the first
  fix-ups after it landed (01:08Z on 2026-12-06). Read from the pool log's fix-up briefs, the event logs' `cover-build` and
  pre-warm Phase lines, and each tree's `prewarm.log`.
  - **It warmed nothing:** 0 coverage builds in 2 of 2 fix-ups, and 0 'its coverage build is warm' lines in the pool.
    - r268's pre-warm asked for 35 coverage builds and did 3 test builds. Its first coverage run compiled 12 crates in 89 s.
    - r267's first coverage run was warm only because earlier fix-ups had built `guard/shared` in that tree (1 compiled, 62 s).
  - **Why:** the builder's first `rust-test` or `lint-fix`, 2-3 min after the handout, cuts the pre-warm short and hands it a
    test or lint run that never builds coverage. The coverage builds also wait behind 34-35 test builds.
  - **The baseline (2026-12-05):** 23 of 29 green first coverage runs were cold (10-58 crates compiled), 3,206 s in all. A
    warm gate-crate rerun took about 14 s. From handout to first coverage build is a median 7.8 min (1.3-41.9), longer than
    every cold run.
  - **Filed:**
    - Keep the coverage pre-warm going past a test or lint run, with the red crates first: **468 T254**, ~46 min/day ceiling.
    - The pre-warm's `--cover` and its log are not kept: **468 T255**. r267's log was overwritten within 41 min.
  - **T235 closed:** further fix-ups measure nothing new until T254 lands.
- `docs/records/measurements/2026-12-06/468-t257-cover-prewarm/` - 468 T257: 468 T254's fix-up coverage pre-warm on the first 3 fix-ups
  after it landed (r274, r277, r279; 05:40Z to 13:20Z on 2026-12-06). Read from T235's scripts run in place, each
  `prewarm-<repair>.log` (T255), `make fixup-builders` and `make fixup-reruns`.
  - **Adopted: T254 works.** Its pre-warms warmed 21, 34 and 2 coverage builds, against 0 of 2 before. r274 stopped at its 900 s
    ceiling and r279's tree moved at the hand-in.
  - **The builder's coverage:**
    - The first coverage run took 67 s and 58 s (T235 median 114 s, 23 of 29 cold). Each compiled only the crates its builder
      had edited, the floor no pre-warm reaches.
    - Cover-build was 2.8 and 1.0 min a fix-up, against T220's 3.07 for a lint+coverage fix-up.
    - Only 2 of the 3 ran coverage, both with leads over 20 min.
  - **Filed:**
    - Reds appended to the repair after the pre-warm started are never asked first: **468 T276**. The pre-warm reads the
      entry's red crates once, at handout, while the gate is still appending to it. Its cost was 0 here; at T235's 7.8 min
      median lead it would leave a 54 s build to the builder.
    - The reading as a `measure` subcommand, done by hand twice: **468 T277**.

### 2026-12-07

- `docs/records/measurements/2026-12-07/477-t102-md-reads/` - 477 T102: the `.md` files read most over 2026-11-30 to 2026-12-07 15:00Z
  (the GM's token-budget ask), read from 2,792 `-diagram*` transcripts. A read is a Read, a Grep, a Bash print, `make
  plan-section`, or a folder `CLAUDE.md` attached as a `nested_memory`. In all, `.md` reads came to 35.43M entry tokens.
  - **The cost is the folder indexes:** folder `CLAUDE.md` files took 17.88M of the 35.43M.
    - `rust/gate/CLAUDE.md` alone took 14.24M (40%). It is 115,765 bytes, up from 62,264 on 2026-11-28, and was attached whole
      to 654 transcripts, almost all builders.
    - `rust/guard/CLAUDE.md` took 2.70M.
  - **`docs/guards.md` (481's) is not the cost:** 58,923 line-matched tokens, mostly greps.
  - **Filed:**
    - Split `rust/gate/CLAUDE.md` per crate: **477 T110**. It would save 78.3%, about 14.8M tokens a week (500 of the 654
      transcripts touched one crate).
    - Split `rust/guard/CLAUDE.md`, after 481 FR-009: **477 T111**.
    - Trim `scripts/container/builder/common.md`: **477 T112**. It has 3.36M entry tokens over 877 builder reads, about 219k a
      week for each 1,000 bytes cut.
  - **Not filed:** the plan-section route, the generated review and check bundles (each read once by its reviewer) and the
    grepped large docs.
  - The threshold is over 20,000 bytes and 1M entry tokens in a week, a GUESS.

## Round two runs unattended under fixed stop rules (the GM, 2026-12-03)

The GM, leaving for work, asked whether to run round two, 470 T59 and the rest without him looking, or wait ("I don't want to waste my token budget on running in circles"). ADOPTED, his words: "please proceed with your proposal". Round two (12 small process tasks) passes on: at least 10 of 12 on main through the lane, a task closed as a duplicate not counting against it ("we shouldn't penalize ourselves if some of them turn out to be duplicates"); under 1 task filed per 2 closed (his bar); at most 2 session hand steps; develop to main median under 60 min (the three others the session's, GUESS). 470 T59 runs either way in one build; the rest (468 T95, T125; 472 T11, T25, T35; 474 T51) only on a pass. Everything stops with a report on filed/closed of 0.5 or more over the last 10 closes, the lane stuck an hour with no fix in hand, the weekly soft cap, or the round arbiter called twice on one subject. DECLINED: waiting for his review of round two (a day's idle pool; the stop rules bound the cost). Owed #144.

## The builder cap stays at 4 though 470 T48's step trigger is met (the session, 2026-12-03)

470 T73's new `make cover-builds` counted 36 workspace coverage builds under 470 T48 with a peak of 7.82 GiB of the 10 GiB cap and no OOM or memguard kill, meeting the trigger for T48's step from 4 to 5 builders. DECLINED, the session's call: 7.82 GiB leaves 2.18 GiB of room, under the GM's ~3 GiB line for adding a builder (#134, 2026-12-02), and on 2026-12-03 the sampler itself stepped the count down to 3 and then 2 under memory. Reopens when the peak under 4 builders falls to 7.0 GiB or less over a day, or the cap rises.

## Round two passed; the rest runs, its stop rule read as filed-and-open (the session, 2026-12-03 ~15:30Z)

Round two (the 12 of owed #142/#143; 470 T59 outside it, "either way") met all four bars: 10 of 11 through the lane (468 T120 a duplicate; 464 T178 already on main, ticked by hand: the one hand step), develop to main median 45.2 min (n=14), and 4 tasks filed by its own builders (468 T133 T134, 471 T26, 473 T10) against 12 closed, 0.33. Counting T59's (470 T86 T87 from its builder; T88 T89 from lane-143's review of its code, filed by the session) gives 8 of 13. The stop rule ("filed/closed >= 0.5 over the last 10 closes") is silent on the session's own tooling bugs; the four it filed mid-run (470 T85, 468 T135 T136 T137) were all fixed within the run, so the session counts a task still OPEN, the easier reading and the one that measures running in circles: 7 open of 15 closed, 0.47. DECIDED: the rest (468 T95 T125; 472 T11 T25 T35; 474 T51) runs; the 7 follow-ups stay held for the GM; the run stops if the six file more than 3 open tasks between them. The integrate repairs r189 r192 r193 were no hand step: the lane filed each and settled it itself (468 T136 now prevents them).

## The lane's cover step costs compile, not the slot; four families into one build is the lever (472 T25, measured by its builder, 2026-12-03)

472 T25 split the lane's cover step - five family builds one after another, each in its own `cover-<family>` directory with its
own slot take - into slot wait and compile, from the land tree's `cover-build` and `slot-wait` Phase lines (the record:
`docs/records/measurements/2026-12-03/472-t25-cover-family-builds/results.md`, its `family_builds.py` and `out.txt`). Since 470 T76, over
10 five-family steps: compile 286.7 s a step at the median, slot wait 31.5 s, 10.7% of the two summed (27.5% under T48's
every-slot hold, 9.3% before it). The five families are one workspace and compile only workspace code each step, `l7r_shared`
in every one of the five directories. **Filed** as 472 T37: one cargo call for browser, embed, gate and mode_a (guard apart, for
`l7r_shared`'s `test-env` feature), about 75-85 s a step (GUESS on contention), 20-23 min of lane wall a day. **Declined:**
sharing the check tier's artifacts (instrumented workspace code is all a step compiles, and no outside crate is rebuilt: about
nothing to win); the families side by side in two wide slots (134 s a step at best, uncontended, but it holds a second wide slot,
two holders peaked at 7.82 GiB, and still compiles `l7r_shared` five times). **Reopens** the side-by-side if 472 T37's joined
build fails its falsifier, or if the slot wait's share passes 25% over 10 five-family steps.

## The held follow-ups: the fixes, the defects, the trial and the measurements released (the GM, 2026-12-03, 468#1)

The run's stop rule held 18 follow-ups. The GM, asked which to release: "yes please file and include that in (a), then do both a and b." Released: (a) the Stop-hook chatter fixes 468 T140 T141 T142, the already-built closing gap 468 T143 (filed on his word), and the defects 468 T139 T138, 470 T91; (b) the trial 472 T37 and the measurements 468 T133 T134, 470 T86, 471 T26, owed #148 (472 T11, a day after it lands). Still held: the review edge cases 470 T87 T88 T89, 472 T38 T39, 473 T10, and the 463 migration chain.

## Every launch puts what never changes first and what changes last, for the prompt cache (the GM, 2026-12-04)

**DECIDED** (the GM, 2026-12-04, in conversation): "we need to make sure that everything is putting as much as it can into the system prompt, where 'as much as it can' means all of the content that doesn't change. Or if anything does change it goes at the very end." (his dictation lightly corrected.) The prompt cache matches an exact prefix, so per-launch content (a tree's path, git status, the date, a task id) placed early makes every later byte a cache write. It applies to every launch path: in-session subagents, the lane's headless `claude -p` agents, workflow agents and check waves. First case under measurement: headless agents start in their own trees, whose working directory and git status sit in the system prompt (scratchpad cache-headless-vs-subagent.md; 470 T103 filed). The process reviewer's measure and questions: docs/process/reviewer-notes.md, his fifty-second message. No measurement yet; reopens on none (it is a rule, its fixes are tasks).

## The 5-builder trial, judged on task throughput alone (the GM, 2026-12-04)

**DECIDED** (the GM, 2026-12-04: "Yes please start the trial", with the worry that "we'll end up seeing a higher task completion throughput but going back down to 4 builders anyway because some other metric gets worse even if it's not the one we actually care about"). The count goes to 5 at 12:45Z (`make builders-set N=5`). It reopens the session's 4-builder entry above ("The builder cap stays at 4 ..."), whose 7.0 GiB peak bar was a guard metric, not the goal. **The deciding metric:** tasks reaching develop per hour, against the 32.6 h before 12:45Z at 4. **Guards with hard limits, not votes:** a memguard kill, or a sample past 9.3 GiB (the highest with no stall, 470 T40) - either drops the count to 4 and is reported; slot waits and step-downs are reported, not deciding. Window: a day of building, or 30 tasks handed in, whichever first. Reviewer note: docs/process/reviewer-notes.md, his fifty-third message.

## The prompt cache, measured (2026-12-04, a reader agent; scratchpad cache-headless-vs-subagent.md)

Headless builders DO read the fixed prefix from cache: 29 builder launches over two days each read 11.7-13.0k tokens (the system prompt and tools) on their first request and wrote ~20k. In-session general-purpose subagents read a median 18.7k and wrote ~23k; defined-agent subagents (spec-fidelity, escalation-check, ...) usually read 0 and wrote 7-14k. The ~20k each launch writes is per-launch content placed before stable content: the working directory and environment, then both CLAUDE.md files, the git status and the brief. Under the prompt-cache rule above, the fix is order - the stable text ahead of the tree and git status - filed as a 470 task (the cache order).

## How a shakedown run is measured (the GM, 2026-12-05)

A SHAKEDOWN is a set of ordinary tasks run through the system end to end to see that it basically works - landings, no rescues
by hand, nothing stuck - before a change of course that needs a stable system (the first: 463 step 11, before the process
reviewer; the GM, 2026-12-05: "every time in the past that we have attempted to Run through a dozen tasks or so at a time, it has
resulted in us finding just really ... basic issues where things were not able to land, or they had to be rescued and fixed by
hand, or they got stuck"). It starts on the GM's explicit go, once the tooling it depends on has landed, and a run going poorly
stops for a talk. Measured against a recorded start time:
- wall time per task (hand-in to main) and tasks landed per hour;
- batches, fix-ups, ejections and repair builders;
- every stall and every intervention by hand, logged as it happens;
- tasks filed during the run by kind - a regression the run caused, a pre-existing defect it found, a review finding, a planned
  filing (the run's own planned units are not growth);
- the GM's queued-message waits (the coordinator is busier during one).

## Validation skips the hook tests when no hook changed (the GM, 2026-12-05)

**DECIDED** (the GM, ~18:55Z, dictated, then "So please make that change now"): "we want to run all hook tests if any hook has
changed since the last time we ran the full hook tests in a validation. However, if no hook has changed, then I think it is a
waste of time and CPU and everything to be rerunning them. ... our hook tests are essentially, in a lot of ways, just a
different project ... I am not concerned about map generation code breaking our hook tests. ... Even though it is run side by
side, I think that just the effect on CPU and memory alone is enough for us to want to skip it in that case." Why the rest of
the gate does not get the same rule, in his words: "our code base can have things interact in weird ways, and you can have a
unit test fail in one place because of code in a totally different place". This amends 461 FR-008 for hooks-test alone, by his
words. Built as 468 T208. Figures: hooks-test ran a median 119 s per full gate on 2026-12-05 (12 full gates; lane-213's 4.3
min under load), beside the static group. What would reopen it: a hooks-test red that a change outside the hook paths caused.
468 T210 widened the hook paths to the gate (`rust/gate`) and all of `scripts/`, the tools the suites call: 135 of the 146
`tests/hooks/*.sh` suites run `l7r-gate` or make targets; the skip stands for a batch touching only the engine and its records.

## Validation re-runs only what the fix-up touched (the GM, 2026-12-05)

**DECIDED** (the GM, ~18:15Z, dictated): "I feel like the rerun gate should be partial, right? I mean, even if they rerun fast,
that's not guaranteed to be the case because we will always have some tests and checks which are inherently slow. So being able
to skip them probably massively speeds up the process ... go ahead and make that change to make reruns partial, unless there's
some reason why we aren't doing that that I'm unaware of." The reason it was whole: 461 FR-008 ("Nothing of the existing checks
is dropped: a change lands only through the same gate") and the knob `land-tier-checks` = `full`, "moved only on the GM's
words" - these are those words. Nothing is dropped: the first attempt ran every check over the batch, and the re-run covers
everything the fix-up's commit can reach (its crates and their reverse dependents, its files' lint, the hook suites its paths
select, spec-lint and the push checks over its delta); a main that moved meanwhile reruns whole. Built as 468 T203. Kept as he
said: ONE fix-up per batch, and a fix-up that starts at the first one-pass red - both handed to the process reviewer.

**Measured, too few batches** (468 T205, 2026-12-05 ~21:30Z; `docs/records/measurements/2026-12-05/468-t205-partial-rerun/results.md`,
its table `reruns.txt`): of the four fix-up batches since the knob moved at 18:48Z, lane-213's runner predated T203's code,
lane-214's fix-up touched the Makefile and `tests/hooks/hookrun.sh` (it reaches everything, 0 kept), and lane-215 and lane-216 kept
only what the class table's lint row keeps (15 cover crates; 35 of 39 guard suites and 3 cover crates), through a defect - the
keep reads only a fix-up's first red, not the reds appended later (filed 468 T222; lane-215 kept cover on a crate its fix-up
changed). Re-runs on the fix-up's commit: 3.4, 4.5 and 2.1 min, against a median 3.7 min (1.3 to 11.9) for the day's 15 lint
fix-ups at `full`. No later gate went red in a kept crate or suite. lane-216's landing run went red on the keep itself (no hooks
stamp beside kept suites), cost 11.8 more gate minutes and a wrongful ejection, mended by c93861f36a (r259) and its
misattribution filed as 468 T218. The reach rule's saving is unmeasured: measured again under 468 T223 once 6 or more batches run
at `fixup-partial` with T222 fixed. What would reopen the value: a later gate red in a crate or suite a re-run kept.

**Measured again, 4 of 6** (468 T223, 2026-12-06 ~03:00Z; `docs/records/measurements/2026-12-06/468-t223-partial-rerun/results.md`,
its table `reruns.txt`): lane-218 to lane-221 ran with T222 in the runner (lane-222's fix-up still running). Each answered a tier
review's red, which has no class, so the reach rule alone decided. GUARD SUITES: 36, 61, 47 and 66 of 74 kept, re-runs ran 0 to
299 suite-seconds against 1,259 to 2,923 at the red attempt, no later gate red in a kept suite, every landing pushed. CRATE CHECKS:
0 kept in all four - the `reach` test reads the stamp key's own inputs, so an unreached crate already stands unchanged; rust
cover (156 to 419 s, 34 crates where a fix-up touched rust/guard/shared) was the re-run's longest step. Re-runs 4.1, 6.1, 9.8, 6.3
min. The knob stays `fixup-partial`; the rest measured under 468 T252 (by 468 T251's `measure fixup-reruns`), a review red's class
row priced as 468 T253.

**Measured, 6 of 6** (468 T252, 2026-12-06 ~06:00Z; `docs/records/measurements/2026-12-06/468-t252-partial-rerun/results.md`, its tables
`reruns.txt` and `builder-split.txt`): lane-223 and lane-224 re-ran (5.8 and 7.8 min); lane-222 ended unmerged with main, no
re-run. Rust cover bounds the re-run in 5 of 6, rust lint in lane-224 (306.3 s against cover's 298.8 s), hooks-test in none
(longest shard 10.6 and 18.7 s, 69 and 66 suites kept). lane-224's runner carried 468 T253's review-red row: cover kept 27 of 35
crates, yet its whole rose to 298.8 s, its build 242.9 s. No later gate red in a kept crate or suite. The knob stays
`fixup-partial`. A batch with a fix-up is long for its builder, not its re-run: lane-224 took 100.2 min, its fix-up r273 81.5 of
it (68.0 past the red attempt) - `make lint-fix` 41.1 min over 5 runs, `make crate-checks` 32.1 over 3 (one killed at the
harness's 10-minute background limit and run again), clippy 76% of the whole; lane-223's r270 took 18.0. Levers filed: 468 T262
(`lint --fix` re-linted unchanged crates, 14.4 min in r273), T263 (refuse a builder's background make, 9.9 min in r273, 2 kills in
79 transcripts), T264 (`measure fixup-builders`).

**The fix-up builder measured by a tool** (468 T264, 2026-12-06 ~06:20Z;
`docs/records/measurements/2026-12-06/468-t264-fixup-builders/results.md`, its output `fixup-builders.txt`): `make fixup-builders` reads
every lane fix-up builder of a window - its transcript's make runs, each run's steps from its `Phase` lines, minutes by make
target, the model's rest, runs killed or repeated - and gives T252's hand figures back (r273 lint-fix 41.1 over 5 runs,
crate-checks 32.1 over 3, builder-done 1.3, one kill; r270 13.8, 2.5, 0.5). Over the 4 fix-ups finished 00:00-06:20Z (142.5 min),
`lint --fix` steps took 86.5 min (61%), 37.9 of it inside `make crate-checks`. No new lever priced beyond T262 and T263; filed 468
T266, the tool marking a crate unchanged since its last clean lint, so T262's saving is read per window.

**T262's saving priced by the tool** (468 T266, 2026-12-06 ~06:45Z;
`docs/records/measurements/2026-12-06/468-t266-fixup-lint-unchanged/results.md`, its output `fixup-builders.txt`): `make fixup-builders`
now marks each crate a run lint-fixed `first`, `changed` or `UNCHANGED since <run>`, against its builder's last clean `lint --fix`
of it, from the transcript's edits (`fixup_builders/edits.rs`); `(dep edited)` where only a crate it builds on was edited. Over
T264's 4 finished fix-ups (142.5 min), 9 crate lints (23.6 min) were UNCHANGED, 10.1 min of them with no dependency edited: T262
saves 10.1 to 23.6 min (7% to 17%). It agrees with T252's hand reading of r273 on 6 of its 7 UNCHANGED crates (19.7 of 21.3 min);
the seventh, land at run b (1.65 min), sits in a red run whose per-crate verdict only the builder's log held, so the tool reads it
`first` and errs low. Filed 468 T269, `lint --fix` writing each crate's verdict on a Phase line, so a red run's clean crates
and T262's skips are read; not filed, a builder's `timeout N make` (19 such calls in 50 transcripts, one cut, 2.9 min).

## One repair builder for promotion's ejected commits (the GM, 2026-12-05)

**DECIDED** (the GM, ~18:00Z, dictated: "I actually would like you to make this change now before we move forward"), after he
asked why two ejected commits get two repair builders ("all of the correctness checks are fundamentally things that have the
same shape of repair, which is keep iterating on them until failing correctness checks pass ... So why is two ever better than
one then?"). The session's account of the reasons for two - parallel repairs, each task's own intent, a combined commit coupling
two fixes, the second ejection found only after the first repair began - was weighed in his favor: none is unavoidable (one
commit per task; a late ejection joins the running repair as validation's fix-up takes late units), and repairs are not on
promotion's critical path. Built as 468 T200. Not measured: tokens and minutes per repair builder; the process reviewer's notes
(`docs/process/reviewer-notes.md`) hold the exchange. What would reopen it: a measured cost of the combined repair
(re-ejections from coupled fixes, or a repair's context past its budget).

## The two stages are PROMOTION and VALIDATION; "land" stays generic (the GM, 2026-12-05)

**DECIDED** (the GM, 2026-12-05, dictated): "we say that things land on any branch. So something can land from a builder onto
staging, it can land on develop from staging, and it can land on main from develop, and that's all fine. However, something is
promoted from staging to develop, and it is validated from develop to main. I think that promotion and validation more closely
match what we are talking about in terms of what those steps are doing, and then that allows us to use words like landing or
land more generically."

**Amended** (the GM, the same afternoon, ~17:30Z, dictated): "I am not saying that we need to stop calling something a
correctness tier or that I have any problem with that ... the correctness tier is the checks, and then promotion is the act of
moving something. So you perform the correctness tier checks in order to promote something, and that's all just fine. We don't
need a rename. ... I think that the word check should be generic ... we do checks within the builder and we do checks at the
Correctness tier, and we do checks ... as part of the validation process ... correctness check can remain the thing that we
perform in order to promote something." So, the terms:

- **Promotion** (`staging` -> `develop`) is the ACT of moving; **the correctness tier** (the correctness checks; the code's tier
  `check`, `check-tier-*`) is the CHECKS run in order to promote. Both names stay; they name different things.
- **Validation** (`develop` -> main) is the act of moving a batch onto main, with its own checks (the gate, the review) as part
  of it; the runner that does it stays "the lane" (`make lane`, `land-tier-*`, batches `lane-<n>`).
- **Land** is generic: a hand-in lands on `staging`, a promotion lands on `develop`, a validation lands on main.
- **Check** is generic: a builder's checks, the correctness checks, the validation's checks. "Correctness check" names the
  promotion's.
- The status segment says "promotion queue empty" for an idle promotion (the GM, the same afternoon; 470 T127).
- The status segment opens with the builder slots the system allows, "3 builder slots" ("1 builder slot"), before the two stages
  (the GM, 2026-12-05: "before showing me the promoting stats and the validating stats, I would like to see something like 3
  builder slots"; 470 T150) - the slots, never the builders active, which the GM sees.
- The status segment's words since 470 T155 (the GM, 2026-12-05): "build slots" in place of "builder slots" ("1 build slot"),
  and "queued" in place of "waiting" for both stages ("1 promoting since 7:48 (checking), 1 queued", "validation: 3 queued").
- No rename of any command, knob or code name. The docs' definitions say promotion and validation where they describe the
  moves (CLAUDE.md's three branches, `docs/guidance/process/worktrees.md`'s "The three branches and the switch"), filed as a task. What would
  reopen this: the GM.

## The tooling run before the process reviewer and the Rust port, under stop rules (the GM, 2026-12-04, 470#0)

**DECIDED** (the GM, 2026-12-04, ~13:10Z: "Okay, please raise the soft cap to 70% and proceed with starting the run under those rules now. You are pre-approved to permanently delete the parked old clone and trees when the time comes."). The run builds every tooling task we said we want before the process reviewer and the port resume: feature 463's chain (steps 9-13), 470's and 468's open tasks, and what they file. Engine and map work stay out. Soft cap 70% (hard stop 75%), Julie's account.

**The evidence it converges** (scratchpad filed-closed-by-round.md, defect-severity.md, 2026-12-04, reader agents): 103 filed against 119 closed since 12-03 02:00Z (0.87); REAL defects (a wrong outcome, not lint, wording or a nit) per closed: overnight and round one 0.43, round two 0.21, the rest run 0.65 (coordinator-found lane and hook bugs), round three 0.20. 54 of the 103 were real, 14 trivial ones became their own task, 35 were not defects (planned steps, measurements, speed-ups).

**Stop rules** (the run stops and reports through escalation-check if either trips):
1. REAL-defect filings per closed task over the last 20 closes reach 0.6 or more.
2. The open tooling list fails to shrink across a 6-hour window.

**463 step 13** (the park deleted, the point of no return): pre-approved by the GM in the words above; it still waits for its own precondition (a day of landing on the new layout since step 12, `make layout-check` clean).

**Amended** (the GM, 2026-12-05 ~09:20Z: "we can delete the old clone and old trees as soon as the new layout is confirmed to work and we know they have no unsaved work we want to keep. We don't need to wait a day."). Step 13's precondition is now: the new layout confirmed working (step 12 landed and a batch landed through it since) and nothing unsaved in the park (`make layout-check`: every parked ref and commit reachable from `/diagram`'s refs or `origin`, and no parked tree holding an uncommitted change, untracked file or stash entry). The one-day wait (GUESS: 24 hours) is dropped; 463 T036's line amended to match.

Declined: holding the run for the GM's 1-per-2 bar on every filing (all counts miss it, 0.87 and 0.60; the real-defect count is the one that measures circling, his words: "only if 'defect' means a real defect and not a lint error we're trivially fixing").

**Amended** (the GM, 2026-12-05 ~01:00Z, answering 470#1 after rule 1 tripped at 0.60: "I thought we had relaxed that rule about the ratio"; earlier, 12-04: "I am okay relaxing the specific 1 per 2 requirement so long as we are converging"). The run resumes. Rule 1 (real defects per closed) is REPORTED at each 6-hour check, not a stop; rule 2 (the open tooling list shrinking across 6 hours) is the one that stops the run, as the measure of converging.

**Amended again** (the GM, 2026-12-05 ~13:05Z: "we can stop worrying about that 6 hour window, since I'm home all day today."). The 6-hour checks end: no further TOOLING RUN CHECK is owed, and neither rule stops the run while he is home and watching. The last check (owed #171, 13:00Z) passed: open tooling tasks at develop 14 -> 10 (463 7, 468 2, 470 1, 472 0, 473 0), main 10; its rule 1 measurement was stopped unfinished, being reported only. What would reopen a window: an unattended run again (overnight or away).

**Amended** (the GM, 2026-12-05 ~15:05Z: "also please raise the soft cap to 90%"). The weekly soft cap goes from 70% to 90%, so the hard stop moves from 75% to 95% (`usage_cap.py cap 90`; the account read 58% when it was raised). The run carries on under the new figure. What would lower it again: another word from the GM.

## The host's io is reported, not deciding; its owed steps given back (470 T119, from 470 T118's measurement, 2026-12-05)

**DECIDED** (on the GM's ask, 2026-12-05, with the count held at 2 by "host io full avg300 over 5% for 10 min (13.6% now)": "see
if there's a way to raise builders back up by making sure your disk threshold is a real and important number and not something
misleading or mistaken"). 470 T118 measured that it is neither (`docs/records/measurements/2026-12-04/470-t118-host-io-line/`, the
sampler's 43.5 h, 2026-12-03T03:43Z to 2026-12-05T02:40Z): the host's io full avg300 is this container's own (0.93 of it where
over 5%; the other containers' avg60 max 3.4%), driven by the lane's gate and the tier, not builders (builder checks alone 0.25%
avg10 mean; 1.71 to 1.75 with 1 to 3 trees at work). It was over 5% in 4.0% of samples, and over it builder check spans ran 0.98
of their group's median against 1.00 under; task minutes have Spearman 0.02 with it over 170 tasks (median 9.4 min over 5%
against 9.3 under 1%). The three step-downs sampled left as many trees at work or more, and the io at 9.7-13.8% with none at work.
So the tiers' knob `host-io-report-only` (as 470 T106's `slot-wait-report-only`) is set **on** in `docs/settings/switches.json`: the
host's io still lands on each sample's row and in the step-up's words, but steps nothing down and holds no up, and an owed host
step is given back at the next sample past the step gap (`rust/gate/crates/measure/src/measure/sampler/adjust.rs`, `Deciding`).
Memory (the shared cap and the handout's line) and the process slots stay hard step-down reasons, and a busy other container
stays deciding (its io is not this container's). **Declined:** a raised line - no level of the reading predicted a slower
builder, so any line would be a GUESS standing in for one. **Reopens** if builder check spans or task minutes are measured slower
while the host's io is high, or a step-down is measured lowering it (`docs/process/audits/builder-count-auto.md`).

## A tier review's edge finding is carried as a task, not fixed in place (a prose one fixed in place while its guard reads tripped) - a trial (468 T165, the GM, 2026-12-05)

**DECIDED** (the GM, 2026-12-05, his fifty-fourth message: "is it that our 'fix in place' policy is too rigid ... we end up
applying it to things like 'oh, this mostly works and we could just land this now, but let's go through a time-consuming new fix
that could be a task'?", and his follow-up: "Your other ideas are all good though and I look forward to seeing them proposed";
`docs/process/reviewer-notes.md`). A batch's own tier review finding of class `edge` (and `prose`, but for the guard
below, which holds it back) is carried when
`make tier-review DO=record` records the reply: filed as a task tied to its commit under its change's feature (a trivial one -
a prose title - folded into the next fix-up's list, 468 T152's rule), deferred to it, so it holds nothing and draws no fix-up.
`scope`, `redo` and `interface` findings, `prose` while its guard reads tripped, and every gate red, stay fix-in-place (`tier_review::CARRIED`,
`rust/gate/crates/lane/src/review.rs`'s `record`). Over 2026-11-28 04:10Z to 12-05 04:10Z, 93 findings were fixed in place
(edge 56, prose 23, scope 11, redo 2, interface 1) and 3 carried; a fix-up build took a median 14 min and 21 of 47 checked fix-ups
drew new findings (the session's measurement, 2026-12-05, scratchpad `batches.csv`).

**The deciding metric** (the fifty-third message's rule): landing throughput, changes reaching main per hour through the lane.
**Before:** 240 changes landed by 146 lane batches in the 168 h of 2026-11-28 04:10Z to 12-05 04:10Z, **1.43 an hour** (74 of the
146 landed nothing, 3,031 of 5,071 batch minutes; `batches.csv`'s `landed` column, lane batches with changes).

**The guard** (the forty-ninth message's bar): the tooling class's filed-to-closed ratio, task boxes of features 461-475 on
`staging` (filed: a box first appearing in the window, open, on no tasks file before it; closed: its line ticked or removed; the
method of scratchpad `filed-closed-by-round.md`, script `468-t165/fc.py`). **Before:** **0.92** over the same week (1,104 filed,
1,194 closed, planned decompositions included), **1.53** over its last day (66 filed, 43 closed, 463 T148-T159's planned twelve
among them). Read as the GM set it: if the ratio nears 0.7, prose goes back to fix-in-place. It stands at 0.92, past 0.7, before
the trial begins, so the guard reads TRIPPED at the start: `prose` stays fix-in-place and `edge` alone is carried
(`tier_review::CARRIED = [Edge]`; the tier review's f239 on 01371dec82, which refused an earlier reading that loosened the bar to
"rising past 0.92" - a threshold neither the task line nor the GM set). Prose joins the carried classes only if the GM rules so.

**After:** owed - the same two numbers over the week after this lands, written here beside the before-figures.

## Validation's lint goes back to the small lane (468 T231, measured by its builder, 2026-12-06)

**DECIDED** (T231's line: "keep the width or set it 0"): **set it 0**, built by 468 T256. Measured
(`docs/records/measurements/2026-12-06/468-t231-lint-width/results.md`): in the lane's 15 validations since `LINT_OWN` (2026-12-05T20:16Z
to 2026-12-06T02:35Z, 8 one pass at a time, 7 wide) the static group's wall was `rust cover`'s in 14, the wide lint ending 109-449
s before the cover, so the width cannot shorten the group's wall while the cover runs; interleaved in a pool tree at matched load,
4 runs a side, the wide lint took 154.1 s mean (CPU 169.0 s, 84 units compiled, wide-slot waits 0-109 s) against the lane's 119.3 s
(CPU 60.0 s, 33 units). The cover build started a median 32 s into a wide validation against 12 s before - a reading, not
attributed to the lint's wide slot. **Declined:** a wider width or a shared place (each place re-checks a changed dependency; one
place serializes on cargo's lock). **Reopens** if the cover leaves the static group's critical path (the lint then setting the
wall in most validations).

## The hooks and guards run develop's copy, main's the fallback (477 T45, the GM 2026-12-07; candidate ident HOOK_AND_GUARD_BRANCH, 479)

**The question** (the GM, 2026-12-07): *"Most of the project uses develop, so my intuition is we should use develop as well for
guards and hooks ... does it make sense to switch it over for now until it gets reviewed later?"* The task line's reason: T33, T37
and T38 waited behind a 2h40m stall.

**What was already so** (read 2026-12-07 by T45's builder): the guard BINARY a hook runs has been develop's since 464 T62
(`scripts/hooks/l7r-guard.sh`, "THE TOOLS FROM DEVELOP": `~/.cache/l7r-tools/good`, at develop's tip dcc4a69937 at the time,
`on` naming the coordinator's tree). T33's guard fix (953e14d2ed) reached develop at 01:13Z and main at 01:58Z, so a guard fix
waits for promotion to develop, not for main. What stayed main's: the launcher `scripts/hooks/l7r-hook` and the dispatcher
`l7r-guard.sh` (the `/diagram` mirror's copies, 449 R6). A build that failed kept develop's last good build. A crash of develop's
guard had no fallback: `exec` handed the hook's exit to the harness, where it counted as a non-blocking error and the call went
through unguarded.

**DECIDED** (built by 477 T45):
- **The guards are develop's, the shell main's.** The dispatcher stays main's because it IS the fallback: a develop copy with a
  syntax error exits 2, bash's own code for one. The harness reads exit 2 as a block, so every call of every session would be
  blocked: the lockout itself.
- **The lockout fallback** (the part that cannot be negotiated away): a hook's call runs develop's good guard as a child, its
  input read first. Where that guard crashes (any exit but 0, a pass, and 2, a block: a panic's 101, a signal's 128+n, an exec
  failure's 126), main's own guard answers the same input. The crash is written to the guard log (event `develop-crashed`, with
  its exit) and said on stderr. Where develop's last tools build failed (`~/.cache/l7r-tools/failed`, stamped by
  `lib/tool-source.sh` and cleared by its next good build), main's guard answers without asking develop's. This is the task
  line's literal ask; until T45 the last good develop build answered instead.
- **Pinned** by `tests/hooks/test-l7r-guard.sh` case 6j: a crashing develop guard, one killed by a signal, a stamped failed
  build, and develop's own block and pass passed through. Run against the old wrapper: 5 of the new checks failed (the crash's
  answer, exit and guard-log entry, the signal, the failed build). After the change: 159 passed, 0 failed.
- **Cost**: reading the input first costs about 0.6 ms a hook call. Medians of 80 interleaved calls at a 55-byte input were 3.33
  ms before and 3.96 ms after, under a stub guard at load 76, 2026-12-07. Reproduce: time the HEAD^ and HEAD copies of
  `l7r-guard.sh` with `L7R_GUARD_HOOK=1 L7R_TOOLS_DIR=<a tools fixture>` alternately.

**Not covered**: a develop guard that blocks wrongly with exit 2 (a block is its answer, so no wrapper can tell it from a right
one), and a develop guard that hangs (the harness's hook timeout ends it as a non-blocking error, unguarded). Both are mended by a
revert on develop, as 464 T62 accepted.

**Reopens** if the process reviewer's ruling on HOOK_AND_GUARD_BRANCH (479) takes the guards back to main. It also reopens if a
develop guard's wrong block locks sessions out (the case above that the fallback does not catch), or if the guard log's
`develop-crashed` entries show main's guard answering for long stretches. In that last case main's older guards would be doing
the work, and the last good develop build may be the better fallback for a failed build.

## The guard table's process idents counted before any is written (481 T02, spec FR-004 and SC-003, plan D10 and D11, 2026-12-07)

**DECIDED** by 481's spec and plan, not here: the count is the measurement SC-003 asks to stand before any of 481's idents is
written, so that the idents written later can be checked against it. **Measured** (`docs/records/measurements/2026-12-07/481-t02-count/`,
its `count.jsonl` and `groups.tsv`, at base 0c3bc66dfb): the guard table's 85 rows and the knob table's 33 knobs, each read once
and sorted by hand into the process decisions it enforces, come to 99 idents (91 from rows, 8 from knobs alone), 5 retired, 6
exceptions. **Command**: no one command counts decisions; the rows and knobs by `grep -c` of the tables' lines less their headers,
the idents by `cut -f6 groups.tsv | tr ',' '\n' | grep -v -e '^-$' -e '^idents$' | sort -u | wc -l` (each
cell's comma-separated list split into single idents first), as `count.jsonl` records. **Weighed and not taken**: writing the idents
first and counting what was written (the count would then check nothing). **Falsifier**: 481's written idents differing from
this count by more than the rows the parts re-sort, each difference unexplained in its part's tick note. This entry exists
because the audit register refuses a saved measurement no entry names (451 T320); lane-281's fix-up wrote it.
