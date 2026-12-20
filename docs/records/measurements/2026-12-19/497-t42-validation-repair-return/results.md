# How a validation repair should come back to staging and develop (497 T42, 2026-12-19)

Load this file when: you are deciding or changing how main's repairs reach `staging` and `develop` (RN-219), or re-measuring it.

**Recommendation, for the GM's answer:** merge the batch's own branch into `staging` as soon as its fix is committed, by the builder
who wrote the fix, while the batch is checked again. Keep today's taking of main after the landing as the backstop. Nothing in the flow
changes before their answer. Filed and held: 497 T48.

Run: `python3 -I replay.py <tree> <scratch dir> 2026-12-20T03:30:00Z > replay.out`, from this directory's script. It reads the lane's log, its
repairs, the usage log and git; the replay's objects go to the scratch directory. `stopped.jsonl` holds every field of each stopped taking.

## 1. What was measured

Population: all 429 takings of main into `staging` in the lane's log, 2026-11-29T01:38Z to 12-20T01:30Z, none sampled.

| | all | since 12-13 | since 12-17 |
|---|---|---|---|
| takings | 429 | 96 | 31 |
| stopped on a conflict | 60 (14.0%) | 21 (21.9%) | 8 (25.8%) |
| stopped, where main held a batch's fix-up | 48 of 247 | 15 of 73 | 6 of 22 |
| minutes until `staging` held main, stopped: median, longest, sum | 9.6, 114.4, 1,102 | 18.4, 114.4, 598 | 39.7, 114.4, 415 |
| minutes until the next batch formed, stopped: median | 13.9 | 33.1 | 32.1 |
| the same after a clean taking: median | 5.5 | 4.5 | 4.7 |
| changes in that next batch, stopped: median | 8 | 15 | 15.5 |
| repair agent's minutes: median, sum | 13.6, 553 (25 read) | 16.1, 473 (18 read) | 33.0, 362 (8 read) |
| repair tokens, millions: median, sum | 2.1, 56 | 2.5, 48 | 2.8, 24 |

- The 60 are 53 different conflicts: seven were met twice, on two tips of main minutes apart.
- RN-219's "8 of the last 30" holds. r653 kept main out of `staging` for 94.3 minutes; the next batch, of 17 changes, formed after 113.2.
- Minutes and tokens are from the usage log, which holds 25 of the 60 repairs (transcripts are kept 10 days). The minutes include waits for a
  build slot; tokens are mostly cache reads (output: median 14.9 thousand).
- The next batch's wait has other causes too, so compare it with the clean row and do not read it as the conflict's cost. Twice (r597, r635)
  the next batch formed 3.7 and 6.6 minutes after the stop, long before `staging` held main: a conflict does not always stop validation.
- 25 more `integrate` repairs filed against main had no stopped merge: a check was red after it, or the record says nothing. Not studied.

**What conflicted.** By path: Rust alone 32, records, documents or configuration alone 16, both 12. By what wrote main's side of it, read by hand
from each fix-up's diff (one reader, not checked by a second):

| main's side | stops |
|---|---|
| a lint rewrite | 19 |
| a comment, record, configuration or removal | 10 |
| a test added for coverage | 9 |
| not the fix-up's: a tick, an ejection or a change made on main | 22 |

So 28 of 60 come from lint and coverage, which builders do not run by decision; since 12-17 lint is 5 of 8.

## 2. The four orders, replayed

The 48 stopped takings that held a fix-up were merged again with `git merge-tree`. As a control, git stopped on the same paths in 48 of 48.

| order | what it would have done with the 48 |
|---|---|
| A. today: main merged after the landing | 48 stop |
| B. the batch's branch merged into `staging` at the fix | 10 leave no conflict, 31 are resolved during the recheck, 7 stop again on an ejection or tick main gained later |
| C. the fix put on `staging` first | 10 spared, 28 stop as the fix is put there, 7 go on cleanly and main still stops later, 3 not replayed |
| D. no second long-lived branch | not replayable; see below |

- **B's gain.** Had each repair started at the fix and taken as long as it did, `staging` would have lacked main for 279 minutes in place of 1,021 over
  the 48, and since 12-17 for 166 in place of 385. The recheck gives a median of 14.4 minutes of cover (18.6 since 12-17). B does not spare the
  resolving: 31 conflicts remain, met by the builder who knows the fix. What that knowledge saves was not measured.
- **B's limits.** The 12 stops with no fix-up and the 7 above stay, 19 of 60. r653 would still have stood 77.5 minutes: most of it was build-slot waiting,
  which 497 T31 answers. Where B "leaves no conflict", a hand-in that arrives later may meet the fix in its own tree instead. Fix-ups
  whose taking was clean were not replayed at the fix.
- **C.** The session held that a copied fix never clears the conflict. In 10 of the 17 cases that could be replayed it did, and in 7 it did not.
- **D.** 235 of 656 batches (36%; 27 of 59 since 12-17) needed a fix after the full gate. With one branch those reds stand on the branch every
  builder starts from, or the gate moves ahead of every promotion. Its cost was not measured.

**Where the batch fails again.** After the fix was committed, 52 of 235 batches had another red run and 18 an ejection; all 235 landed, and the log
shows no second fix commit.

| order | what a second failure costs |
|---|---|
| A | nothing more: `staging` has not seen the fix |
| B | `staging` holds a fix from a batch not yet landed, though `staging`'s own checks run before `develop` moves. A second fix needs a second merge, and an ejection reaches `staging` by the taking of main, as today |
| C | the same, and each later fix is written twice |
| D | `develop` is red, or closed, until it is mended |

## 3. What others do

Read 2026-12-19. None of them publishes conflict figures to set beside these.

- **OpenAI** keeps one branch. [Harness engineering](https://openai.com/index/harness-engineering/): "The repository operates with minimal blocking merge gates.
  Pull requests are short-lived." and "corrections are cheap, and waiting is expensive. This would be irresponsible in a low-throughput
  environment." Its landing skill, in [Latent Space's written account](https://latent.space/reading/podcast-193478192-part-1/) (second hand): "Merge upstream changes as needed to
  resolve conflicts, then wait for checks again." The change's own agent resolves, before landing.
- **Gas Town** has one main and a batching queue. [Its README](https://github.com/gastownhall/gastown): "If red: bisects to isolate the failing MR, merges the good ones", and
  "Failed MRs are isolated and either fixed inline or re-dispatched." [The merging agent's prompt](https://github.com/gastownhall/gastown/blob/main/internal/templates/roles/refinery.md.tmpl): "After every merge, the target
  branch moves. Next branch MUST rebase on that new baseline." Its author has since said it "effectively burned down"
  ([quoted by Simon Willison](https://simonwillison.net/2026/aug/4/steve-yegge)), and for another project dropped the queue: "Just slam all the commits onto main"
  ([quoted by Julien Danjou](https://julien.danjou.info/blog/steve-yegge-deleted-the-wrong-thing), who sells merge queues). His own essay was not read.
- **Merge queues** put a failing change out, not mend it inside. [GitHub](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/configuring-pull-request-merges/managing-a-merge-queue): on failed checks or conflicts
  "the pull request will be removed from the queue".
- **Fixing upstream first** is the advice for release branches. [Trunk-based development](https://trunkbaseddevelopment.com/branch-for-release/): "You should not fix bugs on the release
  branch in the expectation of cherry-picking them back to the trunk. Why? Well in case you forget". GitLab calls it "upstream first"
  ([a mirror of its older documentation](https://gitlab-doc-test.readthedocs.io/zh-cn/latest/topics/gitlab_flow/)). The reason given is forgetting, which our lane's taking of main already rules out.
- **Two long-lived branches** is git-flow. [Its author](https://nvie.com/posts/a-successful-git-branching-model/): the release branch's changes "need to be merged back into develop", and "This step may
  well lead to a merge conflict". He now advises "a much simpler workflow" for teams delivering continuously.

What they share: one long-lived branch, and a conflict resolved by the change's own author before landing. B brings the second to our flow;
D is the first, a larger change that these figures do not settle.

## 4. Why B

- It leaves 19 stops after a landing where today leaves 60, and needs no new branch or gate. C leaves more work: 28 of 48 stop anyway.
- Its price is one more merge for each fix-up (235 in three weeks), and `staging` sometimes holding a fix its batch then changes.
- To judge it after two weeks: the share of takings stopped, 21.9% since 12-13, and the median minutes `staging` lacks main after a stop, 18.4.
- Lint is the largest single source. Linting before the hand-in would remove it at its root, but the two tiers of checking leave lint out of a builder's
  tree (464 T153), and it was not priced here.
