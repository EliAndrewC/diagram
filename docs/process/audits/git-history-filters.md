---
kind: declined
title: a step of our own that writes the history index's filters again
for: S147, which asked for the changed-path filters in the shared repository's commit graph to be written where it is packed and kept written; without them the log of a folder or a file reads the changed files of every commit (S1573)
measured: 2026-12-25
measurement: specs/open/standalone-tasks/measurements/2026-12-25/standalone-s1573-git-processes/results.md - written once by hand, the filters stood after git gc, git gc --auto, git maintenance run --auto, its commit-graph task, a fetch that writes the index and a plain git commit-graph write (git 2.53), and no tool of ours writes the index; a folder's or file's log took 0.07 to 0.10 s in place of 0.23 to 0.95 s
command: bash specs/open/standalone-tasks/measurements/2026-12-25/standalone-s1573-git-processes/keep.sh, for whether git keeps them; grep -c BIDX on objects/info/commit-graph in the shared git directory, for whether they stand
falsifier: the shared repository's index found without its filters though nobody deleted it or cloned the repository anew
threshold: one such find
cost: none: nothing built. After a new clone, git commit-graph write --reachable --changed-paths is run once by hand
last-audited: 2026-12-25
cadence-days: 30
---

The same record counts which of our tools start the most git processes. What it found to mend is filed: S1603 to S1607, beside S1551.
