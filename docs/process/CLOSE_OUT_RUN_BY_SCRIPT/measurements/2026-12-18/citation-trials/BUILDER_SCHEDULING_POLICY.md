# Conversion trial 2: BUILDER_SCHEDULING_POLICY (490 T02), 2026-12-18

The builder's report: `/diagram/.git/l7r-reports/490-T02.md`. Disagreements with the code filed as 490 T66.

## Conversion trial 2 figures: feature 490 T02, ident BUILDER_SCHEDULING_POLICY (UTC, 2026-12-18)

Read-only measurement, same method as trial1-figures.md. Tokens: `make spent TRANSCRIPT=<file>` from /diagram/.worktrees/coordinator
(assistant records folded by message id; calls = model turns = API calls). in = fresh (input + cache creation), cached = cache read,
out = output, total = the four summed. Session subagents dir S = /home/agent/.claude/projects/-diagram/dee7e504-e8dc-424a-812b-0370fcfbf1fd/subagents.
Agent wall = first api-request to last record (workflow agents carry a replayed first-record stamp, so first api-request is used).
Active wall = window rule (as trial 1): phase windows below, waits excluded. Main-session tokens are left out (no main transcript was named; I read it for TIMES only).

### Summary (agents' tokens only)

| Phase | Active wall min | calls | in | cached | out | total | share |
|---|---|---|---|---|---|---|---|
| A. pre-brief format runs (3 format, 3 verdict-apply) | 19.3 (window) / 14.4 (agent-busy sum) | 48 | 316,650 | 1,625,486 | 55,431 | 1,997,567 | 13.3% |
| B. builder (S/agent-a4106ae0d00a1e0d5) | 36.8 brief-to-hand-in / 33.0 agent | 59 | 219,690 | 8,442,033 | 35,778 | 8,697,501 | 57.9% |
| C. close-out (3 launches, 1 drift, 1 arbiter, T61) | 40.8 (24.0 + 16.8) / 31.4 agent-busy | 99 | 739,929 | 3,497,445 | 87,330 | 4,324,704 | 28.8% |
|   of which T61 fix-round builder | 9.7 | 20 | 124,351 | 2,058,158 | 15,960 | 2,198,469 | 14.6% |
|   C without T61 | 31.1 | 79 | 615,578 | 1,439,287 | 71,370 | 2,126,235 | 14.2% |
| Total | 97.0 (19.3 + 36.8 + 40.8, rounded) | 206 | 1,276,269 | 13,564,964 | 178,539 | 15,019,772 | 100% |

Windows. Trial start 14:32:52 (trial2-start.txt; first format agent 14:33:12). Brief = 14:52:08 (first `make builder-brief` try, main transcript,
brief-at 14:52:16); the brief was REFUSED at 14:52:29 and re-made after the queue split (commit 79b8c5189f 14:54:58Z), builder first record 14:55:55.
A = 14:32:52-14:52:08. B = 14:52:08-15:28:57 (builder's last record; report /diagram/.git/l7r-reports/490-T02.md written 15:28:52; hand-in commit
e9890fab70 15:28:31Z). C = 15:28:57-15:52:57 (24.0) + 18:44:46-19:01:36 (16.8; end = `make tick` commit 287313d590 14:01:36-05:00; the close-out's
"closed out" commit b027d16cc9 is 19:00:18Z). The "~18:43" resume in the prompt: the first resumed-close-out record is 18:44:46 (wf_9fedc18b-9c2 take); I found no
earlier record, so the wait ends there.

The "33 min and 220k": 33 min = builder agent wall (14:55:55-15:28:57 = 33.03 min). 220k = its FRESH in tokens (input + cache creation = 219,690).
On trial 1's basis (cached reads counted) the builder is 8,697,501 tokens (8,442,033 of them cache reads, 97.1%).

### A. By agent (S/agent-*.jsonl)

| Agent | window | wall s | calls | in | cached | out | total |
|---|---|---|---|---|---|---|---|
| process-format run 1 (ae2a33b0) | 14:33:12-14:36:01 | 169 | 2 | 63,152 | 7,211 | 20,316 | 90,679 |
| verdict-apply round 1 (af28e8fc; 17 applied, bbe3be5976) | 14:36:46-14:41:31 | 285 | 24 | 77,812 | 1,136,721 | 12,815 | 1,227,348 |
| process-format run 2 (ab6bab16) | 14:41:41-14:42:48 | 67 | 3 | 66,292 | 56,268 | 7,380 | 129,940 |
| verdict-apply round 2 (afc94e1b; 7 applied, a012eca14b) | 14:43:08-14:45:17 | 129 | 11 | 38,268 | 319,447 | 5,655 | 363,370 |
| process-format run 3 (a6e2ee21) | 14:45:26-14:46:30 | 64 | 2 | 51,416 | 11,954 | 7,267 | 70,637 |
| verdict-apply round 3 (acbcc002; 1 applied, fa41d54199) | 14:47:44-14:50:15 | 151 | 6 | 19,710 | 93,885 | 1,998 | 115,593 |
| A total | | 866 (14.4 min) | 48 | 316,650 | 1,625,486 | 55,431 | 1,997,567 |

By type: format x3 = 300 s, in 180,860 / cached 75,433 / out 34,963 / total 291,256 (calls 7); verdict-apply x3 = 565 s, in 135,790 / cached 1,550,053 /
out 20,468 / total 1,706,311 (calls 41). Verdict-apply round 1 alone is 61.4% of A (1.23M, 24 calls). No stopped or refused dispatch in A; no round-arbiter before the brief.

### B. Builder (agent-a4106ae0d00a1e0d5)

14:55:55-15:28:57 = 33.03 min, 59 calls, 219,690 / 8,442,033 / 35,778 = 8,697,501. Report: STATE handed in e9890fab70; 9 sites cited, why.md and history.md written,
34 test files listed in ident.json; "PLAN REVIEW: none - the procedure replaces it"; checks: `make builder-checks` green (about 900 s including a build-slot wait), `make quick` green on its 2nd run.

Where its 33.03 min went (tool-call durations, tool_use to tool_result, union of overlapping intervals per category; script t2-tools2.py in this folder):

| What | calls | min | share of wall |
|---|---|---|---|
| waiting on the background `make builder-checks` (`tail --pid` loops, 7 calls) | 7 | 18.4 | 55.6% |
| `make quick` (4 runs; first 189 s, red on tested_behaviors_stated) | 4 | 3.4 | 10.4% |
| `make builder-checks`, foreground part before it went to background | 1 | 3.2 | 9.6% |
| other make (process-refs, history-gaps, 3 calls) | 3 | 1.3 | 3.8% |
| make process-* checks | 3 | 0.1 | 0.4% |
| editing / writing files (13 Edit/Write) | 13 | 0.7 | 2.1% |
| reading (35 Bash cat/grep/sed; the builder used no Read tool) | 35 | 0.6 | 1.8% |
| git | 3 | 0.0 | 0.1% |
| plan or review agents | 0 | 0 | 0 |
| model turns and gaps between tool calls (wall minus all tool time) | 59 | 5.4 | 16.3% |

So make/check runs = 26.4 min = 80% of the builder's wall; reading, editing and git = 1.3 min = 4%. Trial 1's builder by the same script (4.57 min, 42 calls):
make/check 1.0 min (about 21%), reading 0.1, editing 0.0, model turns and gaps 3.5 min (76%). The 18.4 min wait includes any build-slot wait; the builder's logs
(.scratch/490-t02-bc.log) were deleted by the builder, so the slot wait cannot be split out. Edit/Write tool durations (14-19 s each in the first four) are model streaming time stamped
on the tool_use, so the edits' 0.7 min is a union, not a sum.
T61 builder (/home/agent/.claude/projects/-diagram--worktrees-b7/51766644-c46c-4925-9afd-d500a1a003de.jsonl, "BUILDER-BRIEF 490 T61 KIND=fix"), same script: 9.72 min,
20 calls; waiting on background builder-checks 4.5 min (46.5%), other make 3.2, git 2.1, reading 0.7, model turns and gaps 1.7 (17.9%).

### C. Close-out

| Part | window | busy s | calls | in | cached | out | total |
|---|---|---|---|---|---|---|---|
| launch 1 wf_d1d2e5e3-ca6 (take, format1 bundle, process-format format1 [11 findings], format1 verdict, verdict-apply apply1 [8 applied, 3 set aside, 9855c8ba0c], fix-round-file runner REFUSED) | 15:29:41-15:42:34 | 763 | 31 | 177,293 | 785,847 | 32,051 | 995,191 |
| T61 fix-round builder (briefed by the lane's runner) | 15:43:14-15:52:57 | 583 | 20 | 124,351 | 2,058,158 | 15,960 | 2,198,469 |
| launch 2 wf_9fedc18b-9c2 (take, format2 [2 findings], verdict-apply apply2 [1 applied, 1 set aside, 49fb70dc62], fix-round-file runner REFUSED: no task T63) | 18:44:51-18:48:24 | 209 | 19 | 115,320 | 186,810 | 15,868 | 317,998 |
| launch 3 wf_81a55bb6-81c (take, format3 [0 findings], triage1 [NONE], drift1 bundle [33 claims], process-drift drift1 [NO BUNDLE NAMED], drift1 record [0 verdicts], fix-round runner REFUSED: no task T64) | 18:49:29-18:52:29 | 162 | 19 | 122,486 | 129,756 | 9,066 | 261,308 |
| standalone process-drift (a202fbae; verdict lines on the 33 claims) | 18:54:24-18:55:47 | 82 | 3 | 141,611 | 65,304 | 10,238 | 217,153 |
| round-arbiter ask:490-T02-close-scope (a518fe15; ruling "accept") | 18:58:05-18:59:34 | 89 | 7 | 58,868 | 271,570 | 4,147 | 334,585 |
| C total | | 1,888 (31.4 min) | 99 | 739,929 | 3,497,445 | 87,330 | 4,324,704 |

Workflow agents per launch are in S/workflows/wf_*/ (6, 6 and 9 agents).
Close-out records after the arbiter: close-out commits b027d16cc9 / 905c1d56cc (19:00:18Z), tick 287313d590 (19:01:36Z), "process-format run 3, 0 findings".
Left out: agent-a55cf9ce "CLOSE-OUT 490 T01 REVIEWER_CALIBRATION drift1" (19:00:31, 2.5 s; trial 1's late drift, not T02).

### Side by side (agents' tokens; trial 1 turns recomputed with make spent on its transcripts, figures match its file)

| Phase | T1 active min | T2 active min | T1 turns | T2 turns | T1 total tokens | T2 total tokens | T1 share | T2 share |
|---|---|---|---|---|---|---|---|---|
| A pre-brief format | 20.7 | 19.3 | 34 | 48 | 647,976 | 1,997,567 | 12.2% | 13.3% |
| B builder | 11.2 | 36.8 | 42 | 59 | 4,028,825 | 8,697,501 | 76.0% | 57.9% |
| C close-out | 13.1 | 40.8 | 41 | 99 | 626,608 | 4,324,704 | 11.8% | 28.8% |
|   (T61 inside C) | - | 9.7 | - | 20 | - | 2,198,469 | - | 14.6% |
| Total | 44.9 | 97.0 | 117 | 206 | 5,303,409 | 15,019,772 | 100% | 100% |

T1 in / cached / out: A 220,321 / 394,806 / 32,849; B 136,021 / 3,870,649 / 22,155; C 226,125 / 371,265 / 29,218; total 582,467 / 4,636,720 / 84,222.
T2 in / cached / out: total 1,276,269 / 13,564,964 / 178,539 (rows above). T2 / T1 total tokens = 2.83x; builder 2.16x; active wall 2.16x.
Trial 1 turns by group: A 34 (9 agents), B 42, C 41 (15 workflow agents + arbiter).

### Waits excluded

| Start | End | min | cause |
|---|---|---|---|
| 15:52:57 (T61 builder's last record; its report /diagram/.git/l7r-reports/490-T61.md, commit 21d69e410f 15:52:42Z) | 18:44:46 (first resumed close-out record) | 171.8 | The prompt's cause: T61's fixes ready, close-out resumed ~18:43. What I can see: the session's `make wait-for COND="landed:490 T61"` was armed 15:43:14 and re-armed 17:13:58, each ending at its 5,410 s ceiling (log wait-t61.log: "does not hold yet", written 18:44:10Z); T61's commit was on develop/staging by 15:58:32Z and on main by 16:33:57Z. Why the "landed" condition did not hold for 2.8 h I could not tell from the files. The session spent 15:52-18:44 on other work (feature 489, the GM) - not attributed. |

No other gap over 3 min lies inside C's two windows (largest: 18:52:29-18:54:24 between launch 3 and the drift agent, 1.9 min; 18:55:47-18:58:05, 2.3 min) and none in A.
Inside the builder, 18.4 min of its own wall was spent waiting on its background `make builder-checks` (kept in active wall; includes any build-slot wait, not separable).

### Dispatches that failed or were redone

- Brief refused: first `make builder-brief` 14:52:08 refused (14:52:29; the T02 queue entry's files= held pool_idle_hooks.rs, a file not citing the ident); split into T59/T60, re-briefed 14:55:45-14:55:55: 3.8 min of session time, no agent tokens.
- Three close-out fix-round runners REFUSED (ok:false): a6bb394c (launch 1, "490 T61 is being briefed by the lane's runner", 3 calls, 34,105 tokens, 164 s), ab3fa0c6 (launch 2, "tasks.md has no task T63", 3 calls, 32,082, 16 s), a3cdfe11 (launch 3, "no task T64", 4 calls, 47,119, 21 s) = 10 calls, 113,306 tokens, 3.4 busy min. Whether each is a defect or the step that tells the session to file the task, I cannot tell; each was followed by session action (T61 by the lane's run, T63/T64 not filed as builders).
- Process-drift in launch 3: drift1 answered "NO BUNDLE NAMED - 0 of 33 claims judged" (1 call, 9,810 tokens); its dependent runner "drift1 record" recorded 0 verdicts (2 calls, 23,481); the standalone drift agent (3 calls, 217,153 tokens, 82 s) did the work: failed pair 33,291 tokens, redo 217,153. Same family as trial 1's triage "NO BUNDLE" (there 104k tokens in 4 agents).
- Repeated by design, not failure: the close-out's own format loop (format1-3 = 292,093; apply1-2 = 863,739; together 1,155,832 tokens, 37 calls) after A's 3 format + 3 apply (1,997,567); the T61 fix builder (2,198,469) exists because apply1 set 3 findings aside. `take` runners 2 and 3 ("nothing taken") = 60,721 tokens, pure repeat.
- Nothing stopped by safeguards in T2 (trial 1: 2 stopped verdict-apply, 41,825).

### Three largest costs

1. The builder: 8,697,501 tokens (57.9%; 97% cache reads over 59 calls), 33.0 min; 80% of its wall in make/check runs (18.4 min waiting on the background builder-checks).
2. The format loop: A's 6 agents 1,997,567 + the close-out's 5 format/apply agents 1,155,832 = 3,153,399 tokens (21.0%), 14.4 + 8.7 busy min; verdict-apply round 1 alone is 1.23M.
3. T61 fix-round builder: 2,198,469 tokens (14.6%), 9.7 min, and it sits in front of a 171.8 min wait (the largest wall item, excluded).

### Could not measure

- Main (coordinator) session tokens: no main transcript named for tokens; left out. Its timestamps were read for the brief and resume times only.
- Why the 171.8 min wait lasted that long (see Waits).
- The build-slot wait inside the builder's 18.4 min (logs deleted by the builder).
- 15:26:52: all six launch-1 workflow agents carry this first-record stamp, 2 min before the builder's commit (15:28:31Z) and 2.6 min before the Workflow call (15:29:28 in the main transcript); treated as a replay stamp, real work from 15:29:41.
- Per-launch split of any resumed workflow agent: each launch's transcripts are as found; nothing earlier is in the files.
- Whether the refused fix-round runners are defects or by design.
