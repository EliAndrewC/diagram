## The entries printed whole save no price that shows (2026-12-28, S2568, `reviewer_finds_the_rule_first`, `judged_without_a_plan_review`)

- **Weighed**: what S2544's bundle saves, by the 12 plan reviews and the 24 runs of `rule-check` that had it. On Opus a plan review's middle price is
  270 k against 256 k, 1.06 times (0.80 to 1.21): no saving shows, and a halving is ruled out. First verdicts find attempts left out as before, 11 of 21
  against 55 of 98. 31 of the 36 still opened a history, so S2544's `Reopens` case has come.
- **Taken**: the bundle stays: it prints a plan's reviewer a fifth of the history it read, and loses nothing that shows.
- **Taken**: S2561's question tells the lot's saving anew. Since S2592 the rule is judged on Sonnet at 107 k, so before the hand-in the lot saves 9 to
  12 M a day (GUESS) and not 20.
- **Rejected**: waiting for 30 plan reviews: since S2592 a plan review judges no process rule, so no more will come.
- **Measurements**:
  - `2026-12-28/s2568-after/results.md`: both forms by price, calls and histories opened, the first verdicts, and why `saved.py` of S2565 tells the forms apart wrongly.
- **Reopens**: `rule-check` put back on Opus, which makes the lot's saving what S2565 told.

## A moved task keeps the verdicts on its rule (2026-12-28, S2617, `rule_judged_apart`)

- **Weighed**: a further attempt after S2054 and S2639, not enough because a plain bug: they kept a CLEAR whose task got a new neighbor, or which
  `make decide` had given, and `make task-move`,
  which renames the task inside its answers, went on carrying the plan review alone (529 T03 gave the rule a verdict of its own, S2592 every
  task's). S2026, S2117 and S2586 are other causes of a verdict asked again. **The cause**: a verdict stands for a digest of text that
  other tools rewrite, and nothing told them of it.
- **Taken**: the verdicts, the second read and the rounds go with the task, under the digest of the answers as the move rewrote them. One that was
  stale stays so.
- **Taken**: a moved task is drawn for a second read by the number it was first judged under, and `make process-changes` counts its rounds once.
- **Rejected**: the task's id left out of the digest: every verdict kept would have been stale at once, and an answer that names another task moves too.
- **Reopens**: a moved task whose rule is judged again on answers that only the move changed, or a verdict that the move made current on answers nobody judged.

## A row that `make decide` cleared is not settled again (2026-12-28, S2639, `judged_without_a_plan_review`, `rule_judged_apart`)

- **Weighed**: a further attempt after S2054 and S2026, not enough because other: they mended the digest of the answers. S2117 and S2586
  brought this fault: the cleared row keeps the decisions that refused it, and
  `make decide` run again compared the judged text with itself (S2605). **The cause**: the settling read a row's refusals without its verdict.
- **Taken**: only a blocked row is settled. A second read's block of answers so cleared holds them, where it was passed over; a second read's
  verdict says `"read": 2`, and is refused without `RULE=2`, which S2605 dropped.
- **Rejected**: taking the refusing decisions out of the cleared row: the next reviewer is told of them.
- **Reopens**: a task refused after `make decide` cleared it, its answers unchanged.

## Sonnet's and Opus's verdicts on one rule are laid side by side (2026-12-28, S2602, `changes_counted`)

- **Weighed**: a first attempt at a trouble that S2592 left aside and said so: it kept Opus's second verdicts and no command read them. 529 T15,
  529 T17 and S2029 are other troubles: what the changes, the questions and the target's row came to.
- **Taken**: a pair is two verdicts on the same answers, and Sonnet's is its first there, since a later round is told what Opus blocked on.
  Where the answers were mended before Opus read them, the task is named as no pair: S2605, one of the first three.
- **Taken**: a block counts in the share where Opus's verdict says it asks more of the work; one for words alone is listed apart.
- **Taken**: a block by both, with a point of Opus's that Sonnet did not name, is listed beside the share, which does not see it, and the
  point is marked where it asks more: S2635, of whose three attempts Sonnet named one (2026-12-28).
- **Rejected**: "changed the work" read by the program: it stands in the builder's edits, and the agent at the looks reads those of the tasks listed.
- **Reopens**: a task told as missed, or as a false alarm, that its two verdicts do not show so.

## A finding that names no harm ends the rule's review too (2026-12-28, S2633, `judged_without_a_plan_review`)

- **Weighed**: a further attempt after S2586 and S2117, not enough because the rule was too loose: a refused rule and a reason still went to a second
  round, whatever they would have done.
- **Taken**: the one rule for both reviews, in `PLAN_REVIEWED_BEFORE_TICK`, whose entry of the same task says why; `asks_more` and `left_out` go.
- **Taken**: a rule that a finding asked for is settled so. The hand-in asks its citation, its entry and its trigger, and `make decide` its answers,
  which S2586 had left to a reviewer.
- **Taken**: the looks of S2117 and S2586 go with the fields they counted; S2633's take their place.
- **Reopens**: a rule named anew on such a line that a later look finds wrong.

## A landed change's rule goes to the rule's judge, its sum to the plan's (2026-12-28, S2601, `hand_fix_judged_at_first_look`)

- **Weighed**: a further attempt after S2592, not enough because other: it moved the rule's check before the hand-in to Sonnet and left the look
  after landing on Opus, since one run there judged a speed-up's sum too. S2587, S2586, S2550, S2544 and S2117 cut how many are judged, how often or
  what is read, and S2565 measured. 529 T07, which made this look, S2228, S2212 and S2303 are other troubles. **The cause**: one asking held two judgments, so the dearer set the model for both.
- **Taken**: two askings, two bundles and two verdicts. The rule goes to `rule-check`, the sum to `spec-fidelity`, and either is asked again by
  itself where it is left unjudged.
- **Taken**: a verdict on one part by the other's judge, or on both at once, is refused, so that neither passes for the other.
- **Rejected**: a change with a sum sent whole to Opus: less code, but its rule would be judged by the plan's reviewer, whose page says the
  rule is not its own.
- **Rejected**: a second read on Opus of one in five here: S2592's 100 pairs compare the same agent on the same kind of bundle.
- **Reopens**: S2592's figure putting the check back on Opus, or a landed change with either part unjudged for over a day.

## The rule is judged by an agent of its own, on Sonnet (2026-12-28, S2592, `rule_judged_apart`, `judged_without_a_plan_review`)

- **Weighed**: a further attempt after S2544, not enough because other: it took the opening of histories away and left the reader on the dearest
  model; after S2565, not enough because other: it measured, and left judging fewer to the GM; and after S2117, S2095, S2037 and 529 T12, not enough because other: they
  took rounds or reading off and left the price of one read. **The cause**: the rule was put into the plan's review, so it was read at the price of judging a plan.
- **Taken**: `rule-check`, pinned to Sonnet, ahead of its trial. The GM: "doing things like cutting over to Sonnet in advance of some of the
  measurements that we would ordinarily take ... And then we can take the measurements after the fact". As many changes are judged as before.
- **Taken**: one task in five read by the same agent on Opus, on the same bundle and answers, so that the model alone differs, for 100 tasks.
  A block by either holds the work, since a fault found would else be built.
- **Rejected**: `spec-fidelity` as the second reader: two texts would be compared, and its page would keep a procedure it no longer needs.
- **Rejected**: here, a change judged after it has landed moved too: that run on Opus may judge a speed-up's sum as well (S2601).
- **Taken**: more than one in ten, the task's line, is what puts this check back on Opus. It stands here in place of `CHECK_AGENT_PINS_ITS_TIER.downgrade_after_trial`,
  which puts a check back at the first fault it let through: with no trial before the move, one miss is a count begun and no verdict.
- **Taken**: a task built inside another is judged by its host's section, which holds its answers, and `make decide` on the host prints its dispatch.
- **Reopens**: more than one in ten of the blocks that changed the work let by on Sonnet; a middle run on Sonnet that costs above two thirds of one on
  Opus (GUESS), as `escalation-check` took 2.7 times the tokens there; or a day of its false alarms that costs more than it saves.

## A task briefed again is told what is newer than its last confirmation (2026-12-28, S2310, `confirmed_at_the_start`)

- **Weighed**: a further attempt after S2289, not enough because the rule was too loose: it compared every brief with the filing, so a task
  briefed again was sent to the file for a change its builder had confirmed already. **The cause**: a confirmation did not say what it was made against.
- **Weighed**: S1907 and S1919 (the file's folder) and 529 T12 (tasks that name no rule): other troubles.
- **Weighed**: the commit found by git from the line, or written in the line. **Taken**: written, as the file gives it. In a tree kept for the
  next builder the line is not committed, and at the hand-in it enters git on a later commit than the one it was made at.
- **Taken**: a line with no commit, or one git does not know, confirms nothing: the filing is compared with, as before.
- **Taken**: the recheck stays at the start, settled 2026-12-28 by escalation-check without the GM: his words name the start, 529 FR-005 says
  before anything is built, and `make decide` first runs after the first code edit.
- **Reopens**: a task briefed again that is told of a change older than its confirmation.

## The attempts at the same files are shown, and a review's bundle holds only what the change wrote in (2026-12-28, S2304)

- **Weighed**: a further attempt after S2095 and S2117, not enough because the rule was too loose: S2095 shows the entries of the rule and of its
  decision, and S2117 settles a block by naming what the reviewer found, a review late. **The cause**: an attempt recorded under another decision is
  tied to the work by the files both touched, and only the reviewer looked there: S2227's was refused for S1811, met by `split.py`.
- **Weighed**: a further attempt after S2037, S2229 and S2101, not enough because other: the first mended the rounds after the first; the second says
  the size only where a section claims to be small; the third took the blocks still owed out of the tick, since it judged other builders' sections.
  `make decide` says the size on every pass, and names this tree's own blocks alone.
- **Weighed**: the entries that name a file the work changes or touches, by their words or by the folder of measurements they cite: 4 of the 88
  attempts that reviewers found left out in 25 tasks, in lists of 5 entries at the median and 27 at most (measured 2026-12-28, method: a script
  over the kept `left_out` rows, each task's commit and the histories). By the path written whole: none of the 88.
- **Rejected**: the entries whose tasks' commits changed two or more of the same files: 23 of the 88, in lists of 23 at the median and 229 at most. A
  list so long is passed over, and it asks git for the history of each file.
- **Taken**: `block_asked` shows the first, twelve at most, and refuses nothing for them: most name the file for another reason.
- **Weighed**: a further attempt after S2010 at what the search is given. **Taken**: `own_entry_left_out`: the bundle holds the decisions that the
  change wrote in, and the tree is searched for the rest. The copy of every decision was 299 files and 5.7 MB a run. Given up: one search is now
  two, and a reviewer who leaves out `--exclude-dir` meets the change's own entry.
- **Rejected**: one search over both places: `--exclude-dir` passes over the bundle's folder of that name too.
- **Weighed**: what `make decide` takes, 6.0 processor seconds a pass: patterns searched over 10 MB of plan and archive, and 27 git calls. **Taken**:
  each pattern asked only of lines that can hold a match, one status and one diff: 1.6 seconds. The reviewer's running of figures stays (feature 239).
- **Measurements**: `measurements/2026-12-28/s2304-decide/results.md`.
- **Reopens**: a review refused for an attempt that names a file of the work and that `make decide` did not show, or a reviewer who met the change's
  own words in the tree.

## A mark counts in any trigger of the task (2026-12-28, S2335, `finished_change_recorded`)

- **Weighed**: a further attempt after 529 T18, not enough because of a plain bug: it read the first named rule's trigger alone. S2312 marked its
  figure in `MARKDOWN_SIZE_CAPPED`, which its field did not name, was refused, and reworded its answer to `None` to pass. **The cause**: a work's
  figures may stand in the triggers of several decisions, and the answer is one.
- **Taken**: the triggers of the task in every decision are read for the mark. The three figures stay asked of the first rule's alone.
- **Rejected**: the triggers of the rules the field names: S2312's would be refused still.
- **Reopens**: a mark in one trigger while the answer names a figure of another.

## A count with a thousands comma is read whole (2026-12-28, S2367, `past_cases_counted`)

- **Weighed**: a further attempt after S2302, not enough because of a plain bug: a count was read as digits alone, so S2353's `stopped 0 of 2,017`
  was `stopped 0 of 2`, and its trigger was asked for that. **The cause**: the pattern let a number end at a comma that more digits follow.
- **Taken**: `2,017` is read as 2017, and a number that goes on in another way (`2,01`, `2.5`) is no count, so the answer is refused.
- **Rejected**: commas refused: S2353's builder wrote what a reader expects.
- **Reopens**: a share in a trigger that is not what its task's answer says.

## The printed command failed on a path with a placeholder in it (2026-12-28, S2066, `earlier_attempts_printed`)

- **Weighed**: a first attempt at this trouble. The MANIFEST of a plan review prints `make rule-history ... FILES="<the task's touches>"`, and
  S1401's held `research/site/q/<id>.html`: the recipe pasted `FILES` into its shell line, the shell read a redirection (`cannot open id: No such
  file`), and the reviewer was shown no earlier attempt.
- **Rejected**: quotes round it in that one recipe: the list would be one word, and four other targets pasted it too.
- **Rejected**: paths with a placeholder left out of the printed command: another character of the shell's would fail as before.
- **Taken**: `FILES` in the Makefile's `FREE_TEXT`, read as `$$FILES` by every recipe, split with globbing off where it is a list. Given up: a
  glob in `FILES=` is no longer opened by the shell.
- **Reopens**: a `make` command printed for a reviewer that its shell or make's cannot read.

## The builder is shown the earlier attempts where it reads its task (2026-12-28, S2474, `earlier_attempts_printed`)

- **Weighed**: a further attempt after 529 T12, not enough because other: it kept the attempts from the builder for what a command at its start cost, and
  question 2 then sent each builder to run that command. **The cause**: the page asked for a command where a page the builder reads
  already could hold its answer. 273 calls and 40.2 minutes on 2026-12-28 to 15:08Z, and 24 of 50 builders ran it only after their first code edit (S2454).
- **Weighed**: S2095, S2304 and 529 T03 (what `make decide` refuses and what the reviewer is given): both stand. S2066 (a path the shell
  misread): another trouble.
- **Taken**: `make plan-section` shows the entries to read first, with their `Reopens` lines, while question 2 is open. The command stays for the
  plan's reviewer, a filing and a fix made by hand.
- **Rejected**: the question's history dropped, `make decide` alone naming what is left out: it first runs when the approach is built, and the GM asked that
  the change begin by "consulting the history" (feature 529's request, 2026-12-25).
- **Rejected**: the decision's other entries shown too: up to 32 for this rule, most of other troubles, and `make decide` shows them. They are counted.
- **Rejected**: a row for the command as a step of its own: refused by its reader, `BUILDER_STEP_WEIGHED`'s entry of S2454.
- **Rejected**: a task with no rule yet asked for one there: 529 T12 took that out.
- **Reopens**: builders still running `make rule-history` 50 times a day or more, or an attempt shown at the start and still left out at the review.

## What a change needs of its decision's pages is shown whole (2026-12-28, S2550, `earlier_attempts_printed`)

- **Weighed**: a further attempt after S2474, not enough because other: it showed each entry's heading and told its builder to open the entry, and
  said nothing of the rule's words or the trigger's form. **The cause**: a page that names a place and not what stands there sends its reader to the
  whole file. Of 347 builders whose task named a rule, 296 opened its card, history or `ident.json`, or ran `make rule-history`: 5.5 M of price a day.
- **Weighed**: 529 T12 kept the attempts from a builder for the cost of a command. 529 T03 (the reviewer's reading) and S2066: other troubles.
- **Taken**: the card's words, the entries that name the rule whole, and the trigger's form. Question 3 says itself what mends each reason, for which 177
  calls opened the checklist.
- **Rejected**: every entry whole: one that only shares a note or a task is mostly of another trouble. It stands by its heading.
- **Rejected**: a real trigger as the example: some hold a figure that the hand-in now refuses.
- **Weighed**: what it costs. It adds some 1.5 M a day to what `make plan-section` prints, so 4.0 M at most is saved, not the 26 M (GUESS) of the task's title:
  most of what builders open under `docs/process/` belongs to no rule their task names.
- **Measurements**: `measurements/2026-12-28/s2550-process-pages/results.md`.
- **Reopens**: builders who open their rule's own pages as often as before, or an entry shown by its heading that its builder needed whole.
