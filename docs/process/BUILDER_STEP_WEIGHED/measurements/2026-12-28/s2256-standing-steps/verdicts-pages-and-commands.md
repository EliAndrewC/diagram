# S2256: what the reader said of each standing step, pages and commands

The `builder-step-check` agent's replies of 2026-12-28, as given, in its own words; "my count" is the reader's. The rows of
`rust/gate/crates/checks/builder-steps.json` hold each verdict and its `later`. What was asked and what follows: `results.md`.

## brief, as it stands since S1913: REFUSE

- **Later**: The block itself earns its place. Leave the unsettled or unreadable rule, and the placement checklist with it, to `make decide`, which already refuses it once the work is known. Write the rule file only where something changed since filing.
- **Evidence**: 594 briefs on 2026-12-26, a median of 2.5 s from prompt to first call, so about 25 minutes (my count, 350 transcripts; rough). 78 of those 350 had a `RULE: read ...` line. Calls on the rule file up to the first edit: about 42 minutes over 37 builders on 12-26, 32 over 27 on 12-27 (my pattern match, leans high). Of the 66 rule files written on 12-28 up to about 05:20Z, 19 say nothing has changed, 24 ask for an unsettled rule, 23 report a real change (my count, by file date). `make decide` refuses an unsettled rule: plan/questions/answers/change.rs:91.
- **Questions**: seen FAILS (no count); minutes_day FAILS (a guess of 5, the rule file left out); later FAILS (it covers the block alone); done again FAILS (`make decide`); narrower FAILS (19 of 66 say nothing has changed); waited HOLDS; out before HOLDS
- **Reader**: `ad9453c25a6ae4eb4`, acted on by S2289

## brief, before `points_to` was on its row: ADOPT

- **Later**: The block names this task's tree, kind, stop point and hand-in line, which must exist before any work. Promotion comes after the builder has ended. It is made per kind and held under 2,000 characters.
- **Evidence**: rust/gate/crates/task_brief/src/builder_brief.rs:291-395. docs/process/BUILDER_BRIEF_FROM_TOOLING/why.md: the session broke the sizing rules five times in one day with nothing refusing. 594 briefs on 2026-12-26 (my count, builder-pool.log).
- **Questions**: all hold
- **Reader**: `aa91762c383ebd0bc`

## read: docs/instructions/builder/common.md: REFUSE

- **Later**: Keep the page. Put A LIGHT TREE in a page the light brief names, and leave STOP POINT, A FUNCTION REFUSED and the verdict steps of A CHANGED GUARD to the commands that refuse. Lost: a turn (median 14 s) where a rule is met late.
- **Evidence**: 17,812 bytes against the row's 14,810. Passages to go: lines 51-59 (split.rs `refusal` says it), 84-89 (56 of 594 briefs were light on 12-26, 359 of 656 on 12-25; my count), 98-100 (rustc/lint.rs:170 says it), 142 on (messages.rs:284 prints bundle and verdict; keep S1282's "only the messages you changed"). Also the past-`builder` half of THE REVIEW TIER, 61-67: the setting has been `builder` since 12-09 and the brief prints the other form. Also the background-rewrite part of FOREGROUND (background.rs does it). Against a short page: S1840's results.md, rule reading 9 s of 228 s, 7.5% of input tokens.
- **Questions**: narrower FAILS (light, review-tier and guard passages go to builders who do not need them); done again FAILS (refusals already say them); minutes_day FAILS (a guess of 5: S1840's 9 s for all the rule files times 594 is about 89 min for the set)
- **Reader**: `aa91762c383ebd0bc`, acted on by S2279

## read: docs/instructions/builder/common-end.md: REFUSE

- **Later**: Keep the hand-in, report, ALREADY_BUILT and conflict rules. The `make task-add` arguments can be said by that command's own refusals, and ARBITER_FIX by the brief. Lost: perhaps one refused filing, a turn each.
- **Evidence**: Passages to go: in the last bullet, all the bracketed detail on KIND, RESEARCH, LANDS_CODE, DOCS_MINUTES, FIGURES, DETECTION (task_add/research.rs:18, compiler.rs:32 and priority.rs:80-85 ask for theirs; keep the bare command); the ARBITER_FIX item (builder_brief.rs prints it filled in on the HAND IN line); every WHY sentence. Page is 8,806 bytes against the row's 7,397.
- **Questions**: narrower FAILS (arbiter fixes are rare); done again FAILS (brief and task-add print the same); minutes_day FAILS (guess)
- **Reader**: `aa91762c383ebd0bc`, acted on by S2279

## read: docs/instructions/builder/fix.md: REFUSE

- **Later**: Keep plan-beside-work, small change, process change, and fix the cause. The three repair passages belong in a page named only by a brief with a REPAIR line, which the brief already knows. Lost: nothing for a repair; other builders read less.
- **Evidence**: Passages to go: line 64 (coverage repair), 68 (repair of a ticked task), 72 (correctness-tier repair), and 57-62 (signals on old code: one day's fault, 2026-12-05, and the page says every send since goes through `l7r_os::signal`, which refuses it). Repairs were about 15 of 572 fix briefs on 12-26 (my rough match on the pool log). Page is 6,881 bytes against the row's 5,376.
- **Questions**: narrower FAILS (repair rules read by every fix builder); seen FAILS for the signals passage (one incident); minutes_day FAILS (guess)
- **Reader**: `aa91762c383ebd0bc`, acted on by S2279

## read: docs/instructions/builder/measurement.md: REFUSE

- **Later**: Keep the kind's rule, the Measurement questions, time in a record, where the record goes and its decision entry. The old filing checklist can be printed by `make decide` where a section has none. Lost: nothing found.
- **Evidence**: Passages to go: lines 20-28 (THE FILING CHECKLIST; fix.md says `make decide` prints it, its items are at plan/checklist.rs:33, and S1104's question list replaced it), the two WHY passages in 30-37, the 2026-11-29 story in the first paragraph, the replay WHY at the end. Read for 4 measurement briefs on 12-26, 16 on 12-25 (my count), so the gain is small.
- **Questions**: narrower FAILS (a form for old files only); done again FAILS (`make decide` prints it); minutes_day FAILS (guess, too high for 4 to 16 reads)
- **Reader**: `aa91762c383ebd0bc`, acted on by S2279

## read: docs/instructions/builder/build-half.md: REFUSE

- **Later**: Keep the handoff, what may go onto `staging`, and the one-hand-in ending: only this builder can act on them. The history of why the hand-in puts off two asks can stand in the decision's why.md. Lost: nothing a builder acts on.
- **Evidence**: Passages to go: in lines 20-25, all after "writes no plan section" (how the hand-in reads the kind, 461 T60, the T08 to T44 WHY); "Three of three such tasks..." in 5-8; the closing WHY of 27. The hand-in does this by itself. 9 briefs on 12-26 (my count), so the gain is small.
- **Questions**: narrower FAILS (history no builder acts on); minutes_day FAILS (guess, too high for 9 reads)
- **Reader**: `aa91762c383ebd0bc`, acted on by S2279

## read: docs/instructions/builder/closing-half.md: REFUSE

- **Later**: Keep it, less two clauses of history. The handoff, the review beside the owed tests and the build half's code in the tree must be known before the work. Lost: nothing.
- **Evidence**: Passages to go: "its block told it to run `make crate-checks` for real coverage until 451 T308 brought it into line", and "past it, the `Decisions:` list..." (the brief prints that form, builder_brief.rs:320-333). 1,144 bytes, 9 briefs on 12-26 (my count): a very small gain.
- **Questions**: narrower FAILS (those two clauses only); minutes_day FAILS (guess, too high for 9 reads)
- **Reader**: `aa91762c383ebd0bc`, acted on by S2279

## read: docs/instructions/builder/fixup.md: REFUSE

- **Later**: Keep the merge, head start, coverage in one run, small findings and what one pass cannot fix: a batch has one fix-up, so a rule learned late costs the batch. The function-length rule is said by the lint. Lost: nothing found.
- **Evidence**: Passages to go: lines 33-36 (A FUNCTION TOO LONG; rustc/lint.rs:170 prints it, but add `// ONE STEP:` to that text first), 45 (a reused builder is the session's choice, not the fix-up's), and the WHY and history sentences in 13-31 and 38-43. No fix-up brief since 2026-12-22T17:35Z (builder-pool.log), so it costs nothing on most days now.
- **Questions**: done again FAILS (the lint says 33-36); minutes_day FAILS (guess; 0 reads by fix-ups on 12-26)
- **Reader**: `aa91762c383ebd0bc`, acted on by S2279

## read: docs/instructions/builder-report-format.md: REFUSE

- **Later**: Keep the headline, the three-line small report and the field list. No command checks a report, so nothing else can say the form. The adoption history and WHYs can stand in the decision's why.md. Lost: nothing a builder writes by.
- **Evidence**: Passages to go: lines 5-9 (adoption and its measurement); in 12-20 the GM quote and token history, told again in common-end.md; in NOT BUILT the WHY (494 T42) to its end. Put A SMALL CHANGE first, so its builder can stop there: 108 of 497 reports written on 12-26 had five lines or fewer (my count by file date). 8,753 bytes against the row's 7,178.
- **Questions**: narrower FAILS (small changes read every field); done again FAILS (common-end.md says the file-and-headline rule too); minutes_day FAILS (guess)
- **Reader**: `aa91762c383ebd0bc`, acted on by S2279

## read: .claude/agents/builder.md: REFUSE

- **Later**: Keep the file: it makes a builder launch without the root CLAUDE.md, and says how to start. Its account of the model setting and of its own origin is for the session, and stands in audits/builder-agent.md. Lost: nothing.
- **Evidence**: Passages to go: lines 19-20 ("Your model and effort are the session's..."), the GM quote and 470 T103 history in "Who you are", and step 3 of "How you start" (common.md's Indexes item says it). Gain in tokens is real: docs/process/audits/builder-agent.md, paired probe of 2026-12-04, 21,128 to 18,935 at launch. 2,167 bytes against the row's 1,904.
- **Questions**: narrower FAILS (the model paragraph asks nothing of a builder); done again FAILS (step 3); minutes_day FAILS (guess)
- **Reader**: `aa91762c383ebd0bc`, acted on by S2279

## make decide: ADOPT

- **Later**: It builds the bundle the plan review reads, and that review steers the work while it is being built. At promotion the builder and its tree are gone, so a BLOCKED plan would need a repair by a fresh builder.
- **Evidence**: PLAN_REVIEWED_BEFORE_TICK/why.md `tick_held`; fix.md:14 (the GM, 2026-12-23). Mine: 76 of the 188 waits that showed a verdict said BLOCKED; 847 of about 2,470 runs were refused, 140 of them only for unlabeled figures. Cost file: 646 and 179 min; alone, a call's median is 9.5 s.
- **Questions**: all hold, `narrower` only just: the median session runs it 4 times, and the label-only refusals are the part to cut. Builders wait on it.
- **Reader**: `a57186d92c607c715`

## make guard-messages: REFUSE

- **Later**: Validation's full hooks-test already judges every wording, and promotion runs the suites of changed guards. One message-check over all owed wordings there would do. Lost: a red suite or wording is seen later, by someone other than its author.
- **Evidence**: hooks-test.mk:139,151 (a red wording fails only the full run, at make done and develop-to-main). Mine: 80 runs red on wording, 25 on a suite, in 14 of 124 sessions. Cost file: 531 and 122 min. Event log, both days: 152 min in guard builds, 114 of slot wait and 52 of shared build (these overlap), 50 in the cases.
- **Questions**: later - an unread wording breaks nobody on develop; done again - both halves are asked at the gates; minutes_day - 6 times its row on the 26th, mostly building and queuing.
- **Reader**: `a57186d92c607c715`, acted on by S2277

## make task-add: ADOPT

- **Later**: Only the builder saw the fault; no gate can find what was seen and left. Listing it in the report instead moves each filing to the one coordinating session, which must then rebuild its paths and figures.
- **Evidence**: common-end.md:66 (451 T289). Mine: 580 runs in 213 sessions, 325 refused for their form, about 255 not. Cost file: 137 and 55 min against 729 stated; alone, a call's median is 3 s.
- **Questions**: all hold; its cost is the form, with over half the runs refused, so fewer required fields would save more than moving it.
- **Reader**: `a57186d92c607c715`

## make wait-reply: REFUSE

- **Later**: The verdict is needed only at the hand-in, so one read just before make builder-done would do, with a wait only if it is still owed. Lost: a BLOCKED is learned later, after more has been built on the plan.
- **Evidence**: fix.md:15-17 says do not wait; common.md:134 says repeat it until the reply lands. Mine: of 572 dispatches waited on, 470 were waited on within 60 s, 223 with no tool call between; the next call was the hand-in after 174 of 610 waits. Cost file: 598 and 192 min against 59 stated. The time is the reviewer's.
- **Questions**: waited - blocking, against the GM's order of 2026-12-23; minutes_day - 10 times its row on the 26th; narrower - it could be asked once, at the end. Some waits may have had no work left beside them; I did not separate those.
- **Reader**: `a57186d92c607c715`, acted on by S2278

## make plan-section: ADOPT

- **Later**: A builder needs its task's section before it can build, so nothing after the hand-in can stand in for it. The other way is reading whole plan files, which costs more context.
- **Evidence**: common.md:153-156 (451 T499, T501: direct reads carried 3.68 MB in two days); brief line at builder_brief.rs:265. Cost file: 32 and 7 min for 645 and 183 calls; alone, a call's median is 1.4 s. Mine: median output 7.4 KB, of the whole call.
- **Questions**: all hold. Mine: about 166 calls were blocked by builder-confine and did nothing, mostly for reading too much in one call.
- **Reader**: `a57186d92c607c715`

## make plan-delta: ADOPT

- **Later**: A plan block changed after its CLEAR needs its own review before the tick, and this bundles only the changed blocks. Left to the landing, the plan gate refuses the whole batch that carries it.
- **Evidence**: PLAN_REVIEWED_BEFORE_TICK/why.md `tick_held`, `blocks_judged`; hand_in/unreviewed.rs:1-4,19. Mine: 462 runs in 250 sessions, 232 gave a review to dispatch, 86 said none was owed. Cost file: 66 and 8 min; alone, a call's median is 8.5 s.
- **Questions**: all hold, `narrower` only just: the brief (builder_brief.rs:326) names it to every builder at this review tier, where only a block changed after its CLEAR needs it.
- **Reader**: `a57186d92c607c715`

## make switches: REFUSE

- **Later**: The brief could print the one word a builder needs, whether research is open or deferred, once for all. Lost: nothing, unless the switch is thrown while a builder works.
- **Evidence**: common.md:23 is the one place builders are told of it, for a label on a new drawing decision; I found no line in the brief's code that prints it. Mine: 43 calls in 29 sessions, several reading other knobs. Cost file: 5 and 2.5 min.
- **Questions**: seen - I found no count of a decision made under the wrong switch; narrower - only drawing work needs it. The minutes are not the reason.
- **Reader**: `a57186d92c607c715`, acted on by S2279

## make hooks-test: REFUSE

- **Later**: It is already done once for all: promotion runs the suites of changed guards and validation runs every one. Lost: nothing a builder is asked for, since common.md tells them not to run it.
- **Evidence**: common.md:113; lane_tier/src/snapshot/skipped.rs:116 (hooks-changed HOOKS_OWN=); hooks-test.mk:151. Mine: 21 calls in 6 sessions, nearly all SUITE=<guard>, several blocked by static-runs. Cost file: 19 and 2 min against 375 stated.
- **Questions**: later - promotion and validation find it; done again - the same suites run there; narrower - no builder owes it.
- **Reader**: `a57186d92c607c715`, acted on by S2279

## make builder-next: REFUSE

- **Later**: Handing out work is the coordinating session's job, and make builder-done already prints the next pick. Lost: nothing; a fix-up's task comes in its brief.
- **Evidence**: POOL_TREES_KEPT_BUSY/CLAUDE.md:12 `next_named`; fixup.md:6 says what it prints and tells no builder to run it. Mine: 27 calls in 12 sessions, several in the coordinator's tree or on work about the queue itself. Cost file: 12 and 0 min.
- **Questions**: seen - I found no count of a fix-up that skipped a task; done again - builder-done prints the pick; narrower - no builder needs it.
- **Reader**: `a57186d92c607c715`, acted on by S2279
