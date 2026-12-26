# Conversion trial 3, the detail behind `WHO_MAY_WRITE_WHERE.md`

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
