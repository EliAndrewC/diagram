A plan is written after its spec's review, and nothing else reads it before its tasks are built: a plan decision that narrows
what the GM asked would reach the ticked tasks and the landing unchecked. So the tick, the one step every finished task takes,
asks that an independent reviewer has ruled on the plan blocks the task answers for.

- **`tick_held`: a task is finished at its tick, so the review is asked there.** It holds whatever the feature's age or how
  many of its boxes are ticked: a narrowing is presumed wrong until ruled. A feature with tasks and no `plan.md` is held too:
  its decisions are written in the plan, which the reviewer reads, and nowhere else. A hand landing's first pass (a lane batch's asks no
  tick check: `TASK_TICK_BRANCH.landing_ticks_nothing`) and `make builder-done`'s hand-in ask the same check, so a builder meets the
  refusal in its own tree, where it can answer it. Do instead: the task's own section owed, `make decide F=<n> T=<task>` prints its
  review's dispatch; a cited block owed, `make plan-delta F=<n>` bundles it for a `spec-fidelity` MODE 4 review; a BLOCKED block is
  withdrawn or overruled in `plan.md`, which owes a new review; a missing plan is written.
  - Its limit: the reviewer reads the plan, so a narrowing written only in code, never in the plan, is not reached.
  - A procedure task: a task whose `[procedure: <name>]` file says `replaces: plan review` writes no plan section and asks no
    `make decide`, so a CLEAR verdict would never come and counts for nothing; its procedure's close-out stands in the
    review's place. The tick (at every review tier), the push and the landing's first pass hold it until its close-out row is
    written (`procedure-close-owed`); once it is, its own section's blocks are owed no judgment and `make plan-delta` bundles
    none, and a push ticking two such tasks names each. The builder's stop and the hand-in ask nothing of it.
    Do instead: the close-out, ended by `make procedure-close`.
- **`small_change_unreviewed`: the review of a small change seldom finds anything.** Of 576 reviews of changes under 100 lines, 13 found
  something serious and 41 an edge case (from 50 to 99 lines alone, 6 and 22 of 216), under the GM's bars of 5% and 20%
  (`docs/process/PLAN_REVIEWED_BEFORE_TICK/measurements/2026-12-26/s1836-review-by-size/results.md`). The finished diff is counted because nobody knows the size
  before the work. Do instead, at the setting: take the line out and send the section to review.
  - Its limit: one or two serious faults a day, by those figures (13 in 8 days), are now found later or not at all.
- **`review_kept_by_its_finds`: a bar he has set answers the question.** Asked whether a look with 3 finds in 115 should end, the GM wrote that he should not have
  been asked, "because don't we already have a process decision rule about this" (2026-12-28). It stood in the history alone, of plan reviews by size.
  - Its limit: a count of what was found does not show what was missed, and a few dozen runs cannot tell 3% from 6%.
- **`push_held`: a box can be ticked by a hand edit of `tasks.md`, which no tick refuses.** It is asked where the spec's
  review gate is, by the push to `main` (`sync-with-main`), the moment work becomes everyone's, and by each first pass, a
  landing's and a hand-in's, over its delta. It reads, at HEAD, each feature whose `specs/` directory the delta touches, its
  open and archived boxes together, and only a feature with a ticked task: until one is ticked, no plan decision has reached
  built work. Do instead: as `tick_held`'s.
- **`tick_scope` and `push_scope`: each builder's review clears its own section alone.** Under review-tier `builder` the
  sections of other tasks, written in parallel, are always owed somewhere in a busy feature, so a tick or push held on them
  would never pass. A tick answers for what it lands and relies on: its section, and the ticked sections and `D<n>` blocks it
  cites. A bundle's one section (`### T05, T06, T07`) is each member's, and its one verdict each member's; `make decide`
  refuses a member that keeps a section of its own, naming the bundle's command. A push answers for what it lands and what it
  changes; a block it leaves as it was is the tick's to name and `make plan-delta`'s to bundle. A push that only rewords an
  open task's line, files a task whose section is still the stub, withdraws a task, or moves text unchanged between `plan.md`, its parts and
  the archive decides nothing, so it asks no review, even of a feature that never had one; a push that takes the record
  away is asked it. The hand-in names each feature it touches that has ticked tasks and no record, and says whether the
  push would be held for it. An open task's section is
  reviewed when its own task is decided, before its own tick, not another's.
- **`blocks_judged`: a verdict per block, so one edit owes the review of that block alone.** A block is a heading's text up to the
  next heading. Its verdict stands for the text the reviewer read, so an edit made while the review runs gets the record refused. A
  change ejected by a revert keeps its section on the branch, and its repair may hand that section in unchanged, on the verdict
  given to the reverted code: `make decide` tells its builder to rewrite it, and nothing refuses. A typo-scale change keeps it: the same number of words, at most three replaced, each by a
  near spelling (one letter in a word of four or fewer, two otherwise), none a digit, a number word, a quantifier or a negation;
  whitespace, wrapping, case and punctuation are free. "Two" to "ten" or "all" to "any" changes a decision in a letter or two, and a
  missed decision is the failure this gate exists for; why three words, and why these letter counts, is unexplained. The earlier text
  is read from the plan's git history and kept under `TEXTS_CAP`, 4 MiB, a GUESS sized from a measurement (one landing check and plan
  push kept 728 KB, so about five such passes), the least recently read text pruned first, never the text just written, a text over
  the cap kept alone (a text past it costs a refetch, never a wrong answer). A section declared `**Wording only.**` decides nothing
  new, so it owes nothing, and a `**D<n> - ` line beside it undoes the declaration. A section whose `### T<n> Filing checklist`
  answers its four questions (each figure the line names, the population and the share sampled, what it must run before, what is left
  and where filed) owes nothing either, where the work lands no code: such work decides nothing that a reader of the plan could catch
  beyond the four questions. `make task-add` asks the first three of every measurement and `docs` filing, and refuses one that names code to
  land, since the sample and the order are worth knowing before the work; the builder answers the last, and all four where
  a task is found only later to land no code. A task of the type Measurement is asked none of the four: its question list
  (`docs/process/question-lists/measurements.md`) holds them, so its checklist is one line pointing there, answered once the list's
  questions due before the work are, and a filing that gives the three all the same is refused. A measurement that lands code is
  reviewed and answers its list as well. A wording-only or checklist task's commits are read from its start, or from its last
  brief where it was never started. Code is any file but the specs, the documents (the settings tools read are code) and prose outside
  `.claude/`, `scripts/` and `rust/`, where agents run on it; `research/source-attempts.jsonl`, which a hook appends to at each page
  read, is no work of the builder's and is passed over. A missing answer owes the review again; code in the work is refused by `make
  decide`, the hand-in and the tick. Do instead: delete the checklist and ask the review. Its limit: the tool reads that a question is
  answered, never that the answer is true. A `make task-add` stub not yet written decides nothing either: it is owed by its own tick
  alone. A removed block is owed, as any change, unless it was moved unchanged to `plan-done.md` or a `plan/` part, or it was the
  unfilled stub of a task closed withdrawn (`make task-withdraw`'s dated box) or built inside another's, or
  `stub_removal_owes_nothing` passes it. A filled block removed is owed whatever its box says. A section rewritten after its CLEAR and
  then archived reads as removed too, since the archive holds no reviewed text of it. It is owed where its own task is decided alone:
  that task's tick, the push that lands it, and `make plan-delta` in a tree held for it, for a repair, or by no builder. A sibling's
  reviewer handed it has nothing to judge it by. In a tree held for a task, `make plan-delta` asks no other open task's section either:
  its own builder's tick asks it, and a builder refused for its faults may not mend them. Any other tree is asked every section.
- **`stub_removal_owes_nothing`: the template's words decide nothing**, so a reviewer asked again about their removal has nothing
  to rule on. It stops where the removal may take a decision with it, and the block is then owed as any removed block is: no
  block somebody wrote under the task's heading stands, the stub's round was BLOCKED (that round's to answer), its reviewed text
  is not found and so not known to be a stub, or its heading is a bundle's. A template line left inside a written block is passed
  over where it is byte for byte the template's and its `<...>` unfilled; any other change made with it is owed.
- **`one_record_every_tree`: a verdict in a checked-in file met every other task's at the hand-in.** Of the 183 hand-in conflicts from
  2026-12-24T12Z to 12-25T16Z, 148 named a `plan-review.json` (`builder-pool.log`). Outside git no commit carries one, and a sibling's
  verdict is read as soon as it is given. A verdict replaced or taken out is kept beside the new one, since two trees may hold different
  texts under one heading; its digest says which text it is on. A lost container loses the
  record, and the tasks still open would be reviewed again.
- **`build_half_later`: a build half's section is its closing half's to write.** Its hand-in asks neither the plan gate nor
  the Approach block of the task, and puts off the feature-close check (`report.md`, the close's ledger rows) with them;
  every other ask stands, and the closing half's hand-in and the tick owe the section and the close. Its code waits for neither: kept
  off `staging` until its closing half handed in, a fix the GM had asked for, green at 3:57 PM on 2026-12-25, reached nobody. A
  measurement's hand-in owes its section as a fix's does, since its own builder is the one who can write it.
- **`builder_tier`: the review is asked where the switch says it is done.** At review-tier `builder` each builder writes its plan
  section and has it reviewed before it hands in; past it a builder's task owes no plan section and its commit's `Decisions:` list is
  read by the tier's batched review. The tick reads the tier on its task's last brief line, since a switch is never applied to work
  briefed before it: a line written before briefs recorded a tier reads by its time against the first brief at `builder`, and a task
  no brief names, the session's own work, reads the tier in force. The push reads the tier in force: at `develop-to-main`,
  the push the lane makes for a snapshot batch owes one row while the batch's review is owed
  (`tier-review-owed`, its row naming `make tier-review DO=bundle`) or has findings open (`tier-review-red`, the fix-up builder's,
  then `make tier-review DO=fixed`). A finding on a change the batch ejected is answered by the ejection. At `staged-to-develop` the
  review is the correctness tier's, asked of each snapshot before it moves `develop`: the push for a snapshot batch owes one row while
  the review of the tier's snapshot that moved `develop` to the batch's tip is owed or has findings open (a finding answered by the
  tier's ejection of its change), since such a move went round the tier's own ask; a tip no reviewed move names, a move before the
  switch or a filing, owes nothing. An `origin` batch, a push naming no batch or another base owes nothing: the tier review is asked
  of a snapshot batch alone (the develop-to-main tier's spec: the review runs once over each `develop` to `main` batch), so they have
  none to read; why the tier asks no review of them is unexplained. The lane's runner asks the same state before it gates, so the push
  holds only a batch that went round it.
- **`letter_alone_narrows`: a review that looks for conflict with his words finds none in a thing that technically fits them.** The builds'
  compilers were once capped so, by a share for each build, and a lone build ran at 3 of 22 cores. No tool can tell; the reviewer judges.
- **`reviewer_records`: the reviewer finds the decisions, since an author may frame a narrowing as a question the spec left open.** So
  the reviewer is given the GM's `request.md` verbatim beside the spec and the plan and finds the decisions itself, every one the spec
  does not settle. It records a ruling on each, and the tool derives CLEAR or BLOCKED from the rulings. `make plan-verdict` declines
  without `AS=spec-fidelity`, and has no escape: dispatch the `spec-fidelity` review `make decide` or `make plan-delta` names. Its
  limit: the gate checks that a review is RECORDED and CURRENT, never that it was good, and nothing tells one shell from another, so
  the declaration is recorded, not proven. A plan's review goes to the round arbiter after two rounds that blocked in a row, or past four on one subject,
  `ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped`'s cap and its basis; the arbiter's accept is then the verdict, or the tick would wait
  on a CLEAR that no further round may give. A procedure task's row (`"as": "procedure"`) is written by `make procedure-close` alone,
  its close-out task's row with it, once it has checked the close-out's evidence: the process-format reply clear under the stopping
  rule (a third run passing when its findings are all new ground), or any round arbiter's ruling on the format trigger (`accept`,
  `continue` or `process-fault`); the claims triage's reply; and the task's commits held to its opening check's scope, comment lines
  alone outside the ident's directory, since a code change there is a guard's or a check's behavior, outside the conversion kind. The
  records make targets write are in scope whatever they change: the feature's `tasks.md`, `plan.md` and
  `arbiter.jsonl` with their parts and archives, the rulings of `rulings/`, and the claims triages' indexes (`FEATURE_RECORDS`, `FEATURE_RECORD_DIRS` and
  `PROCESS_RECORDS` in `rust/guard/shared/records/src/procedure.rs`). The check knows a target's write from a hand edit by the path
  alone, so a hand edit of one passes here; the hold on edits of a plan's text and the tick's checks of a task line stand behind it.
  The task's commits are those whose subject opens with its id (a `(fix round N)` among them), read from where its branch left the
  integration branches, merges aside. A refusal writes nothing, with no escape. One waiver stands: `RULED=<trigger>`, a round
  arbiter's accept naming the task, waives the scope refusals of the files its ruling names by path, for a close-out refused on files
  the arbiter has ruled on, recorded in the row; the format and triage stand, and nothing else waives the scope. Why the waiver takes
  an `accept` alone, where the format verdict takes any ruling, is unexplained.
- **`cited_request_in_bundle`: the reviewer reads the bundle and nothing in the repository.** Its `request.md` is its own feature's,
  so a task filed from another feature's request would be judged without the GM's words it rests on, a narrowing of them ruled against
  the task line alone. The request comes whole, as `request-<n>.md`; where none is cited no file is added, which keeps the bundle
  lean. A cited request that is not found is said in the bundle's MANIFEST and stops nothing.
- **`escape_when_held`: an escape is read by what it stood aside.** `PLAN_REVIEW_OK="<reason>"`, its reason two words and eight
  characters, the floor every escape shares (`GUARD_ESCAPE_STATES_REASON`'s floor, a ruling, not measured), is for a plan whose review
  stands where the record cannot show it, such as a review run at a tier the gate does not read; at the push it opens every row owed,
  a batch's tier-review rows among them. It opens a procedure task's `procedure-close-owed` at the tick and the push as any row the
  gate holds, recorded; that case is not its purpose, and the way through is the close-out, ended by `make procedure-close`. A round
  arbiter's accept needs none, since its recording marks the blocks CLEAR. It is asked after the gate, so a reason carried from push
  to push where nothing is owed is told to drop it and written nowhere; an honored one goes to the guard log and the bypass records
  with each feature, rule and block held, which `make audit` lists.
- **`other_holds`: what the neighbors hold is not a review of the plan.** The builder-stop hold keeps a builder working until
  its section is decided; `make decide`'s lint refuses a section before its review; a missing
  or stub Approach block refuses the tick under `TASK_APPROACH_ANSWERED`. They are named here because the first reads the
  same review store and the deferral form's escape is logged as `plan-gate`.
- **`start_not_held`: what the review protects is the tick and the landing**, and neither depends on when the code was written. It
  stops at the spec's review, since taking that in needs the GM's own word and a measurement of first spec reviews (history.md), and what
  was measured is plan reviews: of the 69 blocked ones that could be read, 45 asked for code on what was there, 19 for wording or a
  measurement, and 5 undid built work (`docs/process/audits/building-before-review-clears.md`). No guard holds it either way.
- **`reviewed_beside_work`: a wrong plan is found before it is built, and the builder does not sit waiting for the verdict.** The
  reviewer reads the section and never the code, so code written meanwhile reopens nothing. A BLOCKED mostly names a part, a
  place or a case left out, which is added to what is built (the GM's account, history.md; the counts
  above are not sorted that way); work is thrown away only where the finding makes it wrong, and
  where it says the task should not be done the builder stops and reports that. The hand-in still asks a CLEAR. It covers
  the two kinds that write a plan section and then change source, at review-tier `builder`, the one tier that asks a section.
  `start_not_held` is the same reason for a new feature's first task, whoever builds it. No guard holds it: the brief's STOP POINT
  line, `common.md` and `fix.md` say the same order. The wait comes once, before the hand-in, since only the hand-in needs the verdict.
- **`harm_earns_a_round`: the harm decides, and the round's number does not.** The GM, 2026-12-28: "fixing and moving on without another
  round is fine for things that are not showstopper, critical, 'Hey, you got this wrong. This shouldn't ship'". Of 20 third rounds read, 9 were
  held for findings that would have harmed nobody, and both that then found a serious fault followed a second round that had found one
  (`measurements/2026-12-28/s2633-third-rounds/results.md`). A finding with no harm named is of the lesser kind by his word, so a verdict is not
  refused for want of one: its record says which kind each was taken for, and the reviewer reads that. Its limit: nobody judges the mend.
