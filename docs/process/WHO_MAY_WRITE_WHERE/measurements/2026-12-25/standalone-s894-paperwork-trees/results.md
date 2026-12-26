# Paperwork trees: what they did to the session's waits (S894, for 477 T656)

Observed 2026-12-25, from the transcripts on disk and the trees standing at 18:53Z. The change, 477 T656, was committed 2026-12-18 07:17Z.
Before: 2026-12-12 13:00Z to that commit, 5.7 days. After: from it to 2026-12-25 18:42Z, 7.4 days. All times are UTC. The entry that rests on
this file: `docs/process/WHO_MAY_WRITE_WHERE/history.md`, "Paperwork trees measured in use".

## What it found

- **The session stopped holding work back for a document agent.** Before, its own words say so five times, 6 to 23 minutes each: three times
  its filings, twice the next close-out. After, the same search found none.
- **The agents moved over in steps.** All 155 of their commit calls before were made in the coordinator's tree; after, 115 of 472, the last
  on 2026-12-23 at 19:08. None since.
- **Lock collisions in the coordinator's tree did not fall: 3 before, 5 after.** Who collides changed. Those after are the session's own
  calls and the arbiter's, but for one agent that was still working there.
- **A tree takes 21.5 s to make at the median**, not the few seconds hoped for, and once took 296 s.
- **The session's drop is kept, with no Stop hook.** Half the drops came within a minute of the agent's last work. What it misses is a few
  trees never dropped, which the hourly sweep can take: filed as S1556.

## The waits

The session's holds, each from its own words to the filing or launch they waited for. The work named waited on each; builders ran beside.

| start | what waited | minutes |
|---|---|---|
| 12-12 19:15 | filing 477 T411, while a spec-cycle committed in the tree; a merge conflict took part of it | 23 |
| 12-16 10:28 | filing a fix, until a close-out ended | 14 |
| 12-16 10:52 | every filing, until a close-out ended | 16 |
| 12-16 11:04 | one close-out, until another freed the tree | 6 |
| 12-16 11:14 | the same, the other way round | 17 |

A sixth, on 12-16 at 11:48, is left out: its close-out then waited for another task. On 12-16 the session also said that moving the
tree while an agent worked lost commits; no such loss was found after.

| | before | after |
|---|---|---|
| document agents' `git commit` calls: coordinator's tree / own tree / another | 155 / 0 / 0 | 115 / 324 / 33 |
| close-out workflow launches by the main session: coordinator's tree / own / a pool tree | 16 / 0 / 0 | 1 / 27 / 4 |
| `index.lock` collisions in the coordinator's tree | 3 | 5 |
| of them, a document agent's call | 2 | 1 |
| refusals after 300 s at the tree's commit lock | 0 | 1 |
| the session's filing calls there, a day | 111 | 132 |
| of them sent to the background | 1% | 43% |
| foreground filing calls: median / 90th percentile, s | 19 / 87 | 26 / 115 |

- The collisions after: the session 12-22 16:00 and 12-24 14:26, the arbiter 12-23 17:36 and 12-24 22:21, and an agent preparing feature
  518 on 12-23 19:00. The one refusal at the commit lock was the arbiter's, 12-23 03:15, behind the session's own filing. One more
  `index.lock` collision was inside a paperwork tree (12-22 16:46); its other party is not known.
- No foreground filing of the session overlapped a document agent's filing in either window, so no wait at the commit lock between the
  two was seen. A wait shows only as a longer call: no log records one.
- The foreground times are not a before and after of paperwork trees. From 12-21 long filings are sent to the background (501 T30), and
  the machine's load was not matched.

## Making a tree

- **The checkout alone** (`trees.py`): 16 trees still standing, median 21.5 s, 13 of them under 34 s, the others 35, 81 and 296 s.
- **The whole call** (`count.py`'s input, `make paperwork-tree` alone in it): 11 calls, 4 to 53 s, median 27 s. The dispatch waits on it.
- One tree holds 449 MB.

## Dropping it

- 94 makes and 82 drops were seen. From the agent's last call to the drop, over 76 drops: median 0.6 minutes, 90th percentile 4.9, 3 over
  an hour. A tree's whole life: median 25 minutes, longest 7.6 hours.
- No drop was refused for unfiled work in what the transcripts show. A drop whose output was cut by its own command shows no answer.
- 16 trees stood at 18:53Z. Three were made that day. Of the other 13, 11 hold nothing `staging` lacks and 2 hold uncommitted paths
  (`judge-2` 2, `money-next` 1). The 11 are about 4.8 GB at the size of the one measured, on a disk with 72 GB free.
- A tree left standing refused the next of its name twice (`close-out-502-T57`, `spec-cycle-498`).
- The sweeps pass them all by: they leave out whatever stands under `.worktrees/`.

**The choice.** A Stop hook would speak at the end of the session's turns, each a turn's cost, to catch about one tree in eight; the
miss costs disk and, twice in a week, a name. The hourly sweep runs already and can ask the drop's own test. So: no hook, and the sweep.

## What this does not show

- The holds are found by a word search of the session's text, then read. One it never spoke of is missed, in both windows.
- The windows differ in more than the trees: more agents ran after, and filings moved to the background. The end of the holds fits the
  trees; the collision counts are too few to read a rate from.
- Calls made by a script that wrote its output elsewhere are not seen: four standing trees have no make in the transcripts.

## Method

`extract.py ~/.claude/projects 2026-12-12 calls.jsonl` takes every shell call that files, commits or names a paperwork tree, or whose result names
either lock (14,744 transcripts, 17,003 calls; one a dead link from November). `count.py calls.jsonl` prints `count.txt`: a call is in the
coordinator's tree where it runs there and names no other tree. `main.py` takes the session's text and dispatches, which were searched for
the holds. Lock messages that were only code being read were set aside by hand. `trees.py /diagram` prints `trees.txt`.
