# Conversion trial 5 figures: feature 490 T92, ident CONFLICT_MARKERS_NEVER_STAGED (UTC, 2026-12-19)

Same method as trial4-figures.md. Agents only, main-session tokens left out. Tokens by `make spent TRANSCRIPT=<file>` run from
/diagram/.worktrees/coordinator (calls = model turns; in = fresh, cached = cache read, out = output). Minutes of a step = sum of
(last record - first record) of its agents' transcripts. Per-agent rows: /home/agent/.claude/jobs/dee7e504/tmp/t5rows.json.
S = /home/agent/.claude/projects/-diagram/dee7e504-e8dc-424a-812b-0370fcfbf1fd/subagents/workflows/wf_8422f3be-4eb (31 agent transcripts,
journal.jsonl has 31 `started` lines). Arbiter: .../subagents/agent-a4ae8cda000b6cb81.jsonl (outside S).
Builder: /home/agent/.claude/projects/-diagram--worktrees-b7/b2e986ad-2fc6-46f6-bd75-3f60d04bcea7.jsonl (first prompt opens "BUILDER-BRIEF 490 T92"; pool log: take/brief 05:12:03Z, done 05:44:56Z, tree b7).

## 1. Table (stall kept out)

| | wall min | agent turns | in | cached | out | total tokens |
|---|---|---|---|---|---|---|
| Builder (b2e986ad, brief 05:12:03 to done 05:44:56) | 32.9 | 23 | 264,117 | 4,365,125 | 41,166 | 4,670,408 |
| Close-out (wf_8422f3be-4eb, 31 agents, + 1 arbiter = 32) | 15.4 | 96 | 558,283 | 1,602,073 | 68,839 | 2,229,195 |
| **Total working** | **48.2** | **119** | 822,400 | 5,967,198 | 110,005 | **6,899,603** |

Close-out minutes 15.35 = workflow 12.91 + arbiter 2.43 (+ rounding). Total 32.88 + 15.35 = 48.2 (48.25).
Close-out rows beside it: workflow alone 31 agents / 12.91 min / 86 turns / in 496,328 / cached 1,195,427 / out 60,020 / 1,751,775; arbiter alone (a4ae8cda, own row) 2.43 min / 10 turns / 61,955 / 406,646 / 8,819 / 477,420.

Agents of the workflow by run (every resume replays saved results; each transcript counted once, 31 files = 31 `started` journal lines):
- First run (launched 06:09:29, last agent record 06:19:19): 23 agents, 9.78 min, 67 turns, 1,527,402 tokens. Stopped at the 2nd code-fault filing (task cap).
- Resumes: 8 agents, 3.13 min, 19 turns, 224,373 tokens. By the Workflow launches in the main transcript: resume 09:02:03 -> 2 agents (ac16889f, a8e5be64; both stopped);
  resume 09:06:13 -> 1 (a3cc00e2, stopped); resume 09:08:15 -> 1 (a1b3ea7b, stopped); resume 09:13:15 -> 0 agents (it replayed the saved failure; the session wrote "No work was done that time");
  resume 09:13:36 -> 4 (a9233265, a1dfff63, a5df2ecd ok; aab5837c record stopped). Your 09:05 / 09:07 are 09:06:13 / 09:08:15 by that transcript; the "(two) at 09:13" are the two launches 09:13:15 and 09:13:36.

Not in the working minutes, stated apart:
- Stall 06:19:19 to 09:02:13 = 162.9 min (waited for the tooling fix 494 T62; last first-run agent ended 06:19:19.x, first resume agent began 09:02:13).
- Hand-in gap: builder done 05:44:56 to first close-out agent 06:09:29 = 24.6 min (session work, read from the main transcript's 05:45-06:09 records: it read the report and filings, waited for trial 4's fixes to reach develop (490 T91 94bf9a984e) and for the conflict repair, hit a validation stop at 14 GB free and freed disk (free trees dropped, a task filed), then made the paperwork tree paperwork-close-out-490-T92 and launched the workflow at 06:09:28).
- Session gaps between resumed agents (hand fixes and reruns): 09:03:34-09:06:16 = 2.7, 09:06:44-09:08:16 = 1.5, 09:08:40-09:13:37 = 5.0 (= 9.2 min), and 09:14:32 to the arbiter's start 09:16:06 = 1.6 min.
- Elapsed 05:12:03 to 09:18:32 (arbiter's last record) = 246.5 min = 32.9 + 24.6 + 9.8 (06:09:29-06:19:19) + 162.9 + 12.3 (09:02:13-09:14:32, of which 3.1 agent-busy) + 1.6 + 2.4. Working share 48.2 / 246.5 = 19.6%.
- Main-session tokens and turns: left out, not measured.
- No plan review ran: builder report says "PLAN REVIEW: none - the procedure replaces it". No spec-fidelity agent among the 32.
- Builder transcript first record 05:12:19.4, last 05:45:21.3 = 33.0 min; 32.9 uses brief to done as trial 4 did.
- Not run in the workflow (it never reached them): the ledger and figures steps; the record agent (aab5837c) stopped at procedure-close.
- Trial 4 beside it: builder 31.2 min / 30 turns / 6,770,762; close-out 49.6 / 153 / 5,500,494; total 80.8 / 183 / 12,271,256; elapsed 151.8 min.

## 2. Close-out by step (agent-busy min, turns, tokens), needed vs failure

Classification: failures = the six agents whose result was ok:false and was rerun or stepped round: a1e797d4 (first run, 2nd filing refused at task cap), ac16889f (refused again at the cap), a8e5be64 (filed T19 in 495 but file-staged STOPPED on a duplicate id T16 in 495; the session mended it), a3cc00e2 and a1b3ea7b (the drift naming's history entry broke two format rules: CONFLICT_MARKERS_OK outside backticks, a nested bullet), aab5837c (record: procedure-close refused for a stale format3 verdict and a baseline row). The five of the resumes (your list) = all but a1e797d4. The arbiter ruling exists only because procedure-close refused a moved file's removed baseline row (a tooling fault the ruling names); shown apart.

| Step | agents | min | turns | in | cached | out | total |
|---|---|---|---|---|---|---|---|
| Format runs with fix rounds (take, 3 x bundle/format/verdict, apply1, apply2) | 12 | 4.7 | 34 | 185,712 | 365,922 | 22,362 | 573,996 |
| Facts reader (reader, verdict, apply1 facts) | 3 | 2.6 | 15 | 141,285 | 547,898 | 13,012 | 702,195 |
| Triage and drift runs (triage1, drift1, triage2, drift2 bundle; bundles and records) | 8 | 1.95 | 18 | 94,852 | 140,054 | 12,249 | 247,155 |
| Filing of code faults (T99 ok; 3 stopped) | 4 | 2.0 | 8 | 36,384 | 46,736 | 4,625 | 87,745 |
| Drift naming (history entry; 2 stopped, 1 ok) | 3 | 1.3 | 9 | 31,831 | 82,566 | 7,054 | 121,451 |
| Record (stopped) | 1 | 0.33 | 2 | 6,264 | 12,251 | 718 | 19,233 |
| Arbiter ruling (a4ae8cda, ask on the baseline row) | 1 | 2.43 | 10 | 61,955 | 406,646 | 8,819 | 477,420 |
| **Total** | **32** | **15.35** | **96** | 558,283 | 1,602,073 | 68,839 | **2,229,195** |

Split of the same 32:
| | agents | min | turns | in | cached | out | total |
|---|---|---|---|---|---|---|---|
| What the work needed (all but the six stopped agents and the arbiter) | 25 | 10.27 | 72 | 439,935 | 1,093,905 | 50,391 | 1,584,231 |
| Stopped agents of the resumes at 09:02:03, 09:06:13, 09:08:15, 09:13:36 (ac16889f, a8e5be64, a3cc00e2, a1b3ea7b, aab5837c) | 5 | 2.55 | 12 | 49,728 | 89,019 | 8,792 | 147,539 |
| + the stopped agent of the first run (a1e797d4) | 6 | 2.65 | 14 | 56,393 | 101,522 | 9,629 | 167,544 |
| + the arbiter ruling the record's refusal caused | 7 | 5.08 | 24 | 118,348 | 508,168 | 18,448 | 644,964 |
The failure-cost lines are 6.6% / 7.5% / 28.9% of the close-out's 2,229,195 tokens and 16.6% / 17.3% / 33.1% of its 15.35 min (min: 2.55, 2.65, 5.08). Not counted: the main session's hand fixes (gaps above, 9.2 + 1.6 min of wall) and its two bugfix filings in 495.
Caution: a8e5be64 did file 495 T19 (its text says "task-add filed T19"), so part of its work stands; a9233265 (ok) only wrote the naming file after the session fixed the entry by hand.
By time: format1 06:09:29, facts 06:12:13-06:14:49 interleaved with format2/apply, format3 06:16:20-06:16:49, triage1 06:16:49-06:17:17, drift1 06:17:17-06:18:39, filing T99 06:18:39-06:19:13, 2nd filing refused 06:19:19 [stall], filings 09:02:13-09:03:34, naming 09:06:16-09:14:03 (3 agents), triage2 / drift2 bundle 09:14:03-09:14:12 (both NONE: no drift2 ran), record 09:14:12-09:14:32 (stopped), arbiter 09:16:06-09:18:32.
By agent type (meta.json agentType, all 32; agents / turns / tokens): close-out-runner 22 / 49 / 539,949; fix-reader 1 / 8 / 586,398; round-arbiter 1 / 10 / 477,420; verdict-apply 3 / 18 / 387,582; process-format 3 / 6 / 121,355; process-drift 1 / 3 / 96,231; claims-triage 1 / 2 / 20,260. Builder agents in the close-out: 0 (trial 4 had 2).

## 3. Builder's 32.9 minutes: checks and build-slot waits (its transcript; tool_use to tool_result times, plus /tmp/claude-1000/-diagram--worktrees-b7/b2e986ad-.../scratchpad/490-t92-*.log)

| Window | min | what |
|---|---|---|
| 05:12:19-05:28:56 | 16.6 | reading, probes of the guard, measurement run, writing the directory; includes `make process-history-gaps` calls (106 s, 65 s, under timeout 100) and the T93/T94 filings (task-add 80 s; the call queued behind it, 05:21:43-05:27:20 = 337 s, not split) - not final checks |
| 05:28:56-05:30:41 | 1.75 | one call: the source-notes write + `make quick` (quick.log mtime 05:30:39) + `make guard-messages SUITE=conflict-marker-hooks` (5.3 s; gm.log 05:29:21) |
| **05:30:41-05:43:46** | **13.1** | `make builder-checks CRATE="rust/guard/shared/hooks rust/gate/crates/checks rust/gate/crates/cohort rust/gate/crates/land rust/gate/crates/task"`, one run, green (the report says 785 s). Issued 05:28:58, queued behind the 105-s call, its own `date` printed 05:30:41. Hit the 600 s tool limit at 05:40:42 (moved to background), then one 155-s `tail --pid` wait 05:41:12-05:43:47; the log says "3 of 25 changed files change more than comments, every check runs" (the saved scripts and the baseline file; filed as T95) |
| 05:43:56-05:44:24 | 0.5 | final checks: `make quick` (quick2.log 05:44:24) + process-refs + wording edits |
| 05:44:32-05:45:03 | 0.5 | T96 filing and hand-in (pool log `done` 05:44:56) |
| remainder | 0.3 | report write 05:45:19 and model turns (windows end 05:45:03; transcript ends 05:45:21) |

(The windows run on the transcript's clock, 33.0 min, and skip about 0.3 min of gaps between them, so their sum is not the 32.9 of the header.)
Answer: waiting on the builder-checks run = 13.1 min; with the earlier `make quick` + guard-messages call (1.75) and the final checks (0.5) = 15.4 min of 32.9 (47%). Trial 4: 21.1 + 1.8 = 22.9 of 31.2 (73%).
Build-slot or compiler-token waiting: 0 lines. `grep -c waiting` of 490-t92-bc.log = 0 (`grep -i 'slot|token|queue'` finds 2 lines, both crate paths: `rust/guard/shared/queue`) (trial 4's log printed "waiting on a compiler token" / "waiting on a build slot" lines); the other logs of the run have none either. The log carries no timestamps, so the split of the 13.1 min between compiling and testing is NOT FOUND (it shows 5 crates, 81 + 2 + 77 tests run, 27 "check unchanged" crates, one reused-result list).
The 13.1 min was avoidable by the builder's own account (report: "3 files of the diff did not read as comments", T95).

## 4. The decision's size, trials 4 and 5 (each at its conversion commit)

Bytes = `git ls-tree -r -l <commit> docs/process/<IDENT>/` blob sizes, refs.json and measurements/ left out (both said).

| | Trial 4: BUILDER_TREES_FROM_POOL @ 90f2e86c04 (T81) | Trial 5: CONFLICT_MARKERS_NEVER_STAGED @ e85916d493 (T92) |
|---|---|---|
| CLAUDE.md | 1,388 | 1,496 |
| why.md | 3,602 | 4,201 |
| history.md | 4,324 | 5,940 |
| ident.json | 17,116 | 12,988 |
| **Written files total (refs.json and measurements/ left out)** | **26,430** | **24,625** |
| the three text files only (CLAUDE.md + why.md + history.md) | 9,314 | 11,637 |
| rules on its card (`- \`name\`:` bullets in CLAUDE.md) | 2 (made_by_pool, removed_by_pool) | 5 (conflict_refused, asked_of_git, tool_commits, tracked_scanned, file_declares) |
| sites cited (len of refs.json "citations") | 16 in 10 files | 16 in 7 files |
| drift claims judged | 16 per run; 2 runs = 32 verdicts (drift1 14 IN-STEP + 2 DRIFTED; drift2 12 + 3 DRIFTED + 1 CANNOT-TELL) | 16, 1 run (11 IN-STEP + 5 DRIFTED); triage1 0 named / 5 cleared |
For reference only: refs.json 15,612 vs 11,339 bytes; measurements/ 1,538 (3 files) vs 3,477 (6 files). ident.json is in the totals because the conversion commit rewrote it (284 vs 178 lines changed).
Method: sites from `git show <commit>:docs/process/<IDENT>/refs.json | python -c` (len(citations), distinct "file"); drift counts from /diagram/.git/l7r-close-out/490-T81-drift1.md, 490-T81-drift2.md, 490-T92-drift1.md first lines (16 `^VERDICT` lines each).

## 5. Verdicts and fix rounds

- Format runs' findings by run (files 490-T92-format1/2/3.md): format1 9, format2 1 (why_no_ids), format3 0. Facts reader (facts1): 4. Trial 4: 9, 1, 0; facts1 4 (same).
- Drift verdicts by run: drift1 16 claims: 11 IN-STEP, 5 DRIFTED, 0 CANNOT-TELL. No drift2 (the triage2 and drift2 bundle steps returned NONE at 09:14). Trial 4: drift1 14 + 2, drift2 12 + 3 + 1.
- Code faults filed: all 5 DRIFTED are "fix: code", the text stands. Filed as 2 tasks: 490 T99 (1 fault: the refusal text sends a fixture to CONFLICT_MARKERS_OK, where why.md says file_declares) and 495 T19 (4: each_git, exemption_reason, index_conflicted, staged_by); T99 was the 99th of 490's 100-task cap, so the second filing went to successor 495 (checked: both lines on refs/heads/staging tasks.md). Beside them, the builder filed T93-T96 (4 tasks) during the conversion, and the session filed two 495 tooling bugfix tasks (the entry a close-out writes breaks the format; procedure-close refusal) - not drift output.
- Drift fix round on the text by a builder: NONE needed. Builder agents in the close-out: 0; no `builder` agent type among the 32; no commit by a fix-round builder on docs/process/CONFLICT_MARKERS_NEVER_STAGED/ (its log: e85916d493, three verdict-apply format commits f2f993c2e5, 897e169fbc, 7fd692173f, then refs.json regenerations and others' work). Cost: 0 min, 0 turns, 0 tokens, against trial 4's 22.2 min, 45 turns, 2,647,834 tokens (T84 + T88: 7 agents).
  The nearest cost here is the entry that names the code-to-follow decision (the "naming"): 3 agents, 1.3 min, 9 turns, 121,451 tokens, of which the two that stopped on that entry's own format faults are 0.87 min, 6 turns, 81,432 tokens; plus the main session's hand fixing (not measured; 9.2 min of wall between the agents). The filing steps for the 5 code faults: 4 agents, 2.0 min, 87,745 tokens.

## 6. 494 T61's format check of trial 4's decision: 12 findings, where each quoted passage came from

Text compared: the trial 4 last format run is format3, bundle /diagram/.git/l7r-process-format/20261219T014521Z (0 findings, 490-T81-format3.md). Its files.json for BUILDER_TREES_FROM_POOL equals `git show 4bed0fa8c0:` of CLAUDE.md, why.md and history.md byte for byte (checked), so "the text trial 4 passed" = commit 4bed0fa8c0 (format fix round 2 applied). Each quote was searched in each commit of `git log docs/process/BUILDER_TREES_FROM_POOL/` after 90f2e86c04, whitespace collapsed (line wraps ignored), CLAUDE.md + why.md + history.md; the first commit holding it is named. Commits: cd9d5727f4 = 490 T84 (the T81 drift fix round, builder), d6c79a954c = 490 T88 (the naming round, builder), 23fd655caf = 494 T61.

| # | finding (check, where) | verdict on the quote |
|---|---|---|
| 1 | decisions_weighed, history.md T88 entry "490 T86's commit 33857db58a names the rollback at both sites..." | WRITTEN AFTER by the close-out: d6c79a954c (490 T88) |
| 2 | decisions_weighed, T84 entry Reopens "490 T83's fix or 490 T85's." | WRITTEN AFTER by the close-out: cd9d5727f4 (490 T84) |
| 3 | decisions_weighed, T88 "A pool tree removed by its bare name" Taken/Reopens ("filed as 490 T89." and "490 T89's fix.") | WRITTEN AFTER by the close-out: d6c79a954c (490 T88) |
| 4 | behavior_named, why.md "the pool drops every tree past its count" | WRITTEN BY 494 T61: 23fd655caf |
| 5 | behavior_named, why.md "it removes the trees that move made" (the rollback paragraph) | WRITTEN AFTER by the close-out: cd9d5727f4 (490 T84) |
| 6 | no_duplication, why.md "two of which were then dropped by hand, leaving 43 GB free" | WRITTEN BY 494 T61: 23fd655caf |
| 7 | task_share_thresholds, history.md 494 T61 entry "followed by a `make` line within the hour on more than a few days of a week" | WRITTEN BY 494 T61: 23fd655caf |
| 8 | quantities_stated, why.md "the pool drops every tree past its count (the count `make builders-set` records, ...)" | WRITTEN BY 494 T61: 23fd655caf |
| 9 | quantities_stated, why.md "stopped at the disk floor, 14.0 GB free of the 15 asked" | WRITTEN BY 494 T61: 23fd655caf |
| 10 | history_on_change, why.md "The coordinator's it always refuses, as held, and the release that refusal names is refused too, the coordinator's word being reserved" | STOOD word for word in the text trial 4's last format run passed (in the 014521Z files.json and 4bed0fa8c0; first in 5f33da5f4a, the facts-1 fix round) |
| 11 | rules_testable, why.md "Two spellings pass, each an accepted limit." | STOOD word for word in the same text (bundle files.json; first in 5f33da5f4a) |
| 12 | why_no_ids, why.md "(463 plan, step 7's rollback)" | WRITTEN AFTER by the close-out: cd9d5727f4 (490 T84) |

Counts: stood 2 (#10, #11); written after that run by the close-out 5 (cd9d5727f4: #2, #5, #12; d6c79a954c: #1, #3); written by 494 T61 (23fd655caf) 5 (#4, #6, #7, #8, #9). 2 + 5 + 5 = 12.
Limits: "written after by the close-out" names the fix-round commits of T84/T88 (builders under the close-out); a quote is judged by its text only, not whether the finding would have been ruled the same on the older text. For #10 and #11 the quoted passage stood (for #11 the finding's reason rests on the bare-name entry and 490 T89, which first appear in d6c79a954c, so it is a finding on newer text around a passage that stood, not a format3 miss), but the 494 T61 run is a later format run with a later rubric/text around it; whether format3 would have ruled them BROKEN is NOT FOUND.

## Could not measure
- Compile and test minutes inside the builder's 13.1-min builder-checks run (the log has no timestamps; no wait lines in it).
- The main session's turns, tokens and the minutes of its hand fixes (left out as told; only the wall gaps between agents are given).
- Whether format3 would have ruled #10 and #11 of section 6 BROKEN (it was not asked the rubric of the later run).
- Run 20261219T090240Z, which the record agent's refusal names as the newest process-format bundle: not in /diagram/.git/l7r-process-format/ (no directory of that name), no verdict file; which run made it NOT FOUND.
- The ledger and figures steps of the close-out workflow: never reached (the record agent stopped); no agents for them exist.
