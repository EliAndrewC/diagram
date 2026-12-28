# S2676: why a first model call was cold (2026-12-28)

`python3 -I firstcalls.py 2026-12-27T21:00:00Z 2026-12-28T21:00:00Z` over this project's transcripts; the script's head says how it sorts a
cold call. A third argument, as `"rule-check (subagent)"`, lists that group's cold starts. A transcript names no opening, so `wave` is
judged by an opening as long, to 1%, beside one not yet answered, and `differs` by what is left.

| first calls | warm | wave | lapsed | differs |
|---|---|---|---|---|
| 1,298 in the day | 1,077 | 48 | 120 | 53 |

## The waves: 398,404 tokens written again

| agent and model | starts | wave | tokens written again |
|---|---|---|---|
| builder-step-check, Sonnet, headless | 75 | 20 | 162,129 |
| builder-step-check, Opus, headless | 66 | 21 | 141,759 |
| spec-fidelity, Sonnet, headless | 19 | 5 | 62,880 |
| builder, Haiku, headless | 8 | 1 | 28,448 |
| measure-reader, Sonnet, subagent | 32 | 1 | 3,188 |

- The first three are trials, 46 of the 48: 13 in `model-trial`'s case folders (S2582), 33 in tree b3 by S2625's own script. Six spec-fidelity runs of two cases started at
  18:14:28Z and each wrote about 12,580; the same cases' runs at 18:16:15Z read 22,214 and wrote none.
- The builders on Opus: 474 starts, none in a wave.

## The three kinds the task names, 17:00Z to 20:45Z, as subagents

| agent and model | starts | warm | lapsed | differs |
|---|---|---|---|---|
| spec-fidelity, Opus | 42 | 23 | 9 | 10 |
| rule-check, Sonnet and Opus | 30 | 19 | 8 | 3 |
| escalation-check, Opus | 5 | 1 | 3 | 1 |

- No wave among them. A subagent's cache lasts 5 minutes, and most cold starts had no start or call of their kind in that time.
- `differs`: the shared part spec-fidelity read back went from 9,905 to 9,800 to 9,698 tokens in the window, as three commits changed its agent file
  on `develop` (14:09, 14:23, 14:42 Eastern), and each pool tree holds the version it was cut from. That this explains every one is an
  inference: the text of a system prompt is in no transcript.
- Escalation-check's one warm start read 2,307 tokens, the tools alone, so by its opening it was cold too.

What `model-trial` writes with its runs held is not measured: the first look does it.
