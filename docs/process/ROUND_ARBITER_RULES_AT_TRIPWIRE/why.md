A check that keeps coming back on one page, and an edit that keeps undoing itself, are loops a session inside them does not
see, and a round cap that waited on the GM's waiver stopped the work until he answered. So each such pattern trips the moment
it appears, holds only what would feed the loop, and goes to the round arbiter, an agent that judges the process (whether
another round is worth its cost, whether what stands is good enough, or whether the loop is itself the fault), never the work.
The feature goes on elsewhere meanwhile. In the match-the-research feature's waves, page 0105 went through about four full
rounds of five to seven checks (wave 108) and 0100 about three (wave 106); the tripwires were set to fire on both third rounds and
on the bath bullet's return (`F375/spec.md`, its table of loops measured and SC-006; the replay,
`sc006-replay` in that feature's `measurements.json`).

- **`round_capped`: a capped check goes to the arbiter, not on to a third round (a spec review's, a sixth).** A record
  check's count follows the unit whatever feature is active, since counted per feature a unit's rounds spread over several would
  never reach the cap; a review check's is kept within the feature and begins again when its tasks land, and no source says why the
  two differ. A later batch (another `origin/main`) restarts the count only where the subject itself moved upstream, since
  with several sessions landing a restart on any move let the cap seldom fire. The record and review checks' two are one check
  and one re-check of its fixes, a count no source measures (a GUESS). The spec review's five rounds are the GM's ruling of
  2026-09-12; the plan review's two that blocked in a row are the GM's of 2026-12-28, now that a finding with no
  harm costs no round (`PLAN_REVIEWED_BEFORE_TICK.harm_earns_a_round`), and its four in all, a CLEAR between them, rest on a count; a section put back to a text already judged is a loop no further round ends; the
  review of a process rule alone keeps two, unmeasured; the work-budget stage's two are
  the arbiter's own tooling fix after a stage's rounds 9 to 14 ran on past a binding accept, 33 minutes of dispatches, so its
  rounds are counted by its recorded verdicts and an accept refuses the next. A spec review's rounds are counted within a pass
  (`LATER_ROUND_READS_DIFF.pass_restarted`). A capped round is the unit's own: a repair
  section's rounds count from its own heading, its trigger naming it (`#T40-r640`, so that no ruling on the task or on another
  repair lifts its cap), and a FAITHFUL ends a spec review's pass, since the cap is meant for a spec's
  first writing and work under way changes specs already accepted. The rule
  covers the checks that count rounds; why no other check is capped, no source says. Instead of the refused round: build the
  bundle and dispatch `round-arbiter`, and work elsewhere until it rules.
- **`quote_fix_held`: a fix that keeps failing is a loop.** Of question 0251's six quote-check passes, the GM ruled that a fix
  of the check's own finding that keeps failing is a loop the arbiter should judge. The count is kept per footnote, so neither
  a hand fix nor a landing on main resets it; `HOLD_AT`, 2, a GUESS set to match the round cap's two, holds the third round as
  the round cap holds a page's. A footnote flagged twice with nothing changed between is not held, since no fix was tried (a
  canon note read NOT-READABLE every round), and a new footnote, or one whose last round passed it, never is. One trigger
  holds all of a page's such footnotes, since the arbiter judges the loop, not a note: one trigger each stopped a read already
  allowed again for the next footnote.
- **`reversal_tripped`: text that comes back is an oscillation.** An Edit whose new text is an earlier Edit's replaced text in
  the same file (read from the feature's event log) trips it, but only on a page or pop-up some check has dispatched rounds
  on: those rounds are what the arbiter rules on, so on any other file, a builder's code or an unchecked page, the trigger
  would hold its author with no ruling to come. So does a page's or pop-up's block an earlier version had, a later one dropped
  and the latest has again, compared by words over the versions each check dispatch found, because the match-the-research
  feature's bath bullet came back through a script and a `git checkout`, no Edit, re-worded. `SIMILAR`, 0.6 of the dropped
  block's words, is a GUESS no source sizes. A put-back holds only its own author's dispatches: held against everyone, it
  would refuse builders that never touched the file; a row naming no author holds all. A builder's own rows are swept at its
  hand-in, and any builder's after `ENDED_S` (6 hours, a GUESS) with neither the row nor its author's transcript written,
  since a live builder writes its transcript at every tool call and its quietest spell is a 600 s foreground call; the 43 rows
  removed by hand were 21 to 396 hours idle. Its limit: a put-back written through the shell is no Edit and is caught only on
  a checked page's blocks. The event log is read for it on every Edit, a chunk of `CHUNK` (256 KiB) at a time, through an
  index kept `WINDOW` (4 KiB) at each end and rewritten past `STALE` (1 MiB) of growth, each a GUESS from the 44.4 MB log
  measured on 2026-11-27 (64 to 1,024 KiB read alike, 10.7 to 17.2 ms; lines of 250 to 400 bytes; a tail scan about 0.5 ms a
  MB; a rebuild about 12 ms); its orphaned temporary files are swept past `SWEEP_AGE` (1 hour), a GUESS far past that rebuild,
  the longest a live writer's file stands, none orphaned having been seen.
- **`red_gate_held`: a second red gate in a row asks whether the session is stuck.** The gate holds itself, its recipe's first
  step asking, and so does `make land` among its cheap refusals, because a hook sees only a typed `make done` and a landing
  once ran its gate past an owed red-gate trigger. The reds in a row are one tree's, but the hold is every tree's: it is
  kept in the git directory the trees share, where each reader of a trigger looks, and a tree's own copy would hold nothing. Why
  one tree's reds should stop another's gate, no source says. The landing lane's own runs are left to the lane's own handling
  of a red, which halves a red batch to find the change at fault, so its reds in a row are steps of one search. A run by hand is
  held as any other.
  Why `make land` asks only on an engine landing, no source says. Instead: get the ruling
  (`make arbiter-bundle`), fixing the red meanwhile; the next `make done` runs once it is recorded, not before.
- **`cascade_tripped`: checks that re-owe checks.** On the match-the-research feature's waves, ordinary work ran 0.13 to 0.59 check
  dispatches a changed line and wave 108, the loop, 1.35 (measured 2026-10-10); `CASCADE_RATIO` 1 with `CASCADE_MIN` 10 dispatches
  fires on wave 108 and on none of the ordinary windows. The five map and building reviews count
  and are held with the record, modal and impl-drift checks, since those figures were measured with them. The record of dispatches is
  one for all the trees, so each names its tree, and the tree that asks is weighed on its own dispatches over its own changed lines:
  other trees' checks say nothing of its loop. It counts since that tree left `develop`, or since its builder took it where that is
  later, because a pool tree is used again and the last task's checks are none of this one's. It
  holds one feature's, whoever asks, because the trigger is filed under the feature active when it trips. After any ruling it fires
  again only once `CASCADE_MIN` more dispatches still pass the ratio.
- **`batch_bar_tripped`: a batch that keeps failing is a loop too.** One batch ran 14 times in two hours. What counts is a red
  attempt that names the content it ran on: a gate refused by the lock or the disk floor, one killed, or a change tried alone judged
  nothing of the batch. `RUNS`, 6, is a GUESS: in that batch the first refusal came at the fourth attempt and every later one
  repeated an earlier. `MINUTES`, 90, is a GUESS no source sizes. The count starts again only at an ejection after the stop, since
  that is the ruling acted on and what it leaves deserves runs of its own. The runner asks by itself, so that the ask names the
  attempts once, and a restart finds it asked. It stops with the batch open and nothing ejected, and the supervisor restarts no
  runner for a batch at the bar. Instead of another run: get the ruling and act on it.
- **`assessment_dispute_capped`: two judges can answer each other without end.** An assessor may pass everything or always find
  fault, so a third party ends the exchange. The ruling's `continue` upholds the assessor, `accept` the author, and
  `process-fault` neither. `DISPUTE_CAP`, 2, is a GUESS, no dispute yet measured. Once asked, the item takes no more answers.
- **`owed_said_once`: a list already read asks for nothing new.** Said on every prompt it was acted on after 4.2% of 1,396. The ages it
  shows change by the minute, so what is compared is the triggers' names.
- **`owed_trigger_named`: a trigger nobody is told of waits.** The line gives each trigger's age and the command, and holds nothing.
  It leaves out what another rules: a builder's put-back holds that builder alone, and a builder asks for its own plan review's
  ruling. A page's round is met at the page's next check by the session at work on it, and a pop-up's by its queue, so that one is
  named once the queue ends. Nor does it name one whose tasks are all ticked on `staging`, since no ruling could change anything. The
  lane's own asks are about a change its hand-in ticked already, so the box says nothing there: a stuck tier's goes once `develop`
  holds the change, and a tripwire's stays until ruled, since that change gets no repair before. Naming 3 is the owed
  list's own count, which no source sizes.
- **`ruled_in_named_feature`: a ruling's open fix holds the feature it is filed in.** An ask about one feature, filed in the active
  one, had every tick there refused until another feature's task made the fix; one filed in a closed feature kept its folder from
  being filed. A misspelled name is refused, since read as no name it would be ruled in the active feature. A lane batch's ask is
  the lane's feature's, and is not held to the active one. A trigger owed under a feature is ruled there. No escape: name the
  feature in `SUBJECT` or `F=`.
- **`ruling_binds`: one ruling, or the arbiter is shopped.** The session can neither re-dispatch a trigger for another answer nor
  overrule an accept: `continue` lifts the cap one round, `accept` closes the unit with what is left filed, and `process-fault`
  stops the unit with its fault as a tooling fix. `AS=round-arbiter` is a declaration, recorded, not a proof. Units at their cap
  together (15 pop-ups at once) get one ruling with exceptions, a spec review's own rounds ruled alone. The batch is one feature's
  and one page queue's, because counted over every queue's rounds a finished ruling was refused for units its session may not rule.
  A batch made outside the pages trees leaves out a running page queue's rounds, one `TRIGGERS=` names too (`TRIGGERS=<one of them>`
  is given where the feature is not the active one): a round that names no queue goes with every queue's of its feature, so the
  batch would take in rounds that queue is ruling. Their hold ends with the queue's own ruling, or with the queue. A capped round's
  `accept` names the reviewer `upheld` or `overturned`, as reviewer calibration counts. The escape exists because Claude Code can
  miss an agent file added mid-session; it does not pass a ruling the agent could give.
  Because a ruling binds, the arbiter looks up the facts it turns on before it rules: of 771 rulings in the 30 days to 2026-12-28, at
  least 8 rested on a setting, a branch or a command that was not as the session or the bundle had it.
- **`asked_first`: the arbiter before the GM.** A session about to stop and ask the GM how the process should go asks the arbiter
  first; a question of what he wants built is still his. On an ask, `continue` means go on as the question proposed, `accept` that
  what was asked about stands, waived, and `process-fault` that the process is wrong and its `tooling_fix` is owed. The ruling stays
  in its task's file or its feature's `rulings/` and does not reach him: only a question it writes in `for_gm` does, once `escalation-check` keeps
  it. No escape: the ask is the route.
- **`fix_held`: a recommended fix is made, not lost.** A recommendation in prose alone is not tracked by anything, so a ruling's
  `tooling_fix` is an open item, made with its test in the feature at hand or declined as an overhaul to the GM's review, and the
  feature's closing check holds it too. A fix whose task a builder's tree holds, or that `make prioritize` named, is not lost, so it
  leaves the feature's other ticks alone. A fix with no task being worked holds them all, since nothing else would bring it back,
  and so does one whose task closed without settling it. No escape: make or decline it.
- **`fix_state_in_tracked_row`: the row travels with the work.** Kept outside the branches, a fix would read open on a branch that
  holds its hand-in, and done after that hand-in was ejected. So the hand-in that carries the fix commits the row, and an eject takes it
  out again; no landing or tick writes one. A fix made in one task and carried by another's hand-in has a pending
  row, filed onto `staging`, which holds until that task is ticked in the same tree. No escape: hand the fix in with its trigger.
- **`work_a_fix_refuses_waits`: work that cannot be handed in is not built.** A hand-in the open fix refuses is wasted
  work, and the builders waiting on the fix can fill the count its own task needs. So the one waits, the fix named, and the other
  passes the count. It asks what `fix_held` asks: work the fix would not refuse, a repair that carries it or a
  task beside one being worked, is offered as usual. No escape: build the fix.
