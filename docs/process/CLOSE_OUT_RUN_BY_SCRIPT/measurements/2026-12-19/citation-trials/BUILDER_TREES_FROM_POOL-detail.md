# Conversion trial 4 figures: feature 490 T81, ident BUILDER_TREES_FROM_POOL (UTC, 2026-12-19)

Same method as trial3-figures.md. Agents only, main-session tokens left out. Tokens by `make spent TRANSCRIPT=<file>` run from
/diagram/.worktrees/coordinator (calls = model turns; in = fresh, cached = cache read, out = output). Minutes of a step = sum of
(last record - first record) of its agents' transcripts (the workflow runs one agent at a time, so this is its wall; 0.17 min of
gaps between agents is in no step). Per-agent rows: /home/agent/.claude/jobs/dee7e504/tmp/t4rows.json.
S = /home/agent/.claude/projects/-diagram/dee7e504-e8dc-424a-812b-0370fcfbf1fd/subagents/workflows/wf_9e6eda47-211.

## 1. Table (stall kept out)

| | wall min | agent turns | in | cached | out | total tokens |
|---|---|---|---|---|---|---|
| Builder (855b62ce, brief 00:56:50 to done 01:28:04) | 31.2 | 30 | 289,755 | 6,438,975 | 42,032 | 6,770,762 |
| Close-out (wf_9e6eda47-211, all 40 agents; 01:29:15 to 02:10:36 + 03:20:11 to 03:28:35) | 49.6 | 153 | 905,432 | 4,496,874 | 98,188 | 5,500,494 |
| **Total working** | **80.8** | **183** | 1,195,187 | 10,935,849 | 140,220 | **12,271,256** |

Not in the working minutes, stated apart:
- Stall 02:10:36 to 03:20:10 = 69.6 min (promotion held by an unrelated repair; the T88 file step ended 02:10:35.9, its brief step began 03:20:11.2).
- Hand-off gap builder done 01:28:04 to first close-out agent 01:29:15 = 1.2 min (session work).
- Elapsed 00:56:50 to 03:28:35 (last agent record 03:28:35.3) = 151.8 min = 31.2 + 1.2 + 49.7 (windows 41.3 + 8.4) + 69.6. Working share 53%.
  (Working minutes 80.8 = 31.2 + 49.6 agent-busy; with the 0.17 min of gaps between close-out agents, 81.0.)
- Main-session tokens: left out. Not measured: its turn count (the close-out's "1" is not checked).
- No plan review ran anywhere in trial 4: the builder reports for T84 and T88 say "none owed", T81's "none - the procedure replaces it". No spec-fidelity agent among the 40.
- Builder transcript: first record 00:57:01.1, last 01:28:25.2 = 31.4 min; the pool log has `take`/`brief` 00:56:50Z and `done` 01:28:04Z. 31.2 uses brief to done.
- Trial 3 beside it (its file): builder 9.6 min / 15 turns / 2,106,252; close-out 106.1 min / 128 / 8,547,921 (of which T70+T73 fix rounds 91.8 min, 7,090,838 tokens).

## 2. Builder's 31.2 minutes: checks and build-slot waits (its transcript; tool_use to tool_result times, plus /tmp/claude-1000/490-t81-*.log)

| Window | min | what |
|---|---|---|
| 00:57:01-01:04:03 | 7.0 | reading, writing the directory, one early `make process-refs/quick` call 01:01:18-01:04:03 (2.75 min; not a final check) |
| **01:04:16-01:25:20** | **21.1** | one foreground call (`make quick` then `make builder-checks CRATE="rust/guard rust/guard/shared rust/gate/crates/task rust/gate/crates/land"` then guard-messages) hit the 10 min tool timeout 01:14:17; then three `tail --pid` waits (172 + 171 + 171 s, 01:14:25-01:23:09) and a re-run that followed the same check to green 01:24:19-01:25:20. Every other call the builder tried in this window queued behind it (the source-notes write 01:04:31 returned 01:14:20). |
| **01:25:32-01:27:20** | **1.8** | final checks: `make quick` + `make guard-messages SUITE=builder-pool-hooks` + process-refs, in parallel, all green |
| 01:27:23-01:28:09 | 0.7 | commit message and hand-in (`make builder-done`, one refusal, then verified and committed) |
| remainder | 0.6 | report write 01:28:22-25 and model turns |

Answer: waiting on the builder-checks run (which includes its compile, test and slot waits) = 21.1 min; final checks = 1.8 min; together 22.9 min of 31.2 (73%); 23.6 (76%) with the hand-in's own verification.
Build-slot or compiler-token waiting inside the 21.1: /tmp/claude-1000/490-t81-bc.log prints "waiting on a compiler token" at 60 s, 120 s, 60 s, 120 s, 60 s
(episodes of at least 120 + 120 + 60 s) and one "waiting on a build slot, 60 s" = AT LEAST 6 min; the log prints only at 60 s steps and has no times, so the split of the other
~15 min between waiting, compiling and testing is NOT FOUND. (bc2.log, the re-run that followed the first check, adds no new wait line.)
t2-tools2.py categories (union per category, they overlap): builder-checks start 11.0 min, `tail --pid` waits 9.6, process-* 9.8 (mostly the queued source-notes call, so read it as overlap), make quick 4.5, all tool time 26.8 of 31.4 (85%).
The builder's own report says builder-checks was "about 10 min wall": the 10 min is the tool timeout; the check ran 01:04-ish to 01:25:19 (log mtimes), about 21 min including the quick before it.

## 3. Close-out split by step (agent-busy min, turns, tokens)

| Step | agents | min | turns | in | cached | out | total |
|---|---|---|---|---|---|---|---|
| Format runs with fix rounds (take, 3 x bundle/format/verdict, apply1, apply2) | 12 | 7.9 | 31 | 180,775 | 293,137 | 22,474 | 496,386 |
| Facts reader (facts1 reader 5.4 min, its verdict, apply1 facts) | 3 | 8.4 | 16 | 182,442 | 809,321 | 16,362 | 1,008,125 |
| Drift runs (triage1, drift1, drift2 with bundles and records) | 8 | 2.6 | 21 | 158,541 | 261,013 | 15,129 | 434,683 |
| Drift ruling (arbiter ask, round-arbiter, ruling) | 3 | 1.4 | 9 | 49,554 | 147,495 | 4,056 | 201,105 |
| Drift fix round T84 (file+brief runner 4.4, builder 12.4, take 0.4) | 3 | 17.3 | 24 | 126,309 | 1,381,460 | 14,493 | 1,522,262 |
| Drift fix round T88 (file runner refused brief, brief after stall, builder 4.0, take) | 4 | 5.0 | 21 | 121,288 | 992,933 | 11,351 | 1,125,572 |
| Filings (task-add T83, T86, T87; final refs file-staged) | 4 | 4.9 | 9 | 28,212 | 60,275 | 2,260 | 90,747 |
| Record (record, ledger, figures) | 3 | 2.3 | 22 | 58,311 | 551,240 | 12,063 | 621,614 |
| **Total** | **40** | **49.6** | **153** | 905,432 | 4,496,874 | 98,188 | **5,500,494** |

By step in time: format1 01:29:15, facts 01:32:09-01:41:23 interleaved with format2/apply, format3 01:45, drift1 01:45:48-01:50:36, T84 01:50:37-02:07:53, drift2 02:07:53-02:10:01, T88 file 02:10:01-02:10:35, [stall], T88 brief+builder+take 03:20:11-03:24:35, ruling 03:24:35-03:26, record/ledger/figures 03:25:54-03:28:15, filing 03:28:15-03:28:35.
T84 + T88 together: 7 agents, 22.2 min, 45 turns, 2,647,834 tokens (48.1% of the close-out; builders alone 12.4 + 4.0 min, 31 turns, 2,497,186). Close-out without them: 33 agents, 27.4 min, 108 turns, 2,852,660.
The two fix-round builders are agent type `builder`, whose first message opens "BUILDER-BRIEF 490 T84/T88", not "CLOSE-OUT". Verdicts (from /diagram/.git/l7r-close-out/): format1 9 findings, format2 1, format3 0, facts1 4, drift1 14 IN-STEP + 2 DRIFTED, drift2 12 + 3 DRIFTED + 1 CANNOT-TELL; arbiter "accept".
Classification choice: the T83/T86/T87 task-add runners are put under Filings, the T84/T88 file and brief runners under their fix rounds, the arbiter's three agents apart from the drift runs (add 1.4 min, 9 turns, 201,105 to drift runs for 4.0 min, 30, 635,788 in one line).
By agent type (all 40): close-out-runner 28 / 78 turns / 1,215,982; builder 2 / 31 / 2,497,186; fix-reader 1 / 9 / 874,568; verdict-apply 3 / 17 / 343,411; process-drift 2 / 7 / 283,176; round-arbiter 1 / 5 / 161,856; process-format 3 / 6 / 124,315.

## 4. What is wrong in the close-out's own figures (BUILDER_TREES_FROM_POOL.md)

1. "37 transcripts" and "total 37 / 116 calls / 2,793,247": the workflow ran 40 agents. Missing: the T84 builder (abca76b9, 17 turns, 1,443,809), the T88 builder (abb91cf6, 14 turns, 1,053,377)
   and the filing runner (ac2a71e4, 2 turns, 18,650) that started after the figures step = 33 turns, 2,515,836 tokens. No plan review exists to add. Right: 40 agents, 153 turns, 5,500,494 (905,432 / 4,496,874 / 98,188).
2. The runner row includes the figures step "measured before it finished: 13 calls, 381,022". Finished it is 17 calls, 572,433 (+4 turns, +191,411). The table's own sum reproduces exactly as 37-agent total
   2,984,658 less that 191,411 = 2,793,247. Runner row right: 28 dispatches, 78 turns, 1,215,982 (doc: 27, 72, 1,005,921; its 26-dispatch figure 624,899 is a pre-finish number too).
3. "Builder plus close-out dispatches = 9,564,009": right = 6,770,762 + 5,500,494 = 12,271,256 (2.7M, 28% more).
4. Wall: "to 03:27:45 = 150.9 min", "last close-out agent 03:27Z": the last agent (filing) ends 03:28:35.3, so 151.8 min. It gives no working figure: working 80.8 min (31.2 + 49.6); stall 69.6 (the doc's 69.6 is right: 02:10:36 to 03:20:11); builder-to-workflow gap 1.2 min.
5. "Filed: 490 T82": eight tasks were filed in the run: T82 (builder), T83 (drift1 runner, the guard's ADD message), T84 (the fix round), T85 (T84 builder; withdrawn, built by T86, 72ae6cd664), T86 (drift2 runner; built, 33857db58a),
   T87 (drift2 runner; withdrawn as built, ed2e47eb95), T88 (the naming round) and T89 (T88 builder, the guard passes `git worktree remove b1`).
6. The doc says "one round, no fix round" of the builder only and "closed on the second drift run with no further round". It does not say two drift fix rounds ran (T84 after drift1: cd9d5727f4; T88 after drift2: d6c79a954c) and that they are 48% of the close-out's tokens and 45% of its minutes (22.2 of 49.6); the stall also sits in the T88 round. (The doc's other figures check: builder 30 calls / 6,770,762 and its in/cached/out; format findings 9, 1, 0; facts1 4; drift1 14/2; drift2 12/3/1.)
7. Not checked: "Main-session turns: 1".

## Could not measure
- Compile and test minutes inside the builder's 21.1-min builder-checks run apart from waits (logs carry no timestamps; only the 6-min lower bound from counter lines).
- The main session's turns and tokens (left out as told).
