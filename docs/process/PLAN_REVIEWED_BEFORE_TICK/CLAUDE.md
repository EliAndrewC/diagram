A task is ticked, and its tick pushed, only on a current CLEAR review of the plan blocks it answers for

- `builder_tier`: the tick reads the review tier its task's brief carried, the push the tier in force; past `builder` the
  push asks a snapshot batch's tier review instead.
- `start_not_held`: once its spec is ruled FAITHFUL, a new feature's first task may be built while its plan review runs, the code
  changed to fit the verdict. The spec's own review still comes before any code.
- `reviewed_beside_work`: a `fix` or `closing-half` builder sends its plan section to review as soon as it knows the approach and
  builds on without waiting; it waits once, with nothing left but the hand-in. A decision changed in the section owes that block again.
- `review_kept_by_its_finds`: any review or check agent, of a plan or of anything else, stays for a sort of work while a serious fault is found in
  5% or more of its runs there, or an edge case in 20% or more. Under both it ends for that sort, or is narrowed to where it finds them. Whoever has
  counted it does as the bars say and tells the GM, and does not ask. Where he asked for that check in his own words, he is told with them beside it.
- `harm_earns_a_round`: a reviewer of a plan or of a process rule says of each decision it refuses what would go wrong if the work shipped as
  it is, and for whom, in the field `harm`. One with no harm named is fixed and gone on from: `make decide` and `make plan-delta` refuse until
  the section says how on a line `**Mended.** <its name>: <how, or why it stands>`, then clear the block, the first round's too, and nobody judges the
  mend, nor another decision changed with it, which that line names. One with a harm gets one more look, at that finding alone, and past it the round arbiter (`ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped`).

**Refused:**

- `tick_held`: `make tick`, a hand landing's first pass or a hand-in, while a block the task answers for is owed - no `plan.md`, no
  review recorded, a block changed since its CLEAR verdict by more than a typo, or one ruled BLOCKED; a procedure task is held on
  its close-out row instead. The want of a recorded review holds no task whose section owes none, at `push_held` either;
- `push_held`: the push to `main` and each first pass, for a feature its delta touches that has a ticked task, read at HEAD,
  while a block the push answers for is owed, or a procedure task it ticks has no close-out row.

**Owed:**

- `tick_scope`: the task's own section (its bundle's, or its host's) and the ticked sections and `D<n>` blocks it cites, but no
  block of another task whose section is archived; the rest is neither read nor named, and is `make plan-delta`'s;
- `push_scope`: each task it ticks, as its tick does, and each block it changes that a ticked task or no
  task owns; one that does neither, nor takes a review record away, owes nothing;
- `blocks_judged`: a verdict per block at its digest; none for a section whose filing
  checklist is answered, a measurement's by its Measurement question list, on work that lands no code. A task withdrawn
  while it was built is judged as any other;
- `small_change_unreviewed`: none for a section that says `**Small change.** <what changes and why>` on a line of its own, while the
  work's code lines stay under the setting `small-change-lines` (100; 0 reviews every change). The hand-in counts its tree's diff and the
  tick each of the task's commits by itself; at the setting, or where git gives no diff, both refuse. The line does not pass a BLOCKED verdict;
- `stub_removal_owes_nothing`: an unfilled `make task-add` stub, or an unfilled line of one, taken out after its CLEAR owes no second review;
- `one_record_every_tree`: a verdict is written outside git, in `karo-plan-reviews/` of the git common directory, and each tree
  reads there the verdict on the text its own plan holds;
- `build_half_later`: a build half's hand-in owes no section nor the feature-close check; its closing half's does. Its code goes onto
  `staging` at that hand-in, its message leaving the task open;
- `reviewer_records`: a verdict is written by `make plan-verdict ... AS=spec-fidelity` alone (a task's section: `TASK=`, `AS=plan-review`), with no escape, or, past the
  round cap, by the round arbiter's accept (`ARBITER=<trigger>`); a procedure task's row by `make procedure-close` alone
  (`RULED=<trigger>` waives scope); or by `make decide` and `make plan-delta`, once every finding it blocked for is mended and none
  named a harm (`harm_earns_a_round`);
- `letter_alone_narrows`: a decision that can be read as the GM's words, and does another thing than they asked for, is ruled on as a
  narrowing, never passed as `within`; no escape;
- `recorded_again_one_round`: a verdict its running review records again on the same text takes the place of the one before, one round
  of the cap, and a task's BLOCKED verdict recorded again word for word is that same round on any day; another review of that text, or
  a verdict on an edited one, is a round of its own;
- `cited_request_in_bundle`: the review's bundle carries whole each other feature's request that a reviewed block or task line
  cites.

**Escape**: `PLAN_REVIEW_OK="<reason>"` for `tick_held` and `push_held`, every row the push owes.

- `escape_when_held`: honored only where the gate holds something; where nothing is owed it is dropped, unrecorded.
- `other_holds`: the builder-stop hold, `make decide`'s lint and the Approach block are not this decision's.
