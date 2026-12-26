---
kind: adopted
title: the merge-stop count - every merge stop of a span by file and cause (stops.sh), the measure the fixes 477 T588-T593 are judged by
for: the GM, `F477/request/02-2026-12-12-a-priority-the-tools-carry.md`, "2026-12-15: what causes our merge conflicts (477 T577)"
measured: 2026-12-16
first-audit: a day after the last of 477 T588, T590 and T591 lands, stops.sh over that day beside 2026-12-15's figures
measurement: docs/process/FILING_REPLAYED_NEVER_MERGED/measurements/2026-12-15/477-t577-merge-stops/results.md - 2026-12-15: 27 merge episodes; plan and tasks roll-overs made on both sides were 12 of them and 82% of the coordinator's merge tokens (43.9M of 53.8M cache-read; 66 of its 93 messages, 15.2 of 21.6 min); code edited by two pieces of work 6 (two integrate repairs); criss-cross merges in the coordinator's clone 4 episodes (7 stops); generated files 4; the comment sweep 3; the runner refused a tree on a merge for 4 tasks (6.1 min); 20 hand merges, one of which lost a file
command: A=<ISO UTC> B=<ISO UTC> bash docs/process/FILING_REPLAYED_NEVER_MERGED/measurements/2026-12-15/477-t577-merge-stops/stops.sh
falsifier: after T588 and T591 land, a day of the same work still shows a roll-over or criss-cross stop
threshold: one roll-over or criss-cross episode in a day (GUESS)
cost: one run of stops.sh (minutes) and a hand classification of each stop
last-audited: never
cadence-days: 14
---
<!-- PROCESS: FILING_REPLAYED_NEVER_MERGED.own_commits_replayed -->
477 T577 counted every merge stop of 2026-12-15 - file-staged's STOPPED lines, the sync-in stops, the runner's handout
refusals, the builders' hand-in carry stops, the coordinator's hand merges and the lane's take-main and eject-revert conflicts -
by file and by cause, and proposed a structural fix for each top cause, filed as 477 T588 (roll-overs by one writer), T589 (one
file per plan section and task line), T590 (overlapping code held apart at handout), T591 (file-staged without a merge in the
clone), T592 (a carry rule for the claims indexes) and T593 (a sweep on a drained pool).
