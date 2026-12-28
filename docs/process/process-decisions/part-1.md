# How we work, and why: the process decisions with their reasoning and numbers - part 1 of 11

Part 1 of [process-decisions.md](../process-decisions.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T32).

## Open: the talk before the port resumes (449 T437)

The questions raised by the GM on 2026-11-25 (fourteen that day), are listed with their context and the measurements each needs in
`F449/port-talk-agenda.md`. The figures come from `make task-time` (the task time breakdown, 451
T243) and `make where-time`. When the talk decides an item, its entry moves here, and the agenda keeps one line pointing
at it. The fresh session that holds the talk starts from `F449/port-talk-handoff.md` (what landed
overnight, what is closed under the pre-approval, what is the GM's to decide, how to restore a new container).

## The audit register (451 T259)

<!-- PROCESS: MECHANISM_ARRIVES_WITH_AUDIT.prose_by_hand -->
<!-- PROCESS: MECHANISM_ARRIVES_WITH_AUDIT.overdue_listed -->
<!-- PROCESS: MECHANISM_ARRIVES_WITH_AUDIT.asked_at_landing -->
Every optimization or procedure that costs time or tokens has an entry under `docs/process/audits/` (one Markdown file each: what it is
for, the measurement that justified it with its date and command, its falsifier, a trial's naming also what must not get worse
(`NO_SINGLE_MEASURE_IS_THE_AIM.second_thing_named`), and threshold, its cost source in `make task-time`,
when it was last audited and its cadence). A `cost:` or `measurement:` that states time says of each figure whether work waits on it, it
runs beside the work, or that was not measured, and never adds them (the GM, 2026-12-23, RN-243; an older entry says it at its next
audit, and until then reads as not measured). `make audits` lists them, the overdue first. A decision here that adds such a mechanism
adds its entry; the push refuses a new guard module, threshold constant, gate-chain target, landing step (a push check, a
`make land` phase, a landing gate script, one more first-pass refusal, or a script newly called from `make land`'s or
`make land-tooling`'s recipe or the push's scripts, 451 T269) or agent file without one. An option declined (the next section) gets a
`kind: declined` entry, its falsifier what would reopen it, audited on its cadence like the rest; the mechanisms in force that
no entry names yet are `make audits`' BACKFILL list (451 T260).

## Decisions NOT to do something are recorded the same way (the GM, 2026-11-25)

The GM, `F451/request.md`, "2026-11-25: the audit register (451 T259)". An option weighed and declined gets an entry
here like any decision: the question, the option, the GM's words or the measurement that declined it (dated, with its
reproducing command), and **what would reopen it** - the measurement or change that would make it worth doing (the declined
option's falsifier). A later session that wants the option starts from its entry and shows the reopening condition holds.
This file is loaded on demand, so a declined option recorded here costs no auto-loaded context (the user-level rule to drop
"we considered X" from auto-loaded docs still holds for those files).

### Declined so far

- **Raising the builders' context cap to 600k** (declined 2026-11-25 on measurement: across 61,271 builder turns since
  2026-11-19, time a wash at every size from 300k to 800k and tokens favoring the handoff, 33% fewer at 300k; method in
  F449/port-talk-agenda.md item 12). Reopens if the handoffs' re-read minutes exceed the slow-turn minutes
  they save by more than noise AND tokens stop favoring the handoff.
- **A terse output style for the main session** (not adopted 2026-11-25: the main session is about 8% of output tokens, most of
  it reasoning, briefs and commands, and the GM likes the conversational style). Reopens if the main session's visible reply
  tokens become a significant share of the day's output. The GM, 2026-11-26, `F503/rulings-2026-11-26/part-2.md`, "A terse output style for the main session (2026-11-26)"
- **Shallow clones** (not adopted 2026-11-25: a clone's git history is 404 MB; the disk was the build caches). Reopens if the
  object store grows past a gigabyte or so.
- **The pool-idle Stop's ranking keyed finer** (declined 2026-12-10 on measurement, 477 T339: the lane runner's housekeeping
  lines left out of the kept ranking's print serve 3 more of 258 Stop pairs; kept in parts, the steps fed by the pool or a ref
  rank afresh on 155 of 258; `docs/process/audits/declined-pool-idle-ranking-parts.md`,
  `docs/process/POOL_TREES_KEPT_BUSY/measurements/2026-12-10/477-t339-pool-idle-miss/`). Reopens on the audit entry's falsifier.

- **Three build levers for disk and time** (declined 2026-11-26 on measurement, the talk's item 9; the GM's pre-approval of
  2026-11-25 adopts a lever only where no build or test time is lost beyond noise). Measured on a worktree of main, 22 cores,
  the gate family (28 crates) and the guard family, cold and a one-file warm rebuild, median of 3:
  `docs/process/RUST_BUILD_SETTINGS/measurements/2026-11-26/build-levers/` (`m9-results.md` the table and each command, `m9-run.sh` the runner).
  - *Line-table debug info* in place of today's none (`rust/Cargo.toml` `[profile.dev] debug = 0`, 451 T246, already the
    lighter setting): cold +12-14%, warm +1-25%, target disk +76-114%. Reopens if a tool comes to need DWARF (coverage does
    not: it instruments).
  - *Incremental builds off* (`CARGO_INCREMENTAL=0`): target disk -81%, cold -5-9%, but a one-file rebuild 55 s to 363 s
    (gate) and 24 s to 100 s (guard). Reopens only for a tree that builds once and is thrown away.
  - *A shared compiler cache* (sccache 0.13.0, installed, unused): 0 hits of 18 cacheable calls in a fresh target directory
    after priming, cold +23%, no disk saved (guard family only). **Reopened 2026-12-25** (S158,
    `docs/process/RUST_BUILD_SETTINGS/measurements/2026-12-25/standalone-s158-shared-cache/`): the target directory's path was in the key, and sccache
    0.23.0 leaves it out; a trial for a task's first build is filed as S1527.
  - *Dropping a tree's coverage build at each landing*: free for a worktree that ends at its landing (the sweep already takes a
    removed worktree's build directory, 451 T245); for a tree that lands again each drop costs a cold coverage build, up to
    512 s against 123 s warm, to free about 41 GB (the session clone) and 24 GB (the landing tree). Declined under the
    pre-approval, and by the GM's own word, 2026-11-26, `F503/rulings-2026-11-26/part-2.md`, "Three build levers for disk and time (2026-11-26)". Reopens only on his word.
  - THE PRINCIPLE, for every disk rule (the GM, 2026-11-26, on an idle cache the host session's scan had found), `F451/request.md`, "2026-11-26: the disk work and the principle behind it (451 T301, T278)". A cache is evicted for being unreusable (its tree removed, its hashes no live build
    configuration can produce) or under real disk pressure (below 20% free), never for being idle (451 T278, T301). What the
    measurement found instead: 20 of cover-gate's 21 GB of incremental data is stale variants (the sweep keeps 16 a crate,
    after 12 idle hours); pruning them sooner is 451 T278.

- **Building the fix beside its reproduction** (declined 2026-11-26 on measurement; the GM's question that day, `F503/rulings-2026-11-26/part-2.md`, "Building the fix beside its reproduction (2026-11-26)"). Over 47 defect fixes of 2026-11-24..26 (42 builder
  chains; `F449/measurements/2026-11-26/split-reproduction/m16-results.md`, its scripts beside it): the diagnosis in the brief was
  confirmed in 18, narrowed or widened in 13, wrong in 8 and no defect in 3; the reproduction is 2 to 4 minutes of a 34-minute
  median; a split would have saved 4 to 38 wall minutes of 1,440 builder-minutes (0.3% to 2.6%) for about 480 extra
  builder-minutes, about 200 of them thrown away. A brief that states its cause as fact was still wrong one time in six; the
  15 tasks whose cause an earlier builder had measured were never wrong but had the least reproduction to skip. What the
  measurement found instead: 65% of builder-minutes fall after the fix is first written (the plan section, review rounds,
  checks, rework) - 451 T308. Reopens if reproduction comes to be a large share of a task (a class of defect that takes tens of
  minutes to reproduce) - then for that class only, and only where the cause is already measured.
- **The escalation check on Sonnet** (not adopted 2026-11-26 on its trial; the GM had pre-approved it *"if your measurements
  show that it is just as effective"*). By the project's model-trial method, four recorded drafts replayed three times a tier
  (`docs/process/GM_ESCALATIONS_FILTERED/measurements/2026-11-26/escalation-levers/m14-results.md`): Sonnet cut a question the recorded
  verdict had sent to the GM, and that he did answer (the aqueduct's banks), in 3 of 3 runs - the strict rule is no such miss - and it was
  not cheaper: 2.7 times the input tokens and 2.7 times the seconds. Reopens on a new trial after the check itself is made steadier (next
  entry's finding), with drafts that hold several recorded CUTs.
- **The escalation check on a narrower bundle** (not adopted 2026-11-26 on the same trial; pre-approved *"if the metrics we
  gather demonstrate their effectiveness"*, the rule being that its verdicts do not change). Input fell 42% and 69% on the two
  drafts tried, and item rulings were no further from the recorded verdict than the full-repository control, but three catches
  the full runs made were lost in every bundle run (two of them gaps in how the bundle was built). Reopens with a bundle
  builder that takes whole heading sections and always includes the decision entry and the pre-approval paragraph, tried again.
  THE FINDING THAT MATTERS MORE, open for the GM: on its pinned tier the check agreed with its own recorded rulings on 53% of
  items across twelve replays and cut something the recorded verdict had sent to him in 5 of 12 runs - the filter that decides
  what reaches him varies run to run.
- **A merge driver for a feature's `tasks.md` and `plan.md`, and one file a task** (declined 2026-11-26 by the GM, `F459/request.md`, "The GM's request (verbatim)").
  Within one session `make carry` keeps both sides (451 T289); across sessions no two append to one feature's files. One file a
  task stays a question of how features are laid out, for the structural discussion, not of conflicts. **Closed 2026-12-19**: the GM
  took one file a task (F498); [part-11.md](part-11.md), "Every task is a file of its own".
- **A session's own edits in a pool tree ("worktrees always")** (declined 2026-11-26, talked through with the GM): the rule is
  one writer a tree, not everything in a worktree - the clone is the session's tree and must exist as the place work is carried
  into and landed from; a tree for a one-line edit would add a handout, a carry and a release to the cheapest changes; the
  danger was two writers in one tree, which one writer a tree removes (451 T302). Reopens if the session's own edits come to
  collide with carries or gates in the clone. *(History: since 463's cutover, 2026-12-02, the session's own tree is itself a
  worktree, `/diagram/.worktrees/coordinator`, the pool's reserved `coordinator` entry; the session still edits there, never in a
  pool tree, so one writer a tree stands.)*
- **Keeping a builder alive for follow-up** (declined 2026-11-26 by the GM, `F451/request.md`, "2026-11-26: two tiers of checking, and the plan review's later rounds (451 T308)"): a later fix, a gate failure or even a design that proved wrong, goes to a fresh agent briefed from the plan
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

**Decided** - adopted: the form `scripts/gates/builder-green.sh` prints to a builder on each kept green (a page of its own until S2531). The GM, 2026-11-25, `F503/rulings-2026-11-25.md`, "The builders' report has a fixed format (2026-11-25)" (item 14's report format, adopted if shorter with nothing lost), and 2026-11-26, `F503/rulings-2026-11-26/part-2.md`, "The builders' report has a fixed format (2026-11-26)".

**Measurement** (2026-11-26, read-only over the coordinating session's transcript;
`docs/process/BUILDER_REPORT_FIXED_FORMAT/measurements/2026-11-26/report-format/`,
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
