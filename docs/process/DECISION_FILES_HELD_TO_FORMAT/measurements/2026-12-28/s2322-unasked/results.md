# Entries of `untested_by_design` that no citing code calls for (2026-12-28, S2322)

`python3 -I entries.py <tree>` reads every `docs/process/*/ident.json` of a tree and lists each entry whose tests all stand in files that
no code citing the decision reaches, by the rule S2312 gave the check.

| the tree | entries | that no citing code calls for | decisions holding one |
|---|---|---|---|
| `staging` at 253bf1c352, before | 2,208 | 193 | 61 |
| the same with those taken out | 2,015 | 0 | 0 |

`make builder-checks` over the 61 changed files then named no test left without a rule or an entry, so none of the 193 was needed. S2312
had counted some 190 by another way, the check itself before it passed them.

What the wait of S2312 asked: at 2026-12-28T10:00Z each of the ten builders' trees held stood on a commit that has e804d85a41, S2312's own
(`make builder-trees`, then `git merge-base --is-ancestor e804d85a41 HEAD` in each).

Bound: the script reads a citation by a pattern, not by the check's own reader; read more strictly, it lists the same entries.
