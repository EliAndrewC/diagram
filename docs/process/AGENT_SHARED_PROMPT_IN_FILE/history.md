## Where the text a check's dispatches share is kept: in each bundle, or in the agent file (2026-10-17, 383 T40, T41)

- **Weighed**: each bundle or prompt carrying the standing text, as the modal checks' and the two triage jobs' did, against
  that text in the agent file (383 `request.md`, "Amendment 6", the GM's words; plan D35, D36).
- **Rejected**: the text in the bundle: the modal guidelines, 15-17k characters, stood in at least 80% of the three modal checks'
  bundles, about 1.3% of subagent spend (383 research R13).
- **Taken**: the agent file (`shared_text_in_agent_file`): the guidelines written into the three modal agents' files by `make
  agent-sync`, held in step with their source, and the claims and modal triage made defined agents. The
  test that failed two bundles of a check sharing 2,000 characters or more (383 T40, plan D38) went with the Python unit tests (449 T78);
  no source weighs that, and nothing took its place.
- **Reopens**: a launch whose first message has a cache breakpoint inside it, so that a prompt's shared start is read back.
- **Measurements**: 383 research R13, 1,312 subagent runs from 2026-10-10 to 2026-10-17; `measurements.jsonl` line 1; 383
  research R17, the sweep of launch families.

## What a repeat is, and what it is compared with (2026-10-17, 383 T39)

- **Weighed**: which earlier prompts a new one is held against, whether its longest shared run alone is judged, and how long a
  run counts (383 plan D37).
- **Rejected**: the longest run alone: a prompt of a shared block, unique text and a second shared block passed on the first
  (plan D37, from its review's round 3).
- **Taken**: every run of identical lines judged (`repeated_block_refused`), at 2,000 characters where the GM's own case was
  10 KB; held against prompts of one type and model, the last 30 that passed, cut at 64 KB (`prompts_compared`); the escape
  with a reason, every firing logged (`escape_with_reason`).
- **Reopens**: a repeated block passed on `AGENT_PREFIX_OK` in more than 20 of the last 200 landed tasks (10%, a GUESS; a
  bound, each escape taken as a task of its own), as `measurements/results/<run>/commands.sh` counts it.
- **Measurements**:
  - `measurements/results/2026-12-22T22-07-03Z/`: the guard's firings on a repeated block over the last 200 landed tasks: 2 refused,
    2 passed on the escape (1%), so the bar stands.
  - 383 research R20, which launches the `Agent` hook sees.

## A shared block placed first: passed, or refused as any other (2026-10-17, 383 T46)

- **Weighed**: the guard's first form, which passed a block that opened the prompt and gave "put it first" as a fix, against
  refusing the block at any position (383 research R16; plan D41).
- **Rejected**: placed first passes: nine general-purpose launches with one 5.4k-character rubric first in the prompt each read
  only the tools and system prefix, 17,178 tokens, and wrote about 41,700 fresh (383 research R16). The first form had
  generalized from one case, a prompt sent three times unchanged.
- **Taken**: refused wherever it sits, the agent file the one fix named (`repeated_block_refused`), and that one case kept as an
  exception, the prompt identical as a whole (`identical_prompt_passes`): 12,410 tokens read back, none written (383 research R14).
- **Reopens**: a capture of the request showing a prompt's shared start read from the cache by a later launch.
- **Measurements**: 383 research R14 and R16.

## Two rows of one guard file, and where the code falls short (2026-12-22, 502 T58)

- **Weighed**: this decision's old text held its own rule and the hand-launched wave's in one table row, as
  `AGENT_WAVE_THROUGH_WORKFLOW`'s did; and the code refuses some prompts the old text passes.
- **Rejected**: the wave rule kept in both decisions, so that a change to it would be owed twice; and the card written down to
  what the code does, since no ruling narrowed `identical_prompt_passes`.
- **Taken**: the wave rule and its escape left to `docs/process/AGENT_WAVE_THROUGH_WORKFLOW/`; the identical prompt kept as it was
  decided, the code's two shortfalls filed as 502 T60.
- **Reopens**: a ruling that an identical prompt is to be refused.

## Where the code and the text disagreed at the close-out (502 T58, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. What the code
  does is in `why.md`, at `repeated_block_refused`, `prompts_compared`, `identical_prompt_passes` and `escape_with_reason`.
- **Taken**: the text stands, decided before the conversion ("a run of 2,000+ characters is refused wherever it sits"; "the last
  30 that passed"; "a prompt identical as a whole passes"; "`AGENT_PREFIX_OK: <reason>` in the prompt, recorded"), and the code
  is to follow, filed as 502 T60.
- **Rejected**: the text brought to the code: it would accept a headless session's fourth launch repeating a block with no
  escape, and a repeat passed on a token with no reason.
- **Reopens**: a headless session's fourth launch in a burst whose repeated block the cache read back, not wrote fresh; an
  escape whose reason stood on the line below its token, refused though it explained the repeat; an identical prompt resent
  beside a sibling sharing its block, yet written to the cache fresh.

## The code's shortfalls left as they are (2026-12-23, 502 T60)

- **Weighed**: the faults the two entries above filed mended, or left.
- **Rejected**: mending them: none was ever seen to happen, and a store of whole prompts' hashes outweighs the fault.
- **Taken**: left, on the GM's word (502 T60's line), and the text stands as decided.
- **Reopens**: one of them seen to happen.

## The user's CLAUDE.md in a builder's launch: carried, or left out (2026-12-04, 470 T109, T115 and T122)

- **Weighed**: the user's CLAUDE.md in the system prompt of every headless launch of the lane, as T109 first built it, or left out of a
  builder's.
- **Rejected**: carried in a builder's too: its 5,638 bytes still reached the builder, and the 2,250 tokens of a first call that leaving it out
  saves, 30,551 to 28,301, were not saved (T115's line).
- **Taken**: `unchanging_first`: left out of a builder's launch, whose agent is a defined one (T103), and kept in a tier review's; no source
  says why the review keeps it.
- **Reopens**: a builder's fault that a rule held in the user's CLAUDE.md alone would have stopped.

## What a launch's text puts first (2026-12-04, 503 T43)

- **Weighed**: text that never changes set wherever it was written, against all of it in the system prompt with what changes at the very end.
- **Taken**: `shared_text_in_agent_file`, for every launch and not the checks' alone. The GM ruled it:
  `specs/503-top-level-tidy/rulings-2026-12-04.md`; `docs/process/process-decisions/part-8.md` holds what was built on it.
- **Reopens**: a launch found to write again text that an earlier one had left in the cache.

## What never changes goes first: a rule of its own (2026-12-25, 528 T65)

- **Weighed**: the GM's ruling of 2026-12-04 (RN-071; `specs/503-top-level-tidy/rulings-2026-12-04.md`) left under
  `shared_text_in_agent_file`, as 503 T43 placed it, against a rule of its own (finding 11.28 of
  `specs/528-undocumented-process-decisions/findings/DISK_SWEPT_BY_AGE.jsonl`, which 528 T65 carried out).
- **Taken**: `unchanging_first`: it reaches the lane's headless launches, whose flags (470 T109) no agent file holds.
  Answers RN-111 with `unchanging_first`.
- **Rejected**: `shared_text_in_agent_file` for both: it says where an agent type's own text stands, and nothing of the user's
  CLAUDE.md, the skills list or the connectors.
- **Rejected**: launching from one fixed directory, ordering the brief's lines, and Claude Code's flag that moves its own changing
  sections: the first two read no more from the cache, and the third read less, 12,672 tokens against 12,967 (470 T105).
- **Reopens**: a version of Claude Code whose launches share a cache point after the system prompt.
- **Measurements**: 470 T105, `docs/process/AGENT_SHARED_PROMPT_IN_FILE/measurements/2026-12-04/470-t105-prompt-cache-order/results.md`.

## The escape's reason read on its own line (2026-12-26, S1985)

- **Weighed**: the pattern of `AGENT_PREFIX_OK` left as it is, as the withdrawal of 502 T60 had it, against the shared reader.
- **Taken**: the shared reader, for the reasons in `docs/process/GUARD_ESCAPE_STATES_REASON/history.md` under S1985. The other faults of
  502 T60 stay as they were left.
- **Rejected**: the pattern left: it passes a token whose reason cannot be recorded.
- **Reopens**: a prompt whose true reason stood on the line below its token, refused, once.

## The copies written by the promotion (2026-12-26, S1777)

- **Weighed**: a further attempt after 496 T35, S1747 and S1577, not enough because nothing enforced the rule: each put the writing or its
  check in a builder's step, and was withdrawn or taken out before it landed. Who writes an agent file's copy of a page again where a builder
  edits the page alone: the builder's checks (S1577's patch), the hand-in (S1747's), or the promotion runner. Four batches went red on it (check-1978, 3227, 3926, 4034), 50.3 minutes (S1747, of
  `lane.jsonl`).
- **Taken**: `copy_written_at_promotion`: one place that every road to `staging` passes, a filing and a revert among them.
- **Rejected**: a step of the builder's or a question at the hand-in: the GM took such checks out of the builders (496 T35).
- **Rejected**: the runner's build writing whatever it renders: a build older than the rule would write the copy by the rule it replaced. It
  writes only where `develop`'s own copies are in step by it and `staging` does not change the rule's file.
- **Rejected**: a copy written whatever its size: `modal-research.md` stood 51 bytes under the bar on 2026-12-27, and the runner's commit meets
  the bar first at validation, where the red is no hand-in's. The runner asks md-size of its commit and leaves the tip where it is refused.
- **Rejected**: carrying a prefix cut short of the runner's commit over to it: its red is asked at `staging`'s tip already, and passes there.
- **Reopens**: a snapshot red on a stale copy whose rule `staging` had not changed.

## How long a headless launch keeps its cache, and the agents a builder is listed (2026-12-28, S2556)

- **Weighed**: a first attempt at both: an hour's cache for every headless agent and every agent listed to a builder, as they were, against
  each cut to what the agent uses.
- **Taken**: `cache_kept_as_needed` and `builder_listed_its_agents`.
- **Rejected**: 5 minutes for builders too: it saved 0.7 M on one day, and would have lost 645 M over the 22 days before.
- **Rejected**: an allow list in the builder's agent file (`tools`): it would have to name every other tool as well.
- **Rejected**: a shorter list for the session's desk, 90 runs a day: what it starts is not settled, as it does whatever is asked of it.
- **Reopens**: a kind of agent whose gaps cost it more than the cheaper writes save, or a builder refused an agent its work needed.
- **Measurements**: `docs/process/AGENT_SHARED_PROMPT_IN_FILE/measurements/2026-12-28/s2556-headless-launch/results.md`.

## The headless launches outside the lane (2026-12-28, S1635)

- **Weighed**: each of the four found, given the lane's flags or left. Answers RN-071 with `unchanging_first`.
- **Taken**: a page session (`rust/gate/crates/pages/src/runner.rs`) had the lane's flags but for the user's CLAUDE.md, which it now has in its
  system prompt: 19% off its first request.
- **Rejected**: the user's file left out of a page session, as it is of a builder's: no one has shown that its rules are not used there.
- **Rejected**: the flags for the two one-shot readers (`bug_origins/read.rs`, `escalation_hooks/lapse.rs`): their unchanging text is already
  the whole system prompt, and a read wrote the same tokens with the flag that drops the skills.
- **Rejected**: the flags for a model trial's run (`model_trial/runs.rs`): it stands for the launch it replays and is compared with earlier runs.
- **Reopens**: a further headless launch outside the lane.
- **Measurements**: `docs/process/AGENT_SHARED_PROMPT_IN_FILE/measurements/2026-12-28/s1635-other-launches/results.md`.

## Builders at 5 minutes (2026-12-28, the GM's question)

- **Weighed**: an hour, kept for them by S2556 the same day, against 5 minutes. The GM: "a builder is presumably doing things pretty continuously until
  it stops work forever, right? So shouldn't it use the cheaper 5-minute cache?"
- **Taken**: 5 minutes. 156 of the 168 builders since 15:00Z had no gap over 4.5 minutes, and their cache would have cost 20% less.
- **Rejected**: an hour for its safety: it paid from 12-04 to 12-26 and in the slow hours of 12-28, when compiles took long, and not since.
- **Reopens**: builders with a gap over 4.5 minutes past one in four (it was one in three in the slow hours), as after a rise in their count.
- **Measurements**: `docs/process/AGENT_SHARED_PROMPT_IN_FILE/measurements/2026-12-28/builders-cache-life/results.md`.

## S2556's launches that still kept an hour (2026-12-28, S2705)

- **Weighed**: a further attempt after S2556, not enough because a plain bug: its look read 9,575 k tokens still written for an hour, as the
  watchdog, which starts the desk's helpers and the readers, ran on its old build for 3.2 hours (5,210 k); the figure also counted trials
  and scripts, no launches of the lane's (4,365 k). After the watchdog's next start, 0 k.
- **Taken**: `cache_kept_as_needed`, unchanged; the watchdog takes a new build by itself (`COORDINATOR_KEPT_AWAKE.watchdog_guarded`), and
  `launches.py` names the rows that are not the lane's.
- **Rejected**: 5 minutes for a trial too: it stands for the launch it replays (S1635).
- **Reopens**: an hour's write by an agent of the lane's but a tier-cycle, started over 40 minutes after a landing that changed its launch.

## The first of several launches goes alone (2026-12-28, S2676)

- **Weighed**: a first attempt at launches made at once, on the GM's word of 2026-12-28 ("you start one and then wait five seconds and then start
  the others so that the cache will be populated"): built only if such launches are ever cold. They are: 46 of the 48 seen were trials.
- **Taken**: `first_of_a_wave_alone`, held by `model-trial`, and question 7 of `docs/process/question-lists/token-efficiency.md` for every other launch.
  A trial by a script of its own, 33 of the 48, is no Token-efficiency task, so question 5 of `reviews.md` there and `.settings/sheets/model-and-effort.md` say it too.
- **Rejected**: a fixed five seconds: first answers took 1 to 21 seconds, and the first one shows in its transcript.
- **Rejected**: a wait in the lane's runner: of 95 builders in the window the task names none was cold.
- **Rejected**: a guard that refuses such a script: one script in one day is all that was seen.
- **Rejected**: a longer cache for spec-fidelity, rule-check and escalation-check, whose cold starts are a life run out or a changed agent file
  and never a wave: `cache_kept_as_needed` priced that life, and this work measured nothing against it.
- **Rejected**: the cold starts as a page of `make`: it reads whole transcripts, so it stays a script run at the looks.
- **Reopens**: a cold wave of a kind the lane's runner starts, or a workflow whose units each write their opening.
- **Measurements**: `docs/process/AGENT_SHARED_PROMPT_IN_FILE/measurements/2026-12-28/s2676-cold-starts/results.md`.

## A runner-started builder's wait ends before its cache does (2026-12-28, S2771)

- **Weighed**: a first attempt at a builder's waits past five minutes, which the five-minute cache of `cache_kept_as_needed` made costly: 2.63 M
  tokens written again in 14 turns (S2770). One call given up to 590 s, or several waits sent in one message.
- **Taken**: `builder-confine` gives a waiting call what its message has left of 240 s; a run that outlives its call is cut to that, and a run of
  the builder's own, which a cut would lose, is refused where it says it waits past it. `common.md` says one wait a message.
- **Rejected**: refusing every such call, as the task proposed: a kept run loses nothing by a cut, and a refusal costs the turn the rule saves.
- **Rejected**: refusing any second waiting call of a message: after a quick first one the second fits.
- **Rejected**: an hour's cache for builders: 35.4 M against 25.4 M (S2770).
- **Reopens**: a run lost to a cut, or waits past five minutes by 3 builders in 100.
- **Measurements**: `docs/process/AGENT_SHARED_PROMPT_IN_FILE/measurements/2026-12-29/s2771-waits/results.md`.

