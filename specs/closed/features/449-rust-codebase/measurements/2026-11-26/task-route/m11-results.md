# M11 - what the spec-kit task route adds over a direct tweak (measured 2026-11-26, read-only)

Tree: origin/main at 248d6f919f. Sources: the builders', reviewers' and coordinating session's transcripts
(~/.claude/projects/-diagram/c6fd72d1-.../), the session clone's event log (.git/l7r-events/451-*.jsonl),
`make task-time SINCE=72h` (the binary already built, L7R_GATE_STALE_OK=1; output m11-tt72.txt), git log on origin/main,
.git/land-tooling-steps.jsonl. Scripts: m11-decomp.py (+ m11-main.py), m11-timeline.py, m11-tt-small.py, m11-direct.py,
m11-direct-min.py.

## Parts

This file is split by its own headings into 2 parts, each within the 20,000-byte bar (484 T05); a section is read in the part that holds it:

- [part-1.md](m11-results/part-1.md): Selection; Conventions; The decomposition, medians over the 8 small tasks (ranges in Table 1); Findings; What the plan review caught (11 rounds on the 8 small tasks; 4 more on the wider three); The direct route as it exists (Tables 4 and 5); The estimated saving if a small task went direct; The risk given up; Not measurable from these records; Which categories the data would and would not support routing directly (options, not a recommendation); Table 1 - the decomposition per task (m11-decomp.py; its g row is the BUILDER only - the coordinator lands, see its own table at the end and the land runs listed in the summary table above)
- [part-2.md](m11-results/part-2.md): Table 2 - timeline (m11-timeline.py; the "filed" column is NOT MEASURED - only three tasks have a filing commit of their own, ignore it and its median); Table 3 - make task-time categories, the 8 small tasks (m11-tt-small.py); Table 4 - taskless commits on main since 2026-11-19 (m11-direct.py; the glossary .json rows are page-session data, not tweaks); Table 5 - the taskless tooling changes, minutes (m11-direct-min.py); The coordinator make land runs, each task own (from the main transcript): T252 0.8; T263 2.8; T267 2.9; T268 6.0; T269 1.9; T270 1.8 + 2.1 (the code, left out); T271 4.8; T272 3.3 + 1.3 (owed ledger row). The runs column of the coordinator table above also lists neighbors named in the same command.
