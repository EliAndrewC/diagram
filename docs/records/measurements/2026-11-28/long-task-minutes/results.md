# Where the long tasks' minutes go (measured 2026-11-28, from the record, no new build)

The question: the floor of a task is 6 to 9 builder minutes (`dev/measurements/2026-11-28/small-task-floor/results.md`), and it is
not where the evening went. So where do the LONG tasks' minutes go, and which of it is avoidable?

Sources: each builder's own transcript under `/home/agent/.claude/projects/-diagram/c6fd72d1-ab6c-4736-b723-0697a1f5ca51/subagents/`
(25 builders), the reviewers' transcripts beside them, the lane's log (`.git/l7r-lane/lane.jsonl` of the clone), `git log` of the
clone, and `tt.txt` (`make task-time SINCE=6h`). Scripts, in `long/` beside this file: `lib.py` (the floor record's walker, any
transcript), `walk.py` (a RULE-BASED step classifier and the events), `checks.py`, `reviews.py`, `lane.py`, `main.py`, `index.py`,
`tables.py`; `tables.md` holds every table whole, `tasks.json` the builder list. Nothing was built or tested. One side effect: a
`git fetch` in the clone (remote-tracking refs only; no tracked file changed).

## Parts

This file is split by its own headings into 2 parts, each within the 20,000-byte bar (484 T05); a section is read in the part that holds it:

- [part-1.md](results/part-1.md): What every figure here is a figure OF; The sample, and what it cannot show; 1. Each task: builder clock by step (minutes; all its builders summed); 2. Each task: builders, why each new one, the gaps, the size
- [part-2.md](results/part-2.md): 3. Across them: what scales with the task, and what is avoidable; 4. The ranked changes (minutes these nine tasks would have saved; ranges; they overlap - do not add them); Not established here
