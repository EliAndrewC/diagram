A plan is written after its spec's review, and nothing else reads it before its tasks are built: a plan decision that narrows
what the GM asked would reach the ticked tasks and the landing unchecked. So the tick, the one step every finished task takes,
asks that an independent reviewer has ruled on the plan blocks the task answers for. The gate checks that a review is RECORDED
and CURRENT, never that it was good; the judgment is the reviewer's.

- **`tick_held`: a task is finished at its tick, so the review is asked there.** It holds whatever the feature's age or how
  many of its boxes are ticked: a narrowing is presumed wrong until ruled. A feature with tasks and no `plan.md` is held too:
  its decisions are written in the plan, which the reviewer reads, and nowhere else. Do
  instead: `make plan-delta F=<n>` bundles the owed blocks for a `spec-fidelity` MODE 4 review; a BLOCKED block is withdrawn
  or overruled in `plan.md`, which owes a new review; a missing plan is written. A tick that cannot ask the gate is a tick
  like any other: the landing's first pass and `make builder-done`'s hand-in ask the same check.
  - Its limit: the reviewer reads the plan, so a narrowing written only in code, never in the plan, is not reached.
- **`push_held`: a box can be ticked by a hand edit of `tasks.md`, which no tick refuses.** The push reads, at HEAD, each
  feature whose `specs/` directory the delta touches, its open and archived boxes together. It waits for a ticked task, not
  for the plan's first push, because a plan still being written is pushed as it goes and decides nothing yet.
- **`tick_scope` and `push_scope`: each builder's review clears its own section alone.** Under review-tier `builder` the
  sections of other tasks, written in parallel, are always owed somewhere in a busy feature, so a tick or push held on them
  would never pass. A tick answers for what it lands and relies on: its section, and the ticked sections and `D<n>` blocks it
  cites. A push answers for what it lands and what it changes; a block it leaves as it was is the tick's to name and `make
  plan-delta`'s to bundle. An open task's section is reviewed when its own task is decided, before its own tick, not another's.
- **`blocks_judged`: a verdict per block, so one edit owes the review of that block alone.** A block is a heading's text up
  to the next heading; its verdict stands at its digest, and a typo-scale change from the text it had then keeps it, that
  text read from the plan's git history and kept under `TEXTS_CAP` (a text past it costs a refetch, never a wrong answer). A
  section declared `**Wording only.**` decides nothing new, so it owes nothing, and a `**D<n> - ` line beside it undoes the
  declaration. A `make task-add` stub not yet written decides nothing either: it is owed by its own tick alone, never in
  another task's review. A block deleted by hand is a change like any other; one the archive moved to `plan-done.md` is not.
- **`build_half_later`: a build half's section is its closing half's to write.** Its hand-in asks neither the plan gate nor
  the Approach block of the task; every other ask stands, and the closing half's hand-in and the tick owe the section.
- **`builder_tier`: the review is asked where the switch says it is done.** At review-tier `builder` each builder writes its
  plan section and has it reviewed before it hands in; past it a builder's task owes no plan section, its commit's
  `Decisions:` list is read by the tier's batched review, and the push asks that review of the lane's snapshot batch instead
  (at develop-to-main, its rows `tier-review-owed` and `tier-review-red`). The tier is the one the task's brief carried, since
  a switch is never applied to work briefed before it; a brief with no tier reads by its time against the switch.
- **`reviewer_records`: the author reads what it meant, not what it wrote.** The reviewer is given the GM's `request.md`
  verbatim beside the spec and the plan and finds the decisions itself, every one the spec does not settle. `make plan-verdict` declines without `AS=spec-fidelity`. Its limit: nothing tells one shell from another,
  so the declaration is recorded, not proven.
- **`escape_when_held`: an escape is read by what it stood aside.** `PLAN_REVIEW_OK="<reason>"`, two words and eight
  characters, is for a plan whose review stands where the record cannot show it, such as a review run at a tier
  the gate does not read; a round arbiter's accept needs none, since its recording marks the blocks CLEAR. It is asked after the gate, so a reason carried from push to push where nothing is owed is
  told to drop it and written nowhere; an honored one goes to the guard log and the bypass records with each feature, rule and
  block held, which `make audit` lists.
- **`other_holds`: what the two neighbors hold is not a tick.** The builder-stop hold keeps a builder working until its
  section is decided, and `make decide`'s deferral form asks a found defect be filed; the first reads the same review store and the
  second's escape is logged as `plan-gate`, but neither refuses a tick or a push, and neither cites this decision.
