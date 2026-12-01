# 462 T607: the 10 crates' coverage reds of bc20cd3231, re-measured

Measured 2026-12-01 in diagram-backlog-t269 at develop's tip 519e832548:
`l7r-gate.sh rust cover --crate` over core, land, lane, measure, pool, reviews, rustc, task, guard and guard/shared -
`rust-checks: cover clean on 10 crate(s)`, rc 0 (builds 233.7 s + 155.9 s, tests and reports 215.9 s).

Every line T607 names is reached; nothing was left to close, and no test was added. What reached them (commits after
bc20cd3231, all on develop):

| crate | lines T607 named | reached by |
|---|---|---|
| core | logs/tests.rs 144 | 09cee14358 (464 T43) |
| land | land.rs 776-787, backup.rs 103 134, branches.rs 99, branches/tests.rs 53 108 | 98910be929 (464 T41); land.rs's rest by 94976b7fd1 (464 T155) |
| lane | bisect/tests.rs 33, lane.rs 103, review.rs 322, review/tests.rs 181 | c6a8eed06f (464 T42), the rest (its T47) by 94976b7fd1 (464 T155) |
| measure | task_time/cross_tests.rs 285, handed.rs 128, tier_counts.rs 141 453, counts.rs 169 | 09cee14358 (464 T43); 94976b7fd1 (464 T155) |
| pool | cache/engine/tests.rs 212 | 09cee14358 (464 T43) |
| reviews | tier_review.rs 357 | 09cee14358 (464 T43) |
| rustc | changed.rs 68-69 | 09cee14358 (464 T43) |
| task | builder_brief/tests.rs 644 663 669, builder_queue/tests.rs 266 283, builder_tree/base.rs 57 106, builder_tree/check.rs 61 | 09cee14358 (464 T43); base.rs by 94976b7fd1 (464 T155) |
| guard | no_branch_hooks/tiers.rs 82-84 155 170 174, suite_tools/deps/own.rs 37 | 09cee14358 (464 T43); 94976b7fd1 (464 T155) |
| guard/shared | builder_queue/facts.rs 155, repairs/staged.rs 158, tiers/tests.rs 276 | 09cee14358 (464 T43); 94976b7fd1 (464 T155) |

The attribution is by the commits that touched each named file or its tests between bc20cd3231 and 519e832548
(`git log bc20cd3231..519e832548 -- <files>`); the clean run is what settles that the lines are reached.
