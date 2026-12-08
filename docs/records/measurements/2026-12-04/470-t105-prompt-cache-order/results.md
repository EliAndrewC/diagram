# 470 T105: the prompt cache order of a headless launch, measured (2026-12-04)

The question (470 T105, under the GM's prompt-cache rule of 2026-12-04, `docs/process-decisions.md`): what does Claude Code put
before the stable text that varies per launch (working directory, worktree note, git status, date), which setting or flag turns
it off or moves it, and what does each change do to a launch's first-request `cache_read`.

Claude Code 2.1.333, model claude-opus-5-5, all prefixes on the 1-hour TTL. Every figure is TOKENS of the launch's first API
request (`usage` of its first `assistant` message in `--output-format stream-json`). Per-launch rows: `usage.tsv`.

## How the launches were made

- `launch.sh LABEL CWD [flags]`: one `claude -p "Reply with the single word OK. (<random nonce>)" --permission-mode
  bypassPermissions --output-format stream-json --verbose --max-turns 1 --no-session-persistence [flags]` run in `CWD`. The
  nonce stands for the brief: per-launch text in the prompt, as every real brief is.
- `proxy.py PORT OUTDIR`: a pass-through to api.anthropic.com that saves each `/v1/messages` body, used with
  `ANTHROPIC_BASE_URL=http://127.0.0.1:PORT` to read the request's block order and cache breakpoints (launches p1, p2, q1, x1, y1,
  z1; the proxy changes the cache figures of its own launches, so no proxied launch is used as a figure below).
- A pair is a launch in `/diagram/.worktrees/coordinator`, then the same shape in `/diagram/.worktrees/b3`: the second
  launch's read is what a launch in another tree reads from the first. Launches from a subdirectory (`b3/dev`, `b3/specs`) load
  no project settings, so they were used for structure and for the two declines below (corrections 1 and 2, the d and f
  launches, each compared only with launches of the same kind), never for a figure of the levers' table; neither decline was
  re-run at a pool tree root.

## What the request holds, in order (read from the saved bodies)

| position | block | varies per launch | cache breakpoint after it |
|---|---|---|---|
| 1 | tools (13 at a pool tree root, deferred tools named later) | no | - |
| 2 | system: billing header, identity line, the static prompt (~5k chars); `--append-system-prompt` text lands at its END | no | YES (1h) |
| 3 | user: CLAUDE.md block (at a pool tree root: ONLY `~/.claude/CLAUDE.md`, 5,967 chars) | no | - |
| 4 | user: context block - userEmail, **gitStatus** (1,384 chars) | per commit | - |
| 5 | user: attribution reminder (580 chars) | no | - |
| 6 | user: **the prompt (the brief)** | YES | - |
| 7 | system-role message: `# Environment` (**working directory**, worktree note, platform, date) 3.2k chars, agent types 11.4k, MCP instructions 2.0k, skills list 20.5k, advisor 2.0k - 39,138 chars | cwd | - |
| 8 | deferred tool additions (the claude.ai MCP connectors) | no | YES (1h, the last) |

So the only cache point a launch can share with another is the end of the system prompt (2); everything from 3 on is written
fresh by every launch, whatever it holds. Three corrections to the task line follow from this:

1. **The working directory is NOT early.** It sits in the system-role message after the brief (7). Measured: two launches in the
   SAME directory read the same as two in different directories (d1/d2/d3: 12,967 each, all subdirectory launches, `b3/dev`
   and `b3/specs`). Launching from one fixed directory buys nothing.
2. **`--exclude-dynamic-system-prompt-sections`** (the one flag for this) only moves ~300 tokens of session guidance out of the
   system prompt in this version, so a launch reads LESS: 12,672 against 12,967 (f2/f3 against d2/d3, all subdirectory launches). Declined.
3. **The order inside the brief does not matter** for a headless launch: no cache point falls inside the prompt, so fixed
   brief text ahead of task lines is still written every launch. Only text moved INTO the system prompt (2) is read.

Also found: **a headless launch at a pool tree root gets NO project CLAUDE.md** - the project's `claudeMdExcludes` drops the
tree's own (`/diagram/.worktrees/*/CLAUDE.md`) and `/diagram/CLAUDE.md` is not loaded from a worktree (y1's body: one
`Contents of /home/agent/.claude/CLAUDE.md`, nothing else). The ~20k a builder writes is therefore NOT both CLAUDE.md files
(the baseline's reading): it is the user CLAUDE.md (~1.5k), git status and attribution (~0.5k), the brief, and the ~10k
environment message (7).

## The levers, measured (second launch of each pair, in b3)

| shape | flags | first read | first create | weighted cost (read x0.1 + create x2) | against today |
|---|---|---|---|---|---|
| builder today (r2) | none | 12,967 | 18,899 | 39,095 | - |
| builder, user CLAUDE.md moved into the system prompt (g2) | `--settings '{"claudeMdExcludes":["/home/agent/.claude/CLAUDE.md",...]}' --append-system-prompt-file <that block>` | 15,228 | 16,758 | 35,039 | -10% |
| builder, moved + trimmed (h2) | the above + `--disable-slash-commands --strict-mcp-config` | 20,844 | 8,126 | 18,336 | **-53%** |
| tier-cycle today (r6) | `--agent tier-cycle` | 7,437 | 10,689 | 22,122 | - |
| tier-cycle, both CLAUDE.md files appended (r8) | `--agent tier-cycle` + a 28,046-char append | 17,917 | 8,437 | 18,666 | -16% |
| tier-cycle, the same + trimmed (r12) | the above + `--disable-slash-commands --strict-mcp-config` | 17,917 | 7,584 | 16,960 | -23% |

The weights are the API's cache prices against base input: a 1-hour write 2x, a read 0.1x. A cold first launch of a new shape
in the hour pays the system prompt's write once (r3: 28,531 created against r1's 19,063).

- The trim removes the skills list (20.5k chars) and the claude.ai MCP connectors and their instructions from the environment
  message: 39,138 chars to 16,118 (z1's body). With no deferred tools, the agent list moves into the Agent tool's definition
  (tools 31k to 47k chars), which is BEFORE the cache point - so h2 also reads ~5.6k more than g2.
- r8/r12 appended `/diagram/CLAUDE.md` too, which a tier-cycle launch does not load today, so their read figures overstate a
  user-CLAUDE.md-only move; the create figures show it (10,689 to 8,437, -2,252, the user CLAUDE.md block) and the trim's part in
  that shape (-853; an agent launch lists fewer skills).
- Git status: the context block is 1,384 chars (~350 tokens) after the cache point; turning it off saves at most ~700 weighted
  units a launch (<2%). Not pursued.
- In-session subagents (the Agent tool, this session's dispatch) take no launch flags: their prefix is Claude Code's, changed only
  by the agent definition chosen - 470 T103's lever, not priced here.

## Also measured: a headless launch is held ~5 minutes at its end

Every launch from a pool tree ROOT ran 301-362 s for a ~1 s API time (`result_duration_ms` against `api_duration_ms`,
`usage.tsv`); the stream shows a `Stop` hook heartbeating to 300 s. Launches from a subdirectory (no project settings, the user
hooks still loaded) ended in 1.2-8 s. So a PROJECT Stop hook holds each headless process ~300 s after its last word. Filed.

## Daily scale (from the baseline, scratchpad cache-headless-vs-subagent.md)

2026-12-03 had 18 headless builder launches and 30 headless tier-cycle launches. At the measured first-request savings
(builder -20,759 weighted, tier-cycle about -5,100), that is ~374k + ~153k = ~0.53M weighted base-input tokens a day, before
any later request of a launch (whose reads also shrink by the trimmed environment message, at 0.1x).
