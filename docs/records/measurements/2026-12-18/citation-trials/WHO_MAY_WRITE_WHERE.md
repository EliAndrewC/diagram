# Conversion trial 3: WHO_MAY_WRITE_WHERE (490 T03), 2026-12-18

Sites found and cited 5, citations 11 to 16, duplicates 0 (`/diagram/.git/l7r-reports/490-T03.md`). The ident had been converted before (485 T140), so the run looked for what that had missed. After the build: format 6 findings, then 0; process-drift 3 of 16 drifted, then 2 of 5 (490 T73, T78). Changes it showed needed: 490 T65, T67, T68, T72, T77, T79.

## Conversion trial 3 figures: feature 490 T03, ident WHO_MAY_WRITE_WHERE (UTC, 2026-12-18)

Read-only measurement, same method as trial2-figures.md. Tokens: `make spent TRANSCRIPT=<file>` run from /diagram/.worktrees/coordinator
(assistant records folded by message id; calls = model turns). in = fresh (input + cache creation), cached = cache read, out = output,
total = the four summed. Agents only; main-session tokens are left out (I read the main transcript, dee7e504-....jsonl, for TIMES and causes only).
S = /home/agent/.claude/projects/-diagram/dee7e504-e8dc-424a-812b-0370fcfbf1fd/subagents. Agent busy = last record minus first record of each
transcript, summed (no replayed first-record stamps in this trial: first record = first api-request within 0.4 s). Active wall = phase windows, waits left out.
The second round-arbiter (ask:490-T03-close-scope, launched 23:21:21) is LEFT OUT.
Scripts: /home/agent/.claude/jobs/dee7e504/tmp/t3/ (groups.py, tools.py, tl.py, idx.py); figures in groups.json.

### 1. Summary by phase (agents' tokens only)

| Phase | Active wall min | Agent-busy min | calls | in | cached | out | total | share |
|---|---|---|---|---|---|---|---|---|
| A. pre-build format (3 format, 4 verdict-apply) | 24.7 (19:04:27-19:29:11) | 10.3 | 33 | 237,883 | 528,507 | 33,619 | 800,009 | 7.0% |
| B. builder (b5, 96ed0f9e) | 9.6 (21:12:50-21:22:26); 9.1 to the hand-in commit 21:21:56 | 9.4 | 15 | 177,058 | 1,911,015 | 18,179 | 2,106,252 | 18.4% |
| C. close-out (2 launches + 1 resume, 31 agents incl. 1 arbiter) | 106.1 (13.1 + 86.9 + 6.1) | 104.8 | 128 | 2,252,293 | 6,194,720 | 100,908 | 8,547,921 | 74.6% |
|   of which T70 fix-round builder + its plan review | 5.7 | 5.7 | 14 | 123,232 | 805,193 | 10,653 | 939,078 | 8.2% |
|   of which T73 guard-code builder + its plan review | 86.1 | 86.1 | 38 | 1,650,477 | 4,453,416 | 47,867 | 6,151,760 | 53.7% |
|   C without T70 and T73 | about 14.3 | - | 76 | 478,584 | 936,111 | 42,388 | 1,457,083 | 12.7% |
| **Total WITH T73** | **140.4** | | **176** | 2,667,234 | 8,634,242 | 152,706 | **11,454,182** | 100% |
| **Total WITHOUT T73** | **54.3** | | **138** | 1,016,757 | 4,180,826 | 104,839 | **5,302,422** | 100% |

Rounding: 24.7 + 9.6 + 106.1 = 140.4. WITHOUT = WITH minus the T73 builder and its plan review (86.1 min, 38 calls, 6,151,760 tokens).
Strict T73 = builder ad892b11 (34 calls, 1,624,528 / 4,398,689 / 44,268 = 6,067,485; 85.5 min) + plan review a118219d (4 calls, 84,275; 31 s).
Wider T73, if its three close-out runners are added (fix-round-file ac792bf9 and a676a130, hand-in a8c10f8e, 8 calls, 87,848 tokens, 99 s):
6,239,608 tokens, so the total without it would be 5,214,574 and 52.7 min. Also a consequence of T73, but NOT counted in it: the re-check launch wf_f0ca5fd6 (8 agents, 319,035 tokens) and the first arbiter
(a51c017c, 285,274) = 604,309 tokens, 6.1 min. The first drift review (a3a3225f, 284,298, 4 calls) is the conversion's own check and stays in the WITHOUT figure.

#### C by agent type (wf_6b2a0c0b-fd0 22 agents + wf_f0ca5fd6-c46 8 agents + arbiter)

| Type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner (sonnet) | 20 | 49 | 159,099 | 335,359 | 16,072 | 510,530 |
| builder (T70, T73) | 2 | 45 | 1,724,222 | 5,167,940 | 53,132 | 6,945,294 |
| process-format (format1, format2) | 2 | 4 | 76,042 | 15,762 | 8,369 | 100,173 |
| process-drift (drift1 in each launch) | 2 | 8 | 154,385 | 255,504 | 9,266 | 419,155 |
| spec-fidelity (plan reviews T70, T73) | 2 | 7 | 49,487 | 90,669 | 5,388 | 145,544 |
| verdict-apply (apply1) | 1 | 5 | 32,473 | 83,067 | 3,727 | 119,267 |
| claims-triage (triage1, wf_f0ca) | 1 | 2 | 15,103 | 7,144 | 437 | 22,684 |
| round-arbiter ask drift ruling (a51c017c, 23:16:14-23:20:24, 250 s) | 1 | 8 | 41,482 | 239,275 | 4,517 | 285,274 |
| C total | 31 | 128 | 2,252,293 | 6,194,720 | 100,908 | 8,547,921 |

(Note on the process-format row: the in-workflow format1 and format2 ran 21:23:23-21:24:21 and 21:32:25-21:32:39; I did not read their finding counts.)

### A. By agent (S/agent-*.jsonl)

| Agent | window | wall s | calls | in | cached | out | total |
|---|---|---|---|---|---|---|---|
| process-format run 1 (a2e07250; 14 findings) | 19:05:04-19:06:10 | 66 | 2 | 41,566 | 7,192 | 8,309 | 57,067 |
| verdict-apply round 1 (a20dceba; 8 applied, 6 set aside, 42b8f229c8) | 19:06:34-19:09:11 | 157 | 6 | 39,572 | 125,629 | 6,429 | 171,630 |
| verdict-apply round 1 again (a89ac5bf, verdict-run1b; the 6 set aside, 6 applied, 76cd7c00a2) | 19:14:33-19:15:35 | 62 | 7 | 37,556 | 151,854 | 4,834 | 194,244 |
| process-format run 2 (ad2c34ff; 4 findings) | 19:18:01-19:18:35 | 34 | 2 | 35,849 | 7,301 | 4,134 | 47,284 |
| verdict-apply round 2 (aa64f265; 4 applied, 28d4ddb872) | 19:21:35-19:23:22 | 107 | 8 | 29,552 | 141,456 | 4,662 | 175,670 |
| process-format run 3 (a3f24bd7; 1 finding) | 19:25:36-19:26:10 | 34 | 2 | 36,173 | 7,225 | 3,321 | 46,719 |
| verdict-apply round 3 (a17df964; 1 applied, 6d9ccf39c3) | 19:26:32-19:29:11 | 159 | 6 | 17,615 | 87,850 | 1,930 | 107,395 |
| A total | | 619 (10.3 min) | 33 | 237,883 | 528,507 | 33,619 | 800,009 |

By type: format x3 = 134 s, 151,070 tokens (6 calls); verdict-apply x4 = 485 s, 648,939 tokens (27 calls, 81.1% of A).
Start 19:04:27 = trial3-start.txt (main transcript 19:04:27). Gaps inside the window (19:09:11-19:14:33, 19:15:35-19:18:01, 19:23:22-19:25:36) are session
work between agents, kept in the window as in trials 1 and 2. A stops at 19:29:11 (round 3's last record; main transcript "document is ready" 19:29:15).
No stopped or refused dispatch in A. Other transcripts that overlap A in time (feature 496 agents, trial 2's measure agent a63a1265) are not T03's and are left out.

### B. Builder (~/.claude/projects/-diagram--worktrees-b5/96ed0f9e-7bc5-4f1f-a8fc-efff404cb922.jsonl)

21:13:04-21:22:26 = 9.38 min, 15 calls, 177,058 / 1,911,015 / 18,179 = 2,106,252. Runner's prompt file 21:13:00; the lane log
run-490-T03-2026-12-18T211300Z.log ends 21:22:26; hand-in commit 4721a9cbe7 21:21:56 on refs/heads/task/490-T03.
Report /diagram/.git/l7r-reports/490-T03.md: 5 sites cited, citations 11 -> 16, `mktemp` boundary written, "PLAN REVIEW: none - the procedure replaces it",
`make builder-checks` green (1 run, format only, no build), `make quick` red once (5.6 s) then green.
Where its 9.38 min went: t2-tools2.py (trial 2's own script, run unchanged on this transcript; tool_use to tool_result, union per category):

| What | calls | min | share |
|---|---|---|---|
| make builder-checks (foreground start) | 1 | 2.6 | 27.7% |
| make process-* checks | 4 | 2.2 | 23.2% |
| waiting on background builder-checks (`tail --pid`) | 1 | 0.9 | 9.6% |
| other make | 1 | 0.8 | 8.5% |
| make quick | 1 | 0.1 | 1.5% |
| reading (bash cat/grep/sed) | 18 | 0.4 | 4.4% |
| git | 7 | 0.1 | 1.3% |
| editing | 1 | 0.1 | 0.6% |
| model turns and gaps | | 2.2 | 23.0% |

make/check/wait = 6.6 min = 70% of the builder's wall (same script: trial 2's builder 80%, trial 1's about 21%). The b5 project folder holds no subagent transcripts for it (only tool-results), so B is not undercounted.

### C. Close-out

Launch 1 wf_6b2a0c0b-fd0 (workflow call 21:23:05; agents 21:23:11-21:35:32): take, format1 bundle, format1, verdict, apply1 (set 2 findings aside), fix-round-file runner,
**T70 builder (21:26:12-21:31:37) + its plan review (21:31:37-21:31:54)**, hand-in, take, format2 (the main transcript at 23:04:51 calls the format review passed on its second run),
triage1 bundle, drift1 bundle, process-drift drift1 (21:33:32-21:34:22; 16 claims: 13 IN-STEP, 3 DRIFTED), drift1 record, fix-round-file runner (REFUSED 21:35:32:
"T71: its line is on staging, not yet on develop"). STOP.
Resume (workflow call 21:36:44, same run id): fix-round-file runner again (21:36:44-21:37:26, briefed the builder), **T73 builder (21:37:26-23:02:59)**, **T73 plan review (23:02:59-23:03:30)**,
hand-in runner (23:03:30-23:03:37, REFUSED: "the commit changes a guard file ... owes a GUARD_EDIT_OK: line"). STOP.
Restart wf_f0ca5fd6-c46 (workflow call 23:14:19; 23:14:19-23:15:52, 8 agents): take, triage1, drift1 (re-check after T73; it found 2 more, filed as T78), fix-round-file runner (REFUSED: T78 on staging, not develop),
then the main session asked the arbiter instead: round-arbiter a51c017c 23:16:14-23:20:24, ruling "accept", T78 to name both claims (commit 4000c5e92a 23:22:59).
Calls inside windows: C window 1 21:22:26-21:35:32 (13.1 min) holds T70; window 2 21:36:44-23:03:37 (86.9) holds T73; window 3 23:14:19-23:20:24 (6.1).

#### T70 (extra fix round for the format findings): YES, a builder ran one
- Builder a8f7a435 "builder process-format fix round 1": 21:26:12-21:31:37 = 5.41 min, 11 calls, 99,694 / 769,251 / 8,864 = 877,809.
  Plan review a0f15ccc 21:31:37-21:31:54 = 17 s, 3 calls, 61,269. T70 total (builder + review): 5.7 min, 14 calls, 939,078 tokens. With its 3 runners (file, hand-in, take): 21 calls, 1,011,999, 6.0 min.
- Commit d995757728 (21:32:06): 11 files, +111 / -38. It fixed the two findings apply1 set aside (history_on_change, rules_testable) in history.md and why.md.
- Its 5.41 min (t2-tools2.py): other make 2.4 + make process-* checks 1.7 = 4.1 min (76%), reading 0.5, git 0.1, model turns/gaps 1.0 min (19%). No crate built.

#### T73 (guard-code fix after the drift review): YES
- Builder ad892b11: 21:37:26-23:02:59 = 85.54 min, 34 calls, 1,624,528 / 4,398,689 / 44,268 = 6,067,485 (52.97% of all tokens WITH T73). Plan review a118219d: 31 s, 4 calls, 84,275.
- Commit d0afb49466 (23:04:38, handed in by the main session after the refusal): 21 files, +464 / -71. (The whole T03 build commit is 12 files, +87 / -12.)
- Report /diagram/.git/l7r-reports/490-T73.md: 3 DRIFTED claims fixed in `unsure.rs`, `split.rs`, `stray.rs`, builder_confine_hooks; red first (2 of 4 and 1 of 40 failed on the old code); also closed `rm -r rust` with no cd; files T75, T76.
- WAIT ON CHECKS AND BUILD SLOTS (t2-tools2.py on the transcript; union per category):

| What | calls | min | share of 85.54 |
|---|---|---|---|
| waiting on background builder-checks / rust-test (`tail --pid`) | 10 | 35.0 | 40.9% |
| make builder-checks (foreground start) | 4 | 22.9 | 26.8% |
| other make (rust-test, guard-messages, plan-review, decide) | 15 | 21.4 | 25.1% |
| make process-* checks | 1 | 2.0 | 2.4% |
| editing (18 Edit/Write) | 18 | 0.5 | 0.6% |
| reading | 22 | 0.4 | 0.4% |
| git | 2 | 0.0 | 0.1% |
| model turns and gaps (wall minus all tool time) | | 5.5 | 6.4% |

  All tool time (union) is 80.0 min; editing, reading and git are 0.9 of it, so running checks or waiting for them is about 79 min of 85.5 (92%). The per-category figures overlap a little (they sum to 81.3), so the 79 is the one to quote.
  The checks it ran: red-first runs 21:41:15-21:49:18 (8 min) and a `tree::` run 21:50:20-22:00:21 (10 min, went to background); `make builder-checks` run 1 22:04:41-22:39:01 (about 34 min; RED on one function of 103 lines, the 100-line bar);
  run 2 22:39:34-22:59:5x (about 20 min, green); a `guard-messages` run 22:21-22:25; between them the builder wrongly reported green at 22:26 and re-waited (about 13 min after that report, to 22:39).
  Of that, build-slot waits visible in the logs /tmp/claude-490/490-t73-bc.log, -bc2.log, -g2.log: "waiting on a build slot" lines at 60 s / 120 s counters, episodes of at least 60 + 120 + 60 (bc),
  60 + 60 (bc2, which also prints one "compiler token" line), 120 (g2) = AT LEAST 8 min. The builder's own report says run 2 took "about 25 min wall, mostly build-slot waits"; the log prints only show at least 2 min of slot wait in run 2, so the split of the rest between slot waiting and compiling/testing is NOT FOUND (the logs print only at 60 s steps and say nothing of time compiling).
- Token side effect: the builder's fresh (cache-creation) tokens are 1.62M over 34 calls (48k per call) against 99k for the whole T70 builder: each call after a 10-minute wait re-wrote its context (cache gone). I did not measure that cause from the API records; it is GUESS from the shape (long gaps before each large call).

### Waits excluded and stops

| Start | End | min | cause |
|---|---|---|---|
| 19:29:11 | 20:36:11 | 67.0 | A done, build held until 490 T65 and T67 (the close-out's and the comment-only shortcut's fixes) were on develop: 489 T80 repair r628 after a promotion check failed (T65, T80 taken out of develop and re-fixed), a promotion stuck 30 min on one check, T67 passed over by the scheduler, then both on develop at 20:36 (b9c08fe5b0 is 20:26:02Z, 490 T65 and 489 T80 repair). The reminder the session set at 19:29:18 fired at once and started nothing. |
| 20:36:11 | 21:12:50 | 36.6 | Waiting for a builder: brief refused for a stale `files=` list (fixed by 20:47), queue entries rebuilt (9d218c9890, 9ec6c6c5f7), then all six slots busy until the runner started the builder at 21:12:50 (prompt file 21:13:00, first record 21:13:04). |
| 21:35:32 | 21:36:44 | 1.2 | Stop 1: process-drift fix-round-file runner refused (T71 on staging, not on develop); the session filed T71 and put it on develop, then resumed the workflow. |
| 23:03:37 | 23:14:19 | 10.7 | Stop 2: the fix-round hand-in runner refused (no GUARD= reason for a guard-file commit). The session handed T73 in by hand at 23:04:19-23:04:48 (d0afb49466 23:04:38), resumed at 23:04:59 and 23:10:11 (no agent started), paused the close-out until promotion check-3181 had put T73 on develop (23:10:10, "promotion passed") and the new guard binary had been built; wf_f0ca5fd6 began 23:14:19. |
| total waits | | 115.5 | |

Elapsed: 19:04:27 to the last close-out step I can see: `make tick` commit 58c46bf156 (23:23:40; "490 T03 ticked", after 2483deb8a3 "closed out" 23:23:23, 4000c5e92a 23:22:59) = 259.2 min (4 h 19.2 min).
To the first arbiter's last record (23:20:24) = 256.0 min. Elapsed 259.2 = active 140.4 + waits 115.5 + 3.3 min of session close-out work between 23:20:24 and 23:23:40
(records, the second arbiter's wait, tick; not in any phase figure, and the second arbiter's tokens are left out). Active share of elapsed: 54%.
Without T73 the elapsed time would be about 259.2 - 86.1 - 10.7 - 1.2 = about 161.2 min (GUESS: assumes no other stop took its place; the 1.2 min stop 1 is T73's filing).

Where the account in the prompt differed from the files (checked against transcripts, builder-pool.log, git):
- A ends 19:29:11 (round 3's last record), not about 19:28; and A holds FOUR verdict-apply dispatches: round 1 ran twice (a20dceba applied 8 and set 6 aside, then a89ac5bf applied those 6).
- Stop 2: the resumed workflow ran to 23:03:37 (hand-in refused), not 23:01; the builder's last record is 23:02:59. The main session's own note cites "T73, 23:01Z". The next workflow call that ran agents is 23:14:19, as given.
- Stop 1 is 21:35:32-21:36:44 (1.2 min).
- Confirmed, not a correction: brief 21:12:50 is real (/diagram/.git/builder-pool.log: events "take" and "brief" for 490 T03 at 21:12:50Z, tree b5, kind fix; lane.jsonl run-dispatch 21:12:35Z; builder first record 21:13:04).
  The session's own `make builder-brief` at 21:22:30 was not needed: it found the runner had already built it.
- agent-a53e099c (BUILDER-BRIEF 494 T35, 21:37:16-23:29) and a33c6951 (plan review of 494 T35, 21:46:58) overlap C in time but are another feature's task: left out.
- The T70 and T73 builders are workflow agents under S/workflows/wf_6b2a0c0b-fd0/, as the prompt said for C; only B is under ~/.claude/projects/-diagram--worktrees-b5/.

### 2. Side by side (agents' tokens; trials 1 and 2 as in their files; each trial's phases by the same window rules)

| Phase | T1 min | T2 min | T3 min | T1 turns | T2 turns | T3 turns | T1 total tokens | T2 total tokens | T3 total tokens |
|---|---|---|---|---|---|---|---|---|---|
| A pre-build format | 20.7 | 19.3 | 24.7 | 34 | 48 | 33 | 647,976 | 1,997,567 | 800,009 |
| B builder | 11.2 | 36.8 | 9.6 | 42 | 59 | 15 | 4,028,825 | 8,697,501 | 2,106,252 |
| C close-out, all | 13.1 | 40.8 | 106.1 | 41 | 99 | 128 | 626,608 | 4,324,704 | 8,547,921 |
|   fix-round builders inside C | - | 9.7 (T61) | 91.8 (T70 5.7 + T73 86.1) | - | 20 | 52 | - | 2,198,469 | 7,090,838 |
|   C without fix-round builders | 13.1 | 31.1 | 14.3 | 41 | 79 | 76 | 626,608 | 2,126,235 | 1,457,083 |
| **Total** | 44.9 | 97.0 | **140.4** | 117 | 206 | **176** | 5,303,409 | 15,019,772 | **11,454,182** |
| Total without T73 (T3) / T61 (T2) | - | 87.3 | **54.3** | - | 186 | **138** | - | 12,821,303 | **5,302,422** |

COMPARABILITY: T1 and T2's C each include one close-scope arbiter (94,382 and 334,585 tokens) and end at the landing or tick; T3's C includes the first arbiter (the drift ruling, 285,274, which T1 and T2 did not need) and stops at 23:20:24, so it leaves out 3.3 min of closing and its close-scope arbiter (left out as told): T3's C is a little understated against T1 and T2 on that account.

(T2's "without T61" row is trial 2's total less its T61 builder, 9.7 min, 20 calls, 2,198,469; given for symmetry. T1's total has no fix-round builder. T1 has no waits inside active; T2's C = 24.0 + 16.8 min windows as in its file.)

in / cached / out:
T1: A 220,321 / 394,806 / 32,849; B 136,021 / 3,870,649 / 22,155; C 226,125 / 371,265 / 29,218; total 582,467 / 4,636,720 / 84,222.
T2: A 316,650 / 1,625,486 / 55,431; B 219,690 / 8,442,033 / 35,778; C 739,929 / 3,497,445 / 87,330; total 1,276,269 / 13,564,964 / 178,539.
T3: A 237,883 / 528,507 / 33,619; B 177,058 / 1,911,015 / 18,179; C 2,252,293 / 6,194,720 / 100,908; total 2,667,234 / 8,634,242 / 152,706. Without T73: 1,016,757 / 4,180,826 / 104,839.
Ratios to T1 total: T3 with T73 2.16x tokens, 3.13x active wall; T3 without T73 1.00x tokens, 1.21x active wall. T2 was 2.83x, 2.16x.

Waits excluded per trial: T1 227.8 (GM) + 56.5 (tooling); T2 171.8; T3 67.0 + 36.6 + 1.2 + 10.7 = 115.5 min.

### 3. Time lost to stops and waits in trial 3

See the waits table above: 115.5 min of waits excluded from the active figures, of which 103.6 before the build (67.0 on the T65/T67 tooling fixes landing, 36.6 for a free builder) and 11.9 in the close-out (1.2 stop 1, 10.7 stop 2).
Inside active time: the T73 builder spent about 79 min running or waiting for checks (92% of its wall); stop 1 and stop 2 each started a new workflow call and re-ran runners:
the 3 close-out runners that dealt with T73 (2 file steps and the refused hand-in) cost 87,848 tokens, and the first fix-round-file runner was refused for T71, later withdrawn as the same fix round as T73 (c5add141fe), i.e. T71 was filed twice (T71 and T73).
Elapsed 19:04:27 to the tick 23:23:40 = 259.2 min; active 140.4 (54%).

### 4. What differed in the work itself

T03's ident was converted earlier (485 T140, 6dfa3f1409, with three format rounds); T03's builder added missed citations only. Hand-in commits compared (git diff --numstat C^ C, /diagram):

| | T1 REVIEWER_CALIBRATION 25df1389b2 | T2 BUILDER_SCHEDULING_POLICY e9890fab70 | T3 WHO_MAY_WRITE_WHERE 4721a9cbe7 |
|---|---|---|---|
| files changed | 6 | 13 | 12 |
| lines +/- | +99 / -1 | +384 / -2 | +87 / -12 |
| lines in docs/process/<ident>/ | +54 / -1 (2 files) | +375 / -2 (4 files) | +75 / -5 (5 files) |
| .rs files touched (comment lines only) | 1 | 7 | 4 |
| refs.json citations before -> after | 17 -> 18 (+1) | 24 -> 33 (+9) | 11 -> 16 (+5) |
| builder's calls / minutes | 42 / 4.6 | 59 / 33.0 | 15 / 9.4 |

So T3's build wrote about a quarter of T2's lines (87 vs 384) and cited 5 sites against 9; it compares best with T1's citation pass (99 lines, 1 site) and not with T2's full job.
Builder tokens per site cited: T1 4,028,825 per 1 (not meaningful), T2 966,500 per site (8,697,501/9), T3 421,250 per site (2,106,252/5). Builder tokens per line added: T1 40,695, T2 22,649, T3 24,210.
All 19 format findings (14, 4, 1) of phase A were on text 485 T140 had already written: A ran before the build, so none was on the build's additions. Files added versus modified (git diff --diff-filter=A): none added in any of the three hand-in commits (6, 13 and 12 files all modified). The fix rounds are the part that is not comparable:
T3's T73 is a code change (21 files, +464 / -71, red-first, 3 guard files plus stray.rs) that no earlier trial made: it fixed bugs the drift review found in guard code the ident cites.
T61 in trial 2 (the one earlier fix round) is a smaller thing: 20 calls, 9.7 min, 2,198,469 tokens, text and tooling. T73 is 38 calls, 86.1 min, 6,151,760.
Format pre-build commits for T3 (42b8f229c8, 76cd7c00a2, 28d4ddb872, 6d9ccf39c3): 3+4+4+1 = 12 files, +64 / -51 lines.

### 5. Three largest single costs in trial 3 (by tokens; by wall they are the same order)

1. T73 builder (ad892b11): 6,067,485 tokens (53.0% of 11,454,182), 85.5 min, 34 calls; 92% of its wall in checks and waits for them, 1.62M of it cache re-writes. With its plan review 6,151,760 (53.7%), 86.1 min.
2. The T03 build (96ed0f9e): 2,106,252 tokens (18.4%), 9.4 min, 15 calls (91% cached reads).
3. T70 builder (a8f7a435): 877,809 tokens (7.7%), 5.4 min, 11 calls. (Next: first drift review a3a3225f 284,298 and the first arbiter 285,274, each about 2.5%.)
Grouped as trial 2 did, the format loop (A 800,009 plus the close-out's format and apply agents: format1+format2 100,173 and apply1 119,267 = 219,440) is 1,019,449 tokens (8.9%), which would rank 3rd, ahead of T70.
By wall, not tokens, the largest item is the 103.7 min before the build (excluded as a wait), then the T73 builder's 85.5 min, then A's 24.7 min.

### Could not measure
- Main (coordinator) session tokens: left out as in trials 1 and 2.
- The build-slot wait inside the T73 builder's 79 min of checks beyond the lower bound of 8 min from the logs: the logs print only at 60 s counters; compile and test time are not split from slot waits.
- Why develop took until 23:10:10 for promotion check-3181 (the cause of most of wait 2 after the hand-in): not read beyond the main transcript's notes.
- Whether the cache re-write cause for the T73 fresh tokens is expiry after waits: GUESS only, API records not read for cache ttl.
- The second arbiter's cost and the 23:20:24-23:23:40 session work: left out as told (the tick commit 58c46bf156 is at 23:23:40).
- Finding counts of the in-workflow format1 and format2 runs (not read; main transcript says the format review "passed on its second run").
