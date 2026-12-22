# 502-lane-builder-followups-9 - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-22 -->
### T22 (the GM's sign-off of 495's question lists, 2026-12-22)

- **Approach**: the Rules Check of `.tooling/templates/plan-template.md` keeps three gates, their words unchanged: the historical
  grounding bookends, the GM's setting, and placed right, never repaired. An opening paragraph says why only three, and where the
  rest are asked. `docs/process/feature-work/part-1.md`'s sentence on the Rules Check says the same. No rule is dropped from the project: each cut
  gate was a second copy, and its home was read on 2026-12-22 and still states it (the list below).

Each gate cut, and where its rule stands:

- A fix names its cause and the class it closes: `scripts/container/builder/fix.md`, "FIX THE CAUSE, NOT THE SYMPTOM", read by every
  fix builder. The gate was added on 2026-12-21, after the signed text was written (2026-12-19), so that text did not weigh it; it is
  cut because the task line names the three to keep, and the report tells the session.
- A changed page is looked at as the GM sees it: `docs/guidance/engine/interactive-page.md`.
- One home for the GM's words: `docs/gm-rulings.md`, its opening.
- The GM's writing is not edited: `docs/process/GM_SOURCE_BLOCKS_UNEDITABLE/`.
- Verified before it is reported done: `CLAUDE.md`, "Verification and iteration"; `docs/guidance/engine/loop.md`, "A generator
  feature". The template's Technical Context still asks for the two steps.
- Direct voice: `docs/guidance/maps/modals-particular.md`, P5.
- How the code is written: `docs/guidance/engine/rust-code.md`, `docs/guidance/engine/performance/part-1.md`, `COVERAGE_FLOOR_FULL`,
  `FILE_LINE_CAP`.
- Decisions recorded for the reader: `docs/guidance/research/research-doctrine.md`, and the "Decisions Recorded" table of
  `.tooling/templates/spec-template.md`.
- No known regressions, and defects are fixed where they are found: `docs/process/feature-work/part-2.md`.

### T22 Approach (checklist part A)

1. **The goal, in the world.** Whoever drafts a feature's first plan answers the questions that need judgment, not a list of rules held elsewhere.
2. **The constraints.** The task line's three gates; no rule lost from the project.
3. **Where each comes from.** G: the sign-off of 2026-12-22 in `specs/495-task-procedures-by-kind-3/request.md` (its entry T43 round 4), which covers the suggestion in `question-lists/checklists-in-use.md`, section Plan template's rules check.
4. **Do they describe the world here?** Yes: each cut gate's home was opened and holds the rule.
5. **The order.** Nothing waits for it.
6. **The exits.** Green: the Rules Check holds the three gates and `make builder-checks` passes. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none
8. **The budget.** One landing.
9. **Done, measured.** The Rules Check holds three gates, and every document naming it still says what it holds.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** Not a fix: a cut the GM approved.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T22 Filing checklist (in place of the plan review)

1. **Every figure the line names.** none: it names no figure
2. **The population and the share sampled.** the plan template's one rules check, every rule of it read
3. **What it must run before.** nothing waits for it
4. **What is left and where filed.** Nothing left.
<!-- plan-archive: archived 2026-12-22 -->
### T03 (the GM signed the question lists off on 2026-12-22; 495's spec/02-filings-after-sign-off.md, filing A)

- **Approach**: documents alone. The nine files the line names move by `git mv` to `docs/process/question-lists/`, seven of them
  unchanged to the byte (observed 2026-12-22, method: `git diff HEAD -M --stat`). `hooks.md` gains question 10, its row, and the
  lighter way for a small change; `measurements.md` gains the message to the GM (question 3), the small case with a known answer
  (question 9) and the quick count's own questions. In both, the opening line, the notes that a point was "put to the GM below" and
  the closing questions to him now say what he settled. `answering.md` is new and holds the four rules from `review.md`; `CLAUDE.md` is
  new, the folder's index. `review.md` stays in 495, its words unchanged and its links pointed at the new home, and
  `checklists-in-use.md` stays as it was. 498 T20's line, open, names the new path of `changeover.md`.
- **Choices**: the folder; question 10 asked of a standing hook as well as a new or changed one, as the sign-off names no exception;
  its DEEPER WHEN line, written in the form of the others; and a quick count described as one figure, with nothing compared and no tool
  changed, from the list's own columns.
- **The seven keep their opening lines**, which still call them drafts not in force, because the task line says nothing else in them
  changes. The folder's index says that this was true before the sign-off and is not now.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| documents alone | none: no code | none | none | none |

### T03 Approach (checklist part A)

1. **The goal, in the world.** Whoever answers or attaches a question list finds the signed-off text in one lasting folder, with the changes the GM agreed to.
2. **The constraints.** The task line; 495 FR-008 and its filing A; `review.md` and `checklists-in-use.md` stay as the record of what he signed.
3. **Where each comes from.** G: 495's request.md, the sign-off of 2026-12-22 and his acceptance of the suggestions. The new home and the moved collections are choices of 495's filing A.
4. **Do they describe the world here?** Yes: the files stood as the line says (observed 2026-12-22, method: `git grep question-lists` and the nine files' links).
5. **The order.** After 500 T93 by the filing, which is still open in this tree; it renames a heading of the approach checklist, and none of the nine files names that heading (observed 2026-12-22, method: `git grep -i "when work resists"`). Before T04.
6. **The exits.** Green: every relative link of the moved and changed pages resolves, and the first tier passes. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none
8. **The budget.** One landing.
9. **Done, measured.** The files the line names are in the new folder, the agreed changes are in the lists, and no open task names a moved file's old path (observed 2026-12-22, method: `git grep question-lists` over the open tasks).
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** Not a defect: agreed changes and a move.

**Found and left?**

- Question 10 is settled by a week of real commands, and no tool replays one: `make hookbench` keeps only commands with a British spelling or a forbidden dash. Visible effect: a hook's author gathers the week by hand. Not fixed here: it is code, and this is a light tree. Filed as T24; lands before T07.

**Performance work?** no

**Decided by a measurement?** no

### T03 Filing checklist (in place of the plan review)

1. **Every figure the line names.** none to measure: the numbers on the line are the lists' own question numbers
2. **The population and the share sampled.** the nine files of specs/495-task-procedures-by-kind-3/question-lists the line names: hooks.md and measurements.md read whole, the seven moved unchanged searched for links, status lines and headings, not read whole (observed 2026-12-22, method: this task's own reads); review.md and checklists-in-use.md stay where they are
3. **What it must run before.** 495's step 4: the task that attaches a list to a task, the first to read the lists from their new home; it runs after 500 T93
4. **What is left and where filed.** the tool that replays a week of real commands for question 10, filed as T24

<!-- plan-archive: archived 2026-12-22 -->
### T27 (one search model for every tree: each search loaded its own, and a lock held all research to one search, 2026-12-22)

- **Approach**: `l7r-embed serve` holds no model now. It relays each batch of texts (`rust/embed/src/relay.rs`) to one `l7r-embed host`
  (`rust/embed/src/host.rs`), which the first search starts, which answers one request a connection in the order they come, and which
  ends after 120 s with no caller (`L7R_EMBED_IDLE_S`, a GUESS knob). The gate's side and its protocol are unchanged.
- **Cause**: the model belonged to the search's own process, so N searches held N models, 1.13 GB each (measured 2026-12-22 (the task
  line's own reading)), and only a lock around the whole search, its compile and its scan of the archive included, could keep them to one.
- **Sites sharing it**: `git grep "embed serve"` finds one caller, `rust/gate/crates/semantic/src/embed.rs`, which `make research-search`,
  `make semantic-find` and `make semantic-index` all go through; all three share the server. No other program here loads a model.
- **The decisions**:
  1. The server's name is a Linux abstract socket, taken before the model loads. One process alone can hold it and it is free when that
     process dies, so two servers of one code never both load.
  2. The name hashes the options and the crate's sources. Trees on the same code share a server, and a tree with an edited embedder is
     never answered by other code's vectors. The container still holds ONE model: the server takes 501 T97's machine-wide place
     (`rust/embed/src/places.rs`, the knob `embed-places`, 1), which each `serve` took before, from before the load until the model is
     dropped. A server that finds it taken loads nothing, keeps its callers queued and marks that it waits; the holder, seeing the mark,
     ends after 2 s (a GUESS knob) with no caller of its own, not after its idle time. A long index build therefore keeps its turn to its
     end, as it does today, and so do searches of one code that keep coming with no pause of 2 s (a GUESS knob).
  3. One batch of 8 a connection, so an index build lets other searches in between its batches; the vectors are the same, since
     the batches are cut where they were.
  4. A server gone before it answers is NOT started again; the search ends saying so. The first form asked twice, and memguard killed its
     server on 2026-12-22 at 1:46 PM with a notice that no program may start it again at the same size.
  5. The server starts through a line of bash that closes every inherited file. Without it, a server started under `flock` or a build
     slot would hold that lock until it went idle.
  6. `L7R_EMBED_IDLE_S` 120, the 60 s to take the name, the 10 s for a quiet caller and the 3 s a waiter's mark lasts are GUESS knobs,
     recorded in `docs/process/audits/research-queues.md`.
  7. T97 let a waiting search that was killed load nothing. A waiting server cannot tell whether a queued caller still lives, so it does
     take its turn and load; nobody takes its answers, and it ends 2 s later (a GUESS knob). It holds the one place meanwhile, never a
     second model.
  8. A caller that connects in the moment between an idle server's last look and its end is told the server stopped, and searches again by
     hand: the server lets its name go straight after that look, before it frees the model, so the moment is a few instructions long.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| none: no map code | n/a | n/a | n/a | n/a |

### T27 Approach (checklist part A)

1. **The goal, in the world.** Any number of research sessions search the archive at once, and the container holds one model.
2. **The constraints.** The container's 11.0 GB cap (observed 2026-12-22, method: memguard's notice); the same vectors as before; a search in one tree never waits on another tree's compile.
3. **Where each comes from.** G: the GM, 2026-12-22, wants several research tasks at once, the archive search throttled for its memory
   (`specs/488-money-horses-arms-street-food/request.md`). O: the task line's figures; memguard's notices.
4. **Do they describe the world here?** Yes: memguard killed copies on 2026-12-21 and 2026-12-22 (the task line), and T27's own server.
5. **The order.** Before the lock leaves the research briefs (T41).
6. **The exits.** Green: the tests below, then T41's figures. Red: what failed recorded and the task set down, a claim that it cannot be
   done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** By tests on a stand-in network: four servers started at once load one model; servers of
   different code never hold two; a model no caller waits for any more is let go at once; three searches at once get the vectors
   of one process; a killed server is started no second time; a server inherits no file. On the real model, one search alone
   held one model, 1,040 MB at its peak, and took 176.4 s on a machine stalled for memory (measured 2026-12-22 (the first form, VmRSS summed
   over the tree's `l7r-embed` processes each 0.1 s)). NOT measured: two and three searches at once, and the final form on the real model. The archive
   searches are on hold for memory (`specs/504-money-servants-carriers-incomes/briefs/launch.md` on staging). The one search above, and a
   second that was stopped, ran before the builder had read that line. Both figures are T41's.
10. **Before moving a constant.** n/a, no claim rests on one.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a map defect: it stops searches killing one another and waiting on one another.

**Found and left?**

- The lock stays in 504's briefs, and two and three searches at once are unmeasured. Not fixed here: the hold on archive searches forbids
  the run, and a tree whose base lacks this commit still loads a model a search. Filed as T41.

**Performance work?** no - it is memory and correctness of concurrent searches; T41 takes the minutes against the lock's.

**Decided by a measurement?** no - the design follows from the task line's figures; T41 decides whether the lock goes.
<!-- plan-archive: archived 2026-12-22 -->
### T34 (check-3583, 2026-12-22: a crate split off tested every crate)

- **Approach**: `rustc/changed/shift.rs` reads `rust/Cargo.toml` and `rust/Cargo.lock` at the delta's two ends, and `changed::owns`
  asks it in place of "one of the workspace's files moved". A crate is left out where its lock entry resolves to the same packages,
  every outside package it reaches is the same entry, and no shared dependency or profile override that moved names one it reaches.
- **The cause**: `owns` took a change of either file as every crate's own input, reading its name and never what changed in it.
- **Every site of that cause**, `git grep` for `kept::WORKSPACE` and `owns(`, 2026-12-22: `owns` is asked by the `--own` pick (the
  promotion's tests, both tiers' lint), by `test --reaching` (a builder's own-crate tests) and by an `untouched` keep across a
  fix-up; all three now read the change. The kept keys (`kept.rs`, `kept/run_key.rs`, `kept/alone.rs`) hash the files whole still: T43.
- **What stays every crate's**: `[workspace.lints]`, a profile, `resolver`, `[patch]`, the toolchain, `.cargo/config.toml`, clippy's
  file, and any end or line the reader cannot read. So a form it does not know costs time, never a missed test.
- **One end alone**: a package or a shared entry added or gone reaches a crate only through a manifest that names it, and that manifest is its
  crate's own file. That is what leaves the rest out of a split. An override added, gone or changed picks every crate that reaches the
  package it names, unless that package is itself new or gone, as a split's own is.
- **The log**: a second line names each crate left out and why, only where a workspace file moved.
- **Measured** (2026-12-22, method: the pick run over clones at the three snapshots, each against the `develop` its `snapshot` line
  names; the run's own line for "before"):

| check | what moved | tested before | tested now | linted now |
|---|---|---|---|---|
| check-3583 | one crate split off, 3 lock entries | 76 of 76, 110.8 min, measured 2026-12-22 (`lane.jsonl`) | 11 of 78 | 6 of 78 |
| check-3510 | the guard's split, members and overrides | 75 of 75 | 22 of 77 | 11 of 77 |
| check-3551 | one comment line in the manifest | 75 of 75 | 22 of 77 | 8 of 77 |

  The replay counts the two map crates the runs held out, observed 2026-12-22, method: both lines' totals. Of the 11, observed 2026-12-22,
  method: the change's files and the manifests' `reads`, five hold changed files (`lane_dispatch`, `reviews`,
  `task_add`, `wait_reply`, the reviews' program), `plan` compiles the lock in, and five declare reads the change touched.

### T34 Approach (checklist part A)

1. **The goal, in the world.** A promotion that adds a crate tests the crates it touched, and says why it left each other one.
2. **The constraints.** The task line: a crate whose own resolved dependencies are the same is not picked, nor by a member line; a
   changed profile, toolchain or shared dependency picks all it reaches. The GM's 461 T188 rule: dependents run at develop-to-main.
3. **Where each comes from.** G: the task line and 461 T188. O: the runs' `lane.jsonl` lines and attempt logs.
4. **Do they describe the world here?** Yes: the three real changes replayed, above.
5. **The order.** Before the next crate split; 501 T98 and 491's bundle touch the same crate and meet these edits at their hand-in.
6. **The exits.** Green: `make builder-checks` over `rustc` and `lane_batch`. Red: what failed recorded and the task set down, a claim that
   it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The table above, and the tests: a split, thirteen lock changes, twenty-one manifest changes, an unreadable end.
10. **Before moving a constant.** n/a: none moved.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Seen in a run: check-3583 held every promotion behind it for 110.8 min, measured 2026-12-22 (`lane.jsonl`).

**Found and left?**

- The kept keys hash both files whole, so a landing after a split runs every crate's tests, coverage and lint again. Not fixed here:
  that rerun is the backstop the GM set at develop-to-main, so its cost and its risk are weighed first. Filed as T43; lands before T35.

**Performance work?** yes: fewer crates tested a promotion. No engine speed is touched.

**Decided by a measurement?** Yes: the pick reads what changed, adopted. `docs/process/audits/check-tier-checks.md` ("A workspace manifest's
change picks the crates it reaches") records it. No results file saved.

