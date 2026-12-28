## The builders at work over the number allowed (2026-12-12, 477 T417)

- **Weighed**: the head as a count of build slots, or the builders at work over the slots; and how a builder is known to be at work. The
  GM's words are in `specs/477-lane-builder-followups/request/01-2026-12-08-a-task-s-box-ticks-when-it.md`.
- **Rejected**: the count of build slots, for the GM's form; he gave no reason.
- **Rejected**: the session's transcript as the sign of a builder at work: the line's refresh has no session to name (477 T417's plan
  section).
- **Taken**: `at_work_over_allowed`.
- **Reopens**: the GM, or a session, reading more or fewer builders than are at work.

## The builders outside the count, and the tasks queued (2026-12-18, 489 T72)

- **Weighed**: every builder in one number, or those the limit does not bound apart from it; and which tasks a queued count takes in. The
  GM's words are in `specs/489-lane-builder-followups-2/request/04-2026-12-18-the-status-line-s-builders.md`.
- **Rejected**: one number: it read 7 of 6 builders with one lane repair running.
- **Rejected**: the count of what `make builder-next` would offer, which the task line asked for: it also passes over work for overlaps
  that end by themselves (489 T72's plan section).
- **Taken**: `outside_count_apart`, a mark for each of the three kinds, and `queued_leaves_out_held`.
- **Reopens**: a queued count that differs from the run list's tasks open, not held and not in a tree.

## The light builders apart (2026-12-19, 497 T07)

- **Weighed**: the light builders in the number of builders at work, or apart from it. The GM's words are in
  `specs/497-lane-builder-followups-6/request.md`, "the light builders in the status line".
- **Rejected**: in the number: they have a count of their own, and he asked for the form the line already used for builders outside it.
- **Taken**: the mark `doc`, in `outside_count_apart`.
- **Reopens**: the light builders counted in the builders' own number.

## Each thing said once (2026-12-18, 489 T87)

- **Weighed**: a running repair or fix-up in its stage's phrase and beside the builders, or in the phrase alone.
- **Rejected**: both places: the GM asked that no information stand in two.
- **Taken**: `said_once`. A hand-in in both stages' counts was read then as two facts, and kept.
- **Reopens**: a fact found in two places of the line.

## A waiting hand-in in one stage's count (2026-12-19, 494 T47)

- **Weighed**: a hand-in on `staging` alone counted for both stages, as 489 T87 had left it, or for promotion alone.
- **Rejected**: both: the line gave 5 queued for validation when 4 had reached `develop` (494 T47's plan section).
- **Taken**: `one_stage_at_a_time`.
- **Reopens**: the line's two counts and `make lane`'s split found to disagree.

## What holds a queued task (2026-12-19, 494 T48)

- **Weighed**: a step of the session's own as a hold on what waits for it, or as none.
- **Rejected**: a hold: with a second fault, that a wait could not name another feature's task, it took 14 of 38 listed tasks off the count.
- **Taken**: the step holds nothing, in `queued_leaves_out_held`; a step off the list, or itself held, still does.
- **Reopens**: a listed task that nobody holds, missing from the count.

## The words in a settings file (2026-12-20, 499 T44)

- **Weighed**: the line's phrases joined in the code, or a format in a file that the code fills. The GM's words are in
  `specs/499-lane-builder-followups-7/request.md`.
- **Rejected**: the code: each change of wording needed a change of the tool.
- **Taken**: `words_in_template`, with a small syntax of our own, which the entry of 2026-12-22 below replaced; the word "active" went
  from the head the same day.
- **Reopens**: as the entry of 2026-12-22.

## The three kinds of fix as one sum (2026-12-21, 499 T81)

- **Weighed**: a mark for each kind of builder outside the count, or one sum; and a repair briefed by hand inside the count, or outside
  it as one the lane's runner starts is. The GM's words are in `specs/499-lane-builder-followups-7/request.md`.
- **Rejected**: the three marks, for the GM's form; he gave no reason.
- **Rejected**: a hand-briefed repair inside the count: on 2026-12-21 one, r673, kept a sixth builder out for hours.
- **Taken**: one `fix`, and the hand-briefed repair outside, in `outside_count_apart`.
- **Reopens**: the GM's word.

## The queued count with no run list (2026-12-21, 499 T85)

- **Weighed**: no count where no run list stands, or the tasks the ranking has ready.
- **Rejected**: no count: the GM noticed that the number had gone.
- **Taken**: the ready tasks, in `queued_leaves_out_held`. Lane repairs are left out, since the builders' part of the line says those
  (499 T85's plan section).
- **Reopens**: the GM reading the count as too low while tasks wait in a chain.

## When a stage began (2026-12-21, 501 T27)

- **Weighed**: the newest snapshot's or batch's own time, or the earliest entry of a change still in it.
- **Rejected**: the newest one's: a snapshot cut a third time on the same leading changes read 11:57, where the first
  of them had entered at 9:00 (501 T27's plan section, from the lane's log).
- **Taken**: `since_first_entry`, the GM's rule (`specs/501-lane-builder-followups-8/request.md`).
- **Reopens**: a time on the line that is later than the entry of a change still in the stage.

## A builder at work is a live one in the tree (2026-12-22, 501 T68)

- **Weighed**: a held tree counted for a recent line of its task or any process in it, or only for a live builder.
- **Rejected**: the wider reading: the line gave 6 builders with 3 at work, four having stopped at their context cap.
- **Taken**: the live builder alone, in `at_work_over_allowed`.
- **Reopens**: as the entry of 2026-12-12.

## Conditions and arithmetic in the template (2026-12-22, 502 T02)

- **Weighed**: the syntax of our own grown to hold conditions and sums, or a template language that has them; and what a file
  that does not read gives way to: the built-in format, as 499 T44 had it, the last good line, or the last good template. The GM's words
  are in `specs/502-lane-builder-followups-9/request.md`.
- **Rejected**: our own: it needs a parser and evaluator written, tested and kept. It would have built sooner: the crate alone took 67 s
  once a target directory (502 T02's plan section, which says that the cost of a render was not soundly measured).
- **Rejected**: the last good line: kept as text, it would freeze the counts.
- **Rejected**: the built-in format; no source gives the reason.
- **Taken**: Jinja, by the `minijinja` crate; each state's own word moved to the template too; and the last good template kept.
- **Reopens**: a change of wording alone that needed a change of the code.

## An ident of its own (2026-12-25, 528 T43)

- **Weighed**: which decision owns what the line says: `STATUS_SEGMENT_KEPT`, `POOL_TREES_KEPT_BUSY`, `COORDINATOR_ONLY_ORCHESTRATES`, or
  one, two or three idents of their own, as the survey's readers variously named them.
- **Rejected**: `STATUS_SEGMENT_KEPT`: it keeps the line from dropping out while it is made. Its bounds could all change with no word of
  the line weighed again. Its rule on a tree read as empty stays with it, moved by nothing here.
- **Rejected**: `POOL_TREES_KEPT_BUSY`: it rules which work a tree is given. The queued count reads its run list and hands out nothing.
- **Rejected**: `COORDINATOR_ONLY_ORCHESTRATES`: it owns who edits the template, and not that the words stand in one.
- **Rejected**: an ident for the counts, one for the template: a word on the line is weighed with what it counts and with what the rest
  of the line says already.
- **Taken**: this ident; no behavior changed.
- **Reopens**: a rule of this card changed for a reason no other of its rules shares.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T07-03-46Z/` - the line and `make lane` agreed on the hand-ins waiting, 28 for promotion and 698 for
    validation beside a parked batch of 118; of the 10 commits that changed the template since it became Jinja, 9 changed code too.

## The session's turns on the line (2026-12-25, 524 T13)

- **Weighed**: where a day of too many turns is said: the status line, the hourly step-back, or a wake of the watchdog. The GM's words
  are in `specs/524-lane-builder-followups-15/request.md`.
- **Rejected**: the step-back: it is switched off.
- **Rejected**: a wake: it would be one more turn.
- **Rejected**: counting in the status line's refresh: it does not know which transcript is the coordinating session's.
- **Taken**: `busy_day_said`, for the reasons `why.md` gives under it. Answers RN-253 with `busy_day_said`.
- **Reopens**: the line naming three ordinary days in a week (a GUESS), or a day the GM calls chatty that it did not name.

## The words of the turns that the GM did not start (2026-12-25, S153)

- **Weighed**: how the cure of `GM_ESCALATIONS_FILTERED.unasked_turn_quiet` is measured: messages, or words.
- **Rejected**: messages: one long message costs the GM more than three short ones.
- **Taken**: words, beside the turns in `make session-turns`, the days already counted made again once so that they can be compared.
- **Reopens**: a day the GM calls chatty whose words are few.

## The session's turns off the line, their count kept (2026-12-25, the GM; the commit that adds this entry)

- **Weighed**: the count taken out, or its fields kept and the template printing none of them.
- **Rejected**: taking it out. The GM, 2026-12-25: "definitely don't take that out or anything, but I think I'm okay with my status line
  ending with validation off 182 queued without the turns today".
- **Taken**: the template's line made a comment; `turns_today`, `turns_bar` and `turns_causes` are filled as before.
- **Reopens**: the GM asking to see the count, or a chatty day that nobody noticed.

## The lines of those turns (2026-12-25, S1509)

- **Weighed**: words alone, against the lines they stand in beside them.
- **Rejected**: words alone: "Nothing for you yet." is four words and a whole message to the GM, so that a day of them reads as quiet.
- **Taken**: `busy_day_said`, both counted; the days already counted are made again once.
- **Reopens**: a day the GM calls chatty whose words and lines are both few.

## The turns that ended with nothing to tell (2026-12-25, S1532)

- **Weighed**: a lone mark passed over as no line, as S1509 had it, against each empty end counted by what woke it.
- **Rejected**: passing over it: three messages of one period reached the GM on 2026-12-25 and no count showed them.
- **Taken**: `busy_day_said`: an end with no text, a lone mark, or a stock line (`Nothing for you yet.`, `Noted.`). Other words that come to
  nothing cannot be told from news by a count.
- **Reopens**: a stock line of another form met often.

## The turns that spoke (2026-12-25, S1588)

- **Weighed**: every word a turn the GM did not start wrote, or those they were shown.
- **Rejected**: every word: from S1588 on most are kept off the screen (`GM_ESCALATIONS_FILTERED.unasked_turn_quiet`).
- **Taken**: `busy_day_said`: the words and lines shown, the turns that showed any and the texts held back, each apart; the ended day's figure is
  given to the session with the GM's next prompt, since a wake to say it would be one turn more.
- **Reopens**: a text shown that the count has as held, or the other way.

## Stuck only with nothing at work (2026-12-26, S1345)

- **Weighed**: the lane's log alone, the machine's processes alone, or both.
- **Rejected**: the log alone: a check writes its line when it ends, so one begun after a red's repair is owed is not seen.
- **Rejected**: the processes alone: between two checks of one search none runs, and the runner has waited 139 seconds there for a lock.
- **Taken**: `stuck_means_idle`, both. On 2026-12-24 the line read `stuck` from 2:47 to 2:56 AM while a search ran.
- **Reopens**: `stuck` on the line with the promotion runner at work on the red.

## A red left on `staging` reads as stuck, not as run again (2026-12-26, S1252)

- **Weighed**: a first attempt: an ejection told from a fix on top by the `eject` line's `why`, or by a mark on the line.
- **Rejected**: the `why`: a change held for the round arbiter, or one `develop` holds, keeps the red's own, so the line read `rechecking`
  with nothing taken out.
- **Taken**: `stuck_means_idle` unchanged, the mark read; a held change names the round arbiter as what promotion waits for.
- **Reopens**: `rechecking` on the line with no change taken off `staging` since the last snapshot.

## The empty trees are not named with the scheduler off (2026-12-27)

- **Weighed**: the condition in the template, on a new field; the list left out of the watchdog's reading too.
- **Rejected**: the watchdog's: with the scheduler off the session hands out by hand, and an empty tree is still news to it.
- **Taken**: `empty_while_scheduled`, in the line alone. The GM: "When the scheduler is turned off, can you make it so that the status line
  doesn't show the `(empty: b1, b2, ...)` part?"
- **Reopens**: a tree forgotten because the line did not name it.

## The designated work counted alone (2026-12-27, 531 T02)

- **Weighed**: the ranking's picks of the moment, against every member that waits for a builder, by the run list's rule; and at 0 nothing
  said, as today, against `0 designated queued`.
- **Rejected**: the picks: he asked for "the number of designated tasks". Nothing at 0: the line would not show that the mode stands.
- **Taken**: `queued_leaves_out_held` as it now reads. The GM: "don't list them individually, just say e.g. `21 designated queued`".
- **Reopens**: a count under a designation that differs from `make designate`'s open members less those held or in a tree.

## The turns that spoke, with nothing held back (2026-12-28, S2284)

- **Weighed**: the count of S1588 kept for its days, or every day counted alike by all its words.
- **Taken**: `busy_day_said`: kept for its days, since a transcript shows by the prompt's line which texts the GM never saw. From S2284 on all are
  shown (`GM_ESCALATIONS_FILTERED.unasked_turn_quiet`), so all are counted, a wake's verdict among them, and an end in one word is an end
  with nothing to tell, as that line asks for one.
- **Rejected**: all alike: the days before and after could not be set beside each other.
- **Reopens**: a text the GM saw that the count leaves out.
