A plan is written after its spec's review, and nothing else reads it before its tasks are built: a plan decision that narrows
what the GM asked would reach the ticked tasks and the landing unchecked. So the tick, the one step every finished task takes,
asks that an independent reviewer has ruled on the plan blocks the task answers for.

- **`tick_held`: a task is finished at its tick, so the review is asked there.** It holds whatever the feature's age or how
  many of its boxes are ticked: a narrowing is presumed wrong until ruled. A feature with tasks and no `plan.md` is held too:
  its decisions are written in the plan, which the reviewer reads, and nowhere else. The landing's first pass and `make
  builder-done`'s hand-in ask the same check, so a builder meets the refusal in its own tree, where it can answer it. Do
  instead: the task's own section owed, `make decide F=<n> T=<task>` prints its review's dispatch; a cited block owed, `make
  plan-delta F=<n>` bundles it for a `spec-fidelity` MODE 4 review; a BLOCKED block is withdrawn or overruled in `plan.md`,
  which owes a new review; a missing plan is written.
  - Its limit: the reviewer reads the plan, so a narrowing written only in code, never in the plan, is not reached.
- **`push_held`: a box can be ticked by a hand edit of `tasks.md`, which no tick refuses.** It is asked where the spec's
  review gate is, by the push to `main` (`sync-with-main`), the moment work becomes everyone's, and by each first pass, a
  landing's and a hand-in's, over its delta. It reads, at HEAD, each feature whose `specs/` directory the delta touches, its
  open and archived boxes together, and only a feature with a ticked task: until one is ticked, no plan decision has reached
  built work. Do instead: as `tick_held`'s.
- **`tick_scope` and `push_scope`: each builder's review clears its own section alone.** A tick answers for what it lands and
  relies on: its section, and the ticked sections and `D<n>` blocks it cites. A bundle's one section (`### T05, T06, T07`) is
  each member's, and its one verdict each member's; `make decide` refuses a member that keeps a section of its own, naming the
  bundle's command. A block is its section's task's even where its heading names another task, a ticked one too; a heading
  that is no task's own answers to the tick of the task it names. A push answers for what it lands and what it
  changes; a block it leaves as it was is the tick's to name and `make plan-delta`'s to bundle. An open task's section is
  reviewed when its own task is decided, before its own tick, not another's.
- **`blocks_judged`: a verdict per block, so one edit owes the review of that block alone.** A block is a heading's text up
  to the next heading. Its verdict stands for the text the reviewer read, so an edit made while the review runs gets the
  record refused. A typo-scale change keeps it: the same number of words, at most three replaced, each by a near spelling
  (one letter in a word of four or fewer, two otherwise), none a digit, a number word, a quantifier or a negation; whitespace,
  wrapping, case and punctuation are free. "Two" to "ten" or "all" to "any" changes a decision in a letter or two, and a
  missed decision is the failure this gate exists for; why three words is unexplained. The earlier text is read from the
  plan's git history and kept under `TEXTS_CAP` (a text past it costs a refetch, never a wrong answer). A section declared
  `**Wording only.**` decides nothing new, so it owes nothing, and a `**D<n> - ` line beside it undoes the declaration. A
  `make task-add` stub not yet written decides nothing either: it is owed by its own tick alone. A removed block is owed, as
  any change, unless it was moved unchanged to `plan-done.md` or a `plan/` part, or it was the unfilled stub of a task closed
  withdrawn (`make task-withdraw`'s dated box) or built inside another's, its earlier text read from the history: where the
  history holds no earlier text, the removed block is owed. A filled block removed is owed whatever its box says. A block of a
  task's own removed, the template heading it replaced when it filled its section among them, is answered by that section's
  CLEAR verdict and owes nothing more.
- **`build_half_later`: a build half's section is its closing half's to write.** Its hand-in asks neither the plan gate nor
  the Approach block of the task; every other ask stands, and the closing half's hand-in and the tick owe the section. A
  measurement's hand-in owes its section as a fix's does.
- **`builder_tier`: the review is asked where the switch says it is done.** Where it is done is a recorded knob the process
  reviewer can move on its measurements, so the gate reads the knob rather than fixing one place. At review-tier `builder` each builder writes its
  plan section and has it reviewed before it hands in; past it a builder's task owes no plan section and its commit's
  `Decisions:` list is read by the tier's batched review. The tick reads the tier on its task's last brief line, since a
  switch is never applied to work briefed before it: a line written before briefs recorded a tier reads by its time against
  the first brief at `builder`, since a task briefed at `builder` owes its section's review whether or not its line says so,
  and a task no brief names, the session's own work, reads the tier in force. The push reads
  the tier in force: at `develop-to-main`, with hand-in base `staged`, the push the lane makes for a snapshot batch owes one
  row while the batch's review is owed (`tier-review-owed`, its row naming `make tier-review DO=bundle`) or has findings
  open (`tier-review-red`, the fix-up builder's, then `make tier-review DO=fixed`). A finding on a change the batch ejected is
  answered by the ejection. An `origin` batch (hand-in base `origin/main`) and a push naming no batch (by hand, or a tooling
  landing) owe nothing: the batched review runs once over each develop-to-main snapshot batch under the staged base, so
  neither has one to ask. Why `staged-to-develop` owes nothing at the push is unexplained. The lane's
  runner asks the same state before it gates, so the push holds only a batch that went round it.
- **`reviewer_records`: the reviewer finds the decisions, from the GM's own words.** The reviewer is given the GM's
  `request.md` verbatim beside the spec and the plan and finds every decision the spec does not settle, however its author
  framed it; with no `request.md`, `make decide` and `make plan-delta` refuse and write no bundle. `make plan-verdict` declines without
  `AS=spec-fidelity`, and has no escape: dispatch the `spec-fidelity` review `make decide` or `make plan-delta` names. Its
  limit: the gate checks that a review is RECORDED and CURRENT, never that it was good, and nothing tells one shell from
  another, so the declaration is recorded, not proven.
- **`escape_when_held`: an escape is read by what it stood aside.** `PLAN_REVIEW_OK="<reason>"`, two words and eight
  characters, is for a plan whose review stands where the record cannot show it, such as a review run at a tier the gate does
  not read; at the push it opens every row owed, a batch's tier-review rows among them. A round arbiter's accept needs none,
  since its recording marks the blocks CLEAR. It is asked after the gate, so a reason carried from push to push where nothing
  is owed is told to drop it and written nowhere; an honored one goes to the guard log and the bypass records with each
  feature, rule and block held, which `make audit` lists.
- **`other_holds`: what the neighbors hold is not a review of the plan.** The builder-stop hold keeps a builder working until
  its section is decided; `make decide`'s lint refuses a section before its review, every finding in one run (a quote of the
  GM, a figure the request does not hold, the GM's words found only on the task's line, a deferral out of its form); a missing
  or stub Approach block refuses the tick under `TASK_APPROACH_ANSWERED`. They are named here because the first reads the
  same review store and the deferral form's escape is logged as `plan-gate`.
