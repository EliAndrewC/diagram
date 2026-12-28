# Twenty tasks to band from their filing text alone

Open no other file and no record of what became of them. For each, one line: `<id> <severity> <saving> <cost>`.

- severity, of a bug (else `-`): A stops everyone; B has happened and lost work or gave a wrong result nobody was told of; C has happened and cost time, tokens or attention; D small, or found by reading or by trying to break it and never met in our work.
- saving, of a task that saves time (else `-`), in builders' minutes a day, some 240 tasks being finished a day: 0 under 5; 1 from 5 to 20; 2 from 20 to 100; 3 over 100.
- cost of doing it, in one builder's working minutes: S under 20, M 20 to 60, L over 60.

## S2215 (saves time)

the shared compiler cache misses 22% of the libraries a task did not change (1,521 of 6,928, S1811's results.md), and should miss next to none. Two causes stand there: libraries that staging had and develop not yet, 117 of the 190 minutes compiled, since trees start at staging's tip and only promotion fills the cache; and promotion's fill leaving only 54 or 66 of 108 libraries standing for hours of 2026-12-27 (01:11Z, 07:57Z to at least 14:19Z), its cause not looked for. Find why the fill came short and mend it, have a library staging holds served to the next tree by the cheapest way, and give the share served before and after

## S2299 (saves time)

every tool call pays 0.10 to 0.28 processor seconds before it and 0.02 to 0.13 after, some 20 a task (GUESS, 65 calls). With an empty transcript the same call takes 0.06 to 0.13, with this task's 1.8 MB 0.23 to 0.27: some guard reads back to the last message of the GM's, which in a builder is the whole transcript (inferred, not traced: rust/guard/questions/src/guards/escalation_hooks.rs is the first to look at). By the sum a call needs the four short processes of the launcher, 5 ms, and the few KB written since the last call: 0.01. Wanted: trace one call guard by guard, then what a guard learns of the transcript kept with its offset, as transcript/grown.rs does for some, and no git status after a call that could not have written a guard file. The launcher's own chain stays: it is what keeps a broken guard from locking a session out. S1443 holds the task starts read whole, S2268 the slowest runs of one guard. Judged by: works, the processor seconds of one call over a transcript of 2 MB above one over an empty one, by the bench this task keeps, above 0.03 a miss; unbroken, make guard-log, a guard whose refusals a day fall below half with no change to it, above 0; used, the calls answered from a kept offset, below 9 in 10 a miss The account it comes from: /diagram/.git/l7r-reports/first-principles-S2227.md

## S2212 (saves time)

plan review took 2.4 minutes of a change of 1-10 code lines at the mean (18 tasks of 2026-12-26 17:07Z to 12-27 03:00Z), though the GM set the review's limit at 100 code lines: say which rule sent each of these to review, whether that rule stands beside the limit, and take out what the limit was to end

## S1524 (saves time)

a filing never compiles or runs a test at promotion (the GM, 2026-12-25: 'when we file new tasks, that kicks off the compiler to run tests as part of the promotion? Surely that shouldn't be a thing that we do [...] a really high priority thing to fix'): a filing of new task files goes onto develop at once, but one that edits a standing task file waits for a batch (468 T186), and check-3995, nine edited files of specs/open/standalone-tasks and nothing else, compiled l7r_gate_process_checks, l7r_gate_program_checks and l7r_gate_program_measure, whose tests read files of specs/; (1) a commit of files under specs/ alone goes onto develop at once, new or edited, where it merges clean, the filing's own checks having passed; (2) a changed file under specs/ picks no crate to test, and a test that reads the live specs/ is given a fixture or made a check of the filing; the first item of the faster-promotions feature (525), built ahead of it

## S1749 (saves time)

the causes of crates compiled again at the same content, by minutes, from one full day of the units S1590 writes on each build line (not before a day after it is on develop: crate, seconds, features, content, unit and cargo's reason, rust/gate/crates/rustc/src/rustc/why.rs), the largest mended here and each other a task: S1590's report could lay 200 of 264 minutes of 2026-12-25 from 6 AM to 2:06 PM ET to no cause, most of it before S167 and S1507 were on develop that day; read S1277 (features, file times) and the sweep of dead builds (rust/guard/upkeep/src/guards/scratch_sweep_hooks/sweep/dead.rs, 18 of its 103 sweeps from 7 PM on 12-24 to 5:30 PM on 12-25 with the tree's manifests unmoved before and after) first

## S1606 (saves time)

make builder-checks' format reads the files as HEAD holds them in one git: head_text in rust/gate/crates/rustc/src/rustc/fmtfile.rs starts git show HEAD:<file> for each changed Rust file, 7,161 starts over 32 runs in 30 minutes on 2026-12-25 and 2,081 in the largest; one git cat-file --batch reads 500 in 0.07 s against 1.2 s (S1573, docs/records/measurements/2026-12-25/standalone-s1573-git-processes/results.md)

## S2286 (saves time)

make builder-checks has time that no step names: 34 of the 236 minutes of its runs from 03:45Z to 04:58Z on 2026-12-28, about 0.8 min a task (S2227: 18.0 s between reach-pick and slot-tell, 34.8 s between comment-form and green-tree, 22.9 s of shared-build after its tests had ended). Name each such stretch as a step first, then cut what it turns out to be, first of all what waits or reads the whole tree twice (green-tree runs three times a run)

## S1768 (saves time)

the rest of S1751: make builder-next and make builder-brief measured on a kept build that holds S1751, and brought under 5 s if they are not. On 2026-12-25 at 6:30 PM ET, with commit ac8031575d alone, four runs of builder-next took 9 to 23 s (7.7 to 17.5 s of processor) at a load of 31; S1751 takes out the parts that were about half of the sampled time. What was left in that sample: Reads::preload 0.75 s, board_in 0.65 s, stands_open 0.30 s (it lists the standalone tasks' directory again for each task waited on), offer_in 0.30 s, open_unqueued 0.18 s. builder-brief was never sampled by itself. Record the figures and the one ranking a sweep in the history of BUILDER_SCHEDULING_POLICY and POOL_TREES_KEPT_BUSY

## S2309 (saves time)

make builder-checks is still red on check process-idents in one run of four to five after S2221: 96 of its 406 runs in 46 of 93 tasks, 2026-12-28T02:19Z to 06:20Z by the event log, 21 of them S2225's, to which the shared build wrongly laid 196 baseline rows. S2221 (ff02a44147, closed) was to make them rarer, from 279 reds of that check in 1,176 runs, some 24 in 100; without S2225 it is some 20 in 100. check-runs is 4.3 a task (6.2 at the look before; needs 2), 30 of 85 tasks past 4. Of 357 runs of the look's tasks 137 were green and compiled nothing and 91 had a step end red and compiled nothing; why the 137 were run is not read. The refusals seen in the transcripts are scattered: tests of code citing a decision that name no rule of its card (the most, some 7), a history entry whose bullet has no bold label, a baseline row no longer found, a citation of an ident with no directory. Sort them all by docs/process/DECISION_FILES_HELD_TO_FORMAT/measurements/2026-12-27/s2221-check-reds/reds.py over the hours since 02:44Z, when develop held S2221, and mend the commonest: written by the check itself, or told as the file is edited. S2288 holds what one run of the check costs, not how often it is red

## S1795 (saves time)

the commit hook starts a rustfmt for a staged Rust file whose text make builder-checks already found formatted: 6,827 Rust files went through commits in the 24 hours to 2026-12-25 19:00 (git log --all --no-merges --name-only), about 46 ms of processor time each, 5 minutes a day at most; have scripts/git-hooks/pre-commit skip a text listed in l7r-cache/formatted-texts (S1753, rust/gate/crates/rustc/src/rustc/fmtfile/known.rs)

## S1608 (saves time)

an empty committed file .claude/own-wakeup-guard says that this project has its own wakeup guard, with a test that it stands while rust/guard/tree_rules/src/guards/wakeup_hooks.rs or whatever file holds that guard does: the global Stop hook steps aside for a project with its own copy, knew ours by its path, and when the file moved on 2026-12-19 (494 T41) read the whole transcript (354 MB) at each end of a turn, 1 to 3 s and up to its limit of 10 s. The hook reads the marker already, and the new path meanwhile

## S2083 (saves time)

a standalone task's hand-in waits 10 s on its tick where a feature task's waits 1.7 s (medians of 2026-12-26 from 17:00Z, 198 and 9 runs; 5.3 s before 16:00Z), and 1.8 s against 0.1 s to find its tree: find what a standalone tick reads that a feature's does not, and read only the task's own

## S149 (bug)

a light builder that sees at once its task is Rust code cannot turn it back from a clean tree: make builder-done refuses 'nothing to commit' (rust/gate/crates/task_brief/src/builder_done.rs, unfit_of) before land_hand_in/src/hand_in/light.rs is asked, and the make builder-tree-release it names records no turn-back, though common.md says to run builder-done as it stands (S136, 2026-12-25); and a task whose LANDS_CODE names code is not handed to a light tree whatever its kind (S136 was measurement/tooling, 491 T82 docs/tooling)

## S1902 (bug)

tests/hooks/test-clone-sync-hooks.sh is red in two push cases ('the push after the settings are set succeeds', 'push-to-checkout did not land on main5'): its fixture repository has docs/process but no .claude/agents, so check-process-idents refuses the push ('names the agent escalation-check, which has no file'); red alike in the logs of 2026-12-25T00:26Z, 16:37Z, 16:42Z and 2026-12-26 under /diagram/.git/l7r-hooks-failed/

## S1814 (bug)

a feature withdrawn on the GM's word with no task ever filed closes with nothing owed but their words in its request.md: 459's closing was held on 2026-12-26T02:28Z for a report of where its time went, though no work was ever done under it, and file-staged's line opens by naming a spec-cycle's FAITHFUL before the one thing owed, so the session sent it to a review it did not need and the GM asked whether that was 'just the original procedure and we are applying it without thinking about whether it made sense here'. The line names only what is owed, with its one command

## S2028 (bug)

rust/gate/crates/process_checks/src/checks/decision_quiz/trace.rs, ids(): only the form 'NNN Tn' is read as a task id, so a standalone task (S1783) or the form F516.T15 named by a commit subject or a citing file never reaches the quiz question-writer's list: the commits of the files citing GUARD_MESSAGE_TERSE name 30 standalone tasks, BUILDER_CONTEXT_CAP 20, POOL_TREES_KEPT_BUSY 55, none listed (git log --format=%s, 2026-12-26); seen in S1193

## S1766 (bug)

the plan review's bundle finds a standalone task's decision cited by another's section: rust/gate/crates/plan/src/plan/bundle/cited.rs (cited_text, dir_of) and cited/forms.rs (carried) take the first three letters of the directory's name as the feature's number, 'sta' for the standalone tasks' home, so S1752's reviewer (2026-12-25) was told of S1711's D12b 'NOT FOUND - `sta` names no feature or task', though its text stands in S1711's own file

## S1482 (bug)

a notice said once is lost where another guard refuses the call that carries it: rust/guard/shared/hooks/src/protocol.rs answers a refusal alone, but wake_calls_hooks.rs has already noted the GM's mid-turn message as told (l7r_base::once::repeat), so no later call tells it, against GM_MESSAGE_ACKNOWLEDGED.mid_turn_message_told - 15 messages of 2026-12-12 to 2026-12-25 lost so; the once-a-wake notice there has the same fault; note them as said only where the call passes (Answer::OnPass), and look at the other guards that say a notice once

## S2216 (bug)

promotion's second tree is given no compiler cache and starts 4% under the size at which it is emptied and built whole again: compile-min-a-change 1.5 at the look of 2026-12-28T01:47Z (needs about 0.7, limit 1.4), 0.9 without that one build. After 525 T05 (28baf82e9e) the runner built .worktrees/check-develop for 41 crates from 00:32:10Z to 00:40:05Z (develop-built, 8.08 min; 423 s of builds, 7 of the look's 17.9 min), none of its crates served, though check-4357 had just built the same commit. holder in rust/gate/crates/rustc/src/rustc/shared.rs gives the cache to a task's tree or to t.check(), and check-develop is reserved and not check(). The build left 6,027,504 KiB; past FULL_KIB, 6,291,456 (a GUESS, rust/gate/crates/lane_tier/src/snapshot/asked.rs), the next runner start empties it and builds it all again, and the runner started 25 to 99 times a day from 2026-12-20 to 12-27. No second build has been seen yet; that it will pass the size is likely, not shown. To weigh: the second tree reads the cache as a task's tree does, and the size is set from what the tree holds once built

## S1442 (bug)

a task's line that names only a bare folder of crates (rust/gate, rust/guard) as where a search ran is held behind any tree that works under it: on 2026-12-24 498 T22, 499 T65 and 491 T54, the first a priority of the GM's, stood 78 minutes behind 526 T59's tree for the words 'git grep over rust/gate', and make builder-next printed that rewording the line frees it, which nobody read. A folder that holds crates and is no crate is read as evidence, not as a file to edit; one test for each of the two folders

