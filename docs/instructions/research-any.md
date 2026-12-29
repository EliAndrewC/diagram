<!-- page-load: kind=check -->
# A research session with no brief of its own

You stand in a pages tree, `/diagram/.worktrees/pages<N>`. Read `research/CLAUDE.md` and what it names for the work below. Where the last line
of this file opens `YOUR WORK:`, that is your work. Otherwise choose it yourself, the first of these that there is. Stop after ONE item.

1. FINISHED WORK NOT ON STAGING IN THIS TREE: commits or changed files of an earlier session (`git log refs/heads/staging..HEAD`, `git
   status`). Merge staging in, finish what its last handoff or checks file says is left, and commit; then, where that completes the queues
   of a GitHub issue, draft the reply (below).
2. AN OPEN RESEARCH TASK: `git grep -hE "^- \[ \] .*docs/map" refs/heads/staging -- specs`, and the
   tasks with a file of their own, `git grep -lE "^kind: docs/map" refs/heads/staging -- specs/open` (one under `closed/` is done; its header's
   `waits-on:` is its waits; `S<n>` is written `standalone S<n>` in the record below). The first that is free, in this order: a reply or
   follow-up whose queues are done, a correction, a queue, a feature's close. FREE is: its waits are met, no hold of `make pool-hold` names
   it or its category, it is no drawing or engine task (the GM holds those), and no line of `/diagram/.git/karo-lane/research-taken.txt` names it with a tree
   where a session stands or work is unfiled. Take it before you start: `flock /diagram/.git/karo-lane/research-taken.lock -c 'echo "<feature>
   <T> <your tree> $(date -u +%FT%TZ)" >> /diagram/.git/karo-lane/research-taken.txt'`, then read the file again: where two lines name one
   task, the first has it. A task `YOUR WORK` names is taken for you already, and an
   open one a line names with your own tree is your work, taken as you were started: do that first.
3. NOTHING FREE: write `NOTHING LEFT` to your report, with a line for each open research task saying why it is not free. Do nothing else.

Doing it:

- A task that staging holds done already is ticked with the commit that shows it, and that is your item.
- Before the last commit: `make record`, `make money-candidates CHECK=1`, `make question-sizes`, `make record-owed`, and the owed checks on
  what you changed, by this repository's agents, at most three at once. A round past its cap is not run again and goes to no arbiter: mend
  its open findings against the source and name the page.
- Tick the task as its feature's done ones are, and commit. `make tick` does not take a standalone task, `S<n>`, yet (S1759): add
  `verify: <what was verified>` to its file's header and `git mv` the file to `specs/closed/standalone-tasks/`. The end of your session files this tree onto staging; do not push.
- A page image you rely on is cited by its one frame, `https://dl.ndl.go.jp/pid/<work>/1/<frame>`: `make archive URL=` then archives the
  frame's picture. A picture the archive cannot take (its row says `partial`: a whole work, an archive.org page, a crop read closer) is
  copied to `/diagram/.git/karo-handoffs/kept/sources/<registry key>/`.
- A reply to an issue is drafted to `/diagram/.git/karo-handoffs/replies/<issue>.md`, each figure read off the page: an opening paragraph
  (what is answered, the coins, what the verdicts mean), then a heading for each question, `Page: <full path>` under it, and a bullet for each
  figure with its verdict, place and date. Post nothing to GitHub: the coordinating session does.
  What the issue holds already is in `/diagram/.git/karo-handoffs/replies/posted/<issue>.txt`: read it first, draft only what it lacks or has
  wrong, and where that is nothing, draft nothing and give no `GITHUB:` line.
- While research is put off (`make switches`), search the internet for no new source: take no task whose `research:` names `sources`; where
  it is put off as you do one, end the page you are on and hand it in. Work on the record, its archive and the sources cited there goes on.
- Memory is short: one archive search at a time, none by meaning, no l7r-embed started by you. No polling loops. Never stop a process you did
  not start; no pkill. No history rewritten, no git stash. No personal or project details in a request to an outside site. Research never
  runs on an API key.

LAST: `/diagram/.git/karo-reports/research-<your tree>.md`, written over: a line for your item (`DONE <commit>` or `LEFT <why>`), then, only
where an issue's reader should hear something, a line `GITHUB: <issue> <the draft's path>`. Under 250 words.
