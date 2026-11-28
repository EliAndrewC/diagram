#!/usr/bin/env python3
"""461 T35 (FR-007): the size of the tasks LANDED in a make task-time window, from its own table "The landed tasks' size, counts,
turns and tokens" (451 T512): test and non-test lines (added + removed) a landed task; a bundle's lines stand on each of its tasks' rows,
as the tool prints them.
    python3 t35-window-size.py <task-time output> ..."""
import re, statistics as st, sys
q = lambda v, p: sorted(v)[min(len(v) - 1, int(p * len(v)))]
for f in sys.argv[1:]:
    rows, on, seen = [], False, set()
    for l in open(f, errors="replace"):
        if l.startswith("## The landed tasks' size"): on = True; continue
        if on and l.startswith("## "): break
        if on and l.startswith("| ") and not l.startswith("| task") and not l.startswith("|--"):
            c = [x.strip() for x in l.split("|")]
            m = [re.findall(r"\+(\d+) -(\d+)", c[i]) for i in (3, 4)]
            if not (m[0] and m[1]): continue
            key = (c[2], c[3], c[4])
            if "shared with" in c[2] and key in seen: continue
            seen.add(key)
            rows.append((sum(map(int, m[0][0])), sum(map(int, m[1][0]))))
    t = [r[0] for r in rows]; n = [r[1] for r in rows]
    print(f"{f.split('/')[-1]}: landed rows {len(rows)}; non-test lines median {st.median(n):.0f}, 25th-75th {q(n, .25)}-{q(n, .75)}, largest {max(n)}, sum {sum(n)}; test lines median {st.median(t):.0f}, 25th-75th {q(t, .25)}-{q(t, .75)}, largest {max(t)}, sum {sum(t)}")
