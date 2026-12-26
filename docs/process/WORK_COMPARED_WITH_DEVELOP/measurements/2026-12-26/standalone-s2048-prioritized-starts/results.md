# Where prioritized tasks started, and whether `develop` held their line (S2048)

2026-12-26. **Answer**: of the 10 standalone tasks taken from 17:00Z to 21:35Z while among the first 8 of `make prioritize`, 9 had their line on
`develop`, and 6 of those had no other reason to start at `staging`.

| taken | task | line on `develop` | another reason |
|---|---|---|---|
| 18:58:26 | S1950 | yes | names S1949, handed in on `staging` alone |
| 19:51:00 | S2019 | yes | names 47f78b9727, which `develop` lacked |
| 20:48:30 | S2032 | yes | none |
| 20:52:22 | S2037 | yes | names S1177, S1216, S1237 and S2023, on `staging` alone |
| 20:54:50 | S2038 | yes | none |
| 21:03:02 | S1419 | yes | none |
| 21:06:46 | S2033 | yes | none |
| 21:17:20 | S2036 | yes | none |
| 21:32:37 | S2045 | no | |
| 21:33:08 | S2034 | yes | none |

## How

`/diagram/.git/builder-pool.log`: each `take` line's task, looked up in the first 8 names of `was` on the next `priority` line, which is the list
as it stood. `develop` and `staging` at that time by their reflogs (`git rev-parse "develop@{<utc>}"`); the line is there where
`specs/open/standalone-tasks/<id>.md` is. Another reason: a task or commit the title names, in `git log <develop>..<staging>` by its subject, or
no ancestor of `develop`. The titles were read as they stand today. 529 T13, a feature's task taken at 18:00Z, was not asked. That the 6 did
start at `staging` is read from the rule as it stood, not from a log: the pool's log does not say where a tree starts.
