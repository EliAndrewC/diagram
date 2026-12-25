# Principles XV, "Keep Going", and XVI, "Build What Was Asked": the rows

Load this file when: you need the ruling on a rule of either principle. How a rule was ruled, and the clauses holding none:
[the unit's head file](../d-defects-and-fidelity.md). In the tables:

- **part-1** is `docs/process/spec-kit-and-reviews/part-1.md`, its section "The spec-kit doctrine in full".
- **the contract** is `.claude/agents/spec-fidelity.md`; a clause it alone holds is `enforced` where the push refuses a spec with
  no verdict from it (`SPEC_REVIEWED_BEFORE_BUILD`), as unit c rules.

## Principle XV

| id | lines | the rule | ruling | ground, or home |
|---|---|---|---|---|
| XV-01a | 2060-2062 | a session does not stop with its feature's work open and nothing running | enforced | `SESSION_SET_DOWN_CHECKED`: such a session "is told to go on or set the feature down"; a dispatched builder by `BUILDER_STOPS_READY_TO_LAND` |
| XV-01b | 2060-2062 | where one avenue is blocked, the parts that are not are worked | wanted | Home: part-1, "THE GM STARTS WORK AND LEAVES"; stands there. T11, 2026-12-19: stands in the home named, unchanged. |
| XV-02a | 2064-2067 | the only reason to stop and ask is a belief, on evidence, that the thing cannot be done; not that it is hard, long, or open to several ways | wanted | Home: part-1; stands there, without what is not a reason. T11, 2026-12-19: stands in `docs/process/spec-kit-and-reviews/part-1.md`, "THE GM STARTS WORK AND LEAVES". |
| XV-02b | 2067-2069 | where "fix it and make it work" is among the choices it is the answer, and is not put to the GM (GM 2026-08-23) | enforced | `GM_ESCALATIONS_FILTERED`: "A required fix is never put to the GM". His words of 2026-08-23 stand in no other file: see below. T11, 2026-12-19: his words stand in `docs/gm-rulings/part-12.md`, "THE GM STARTS WORK AND LEAVES (2026-08-23)". |
| XV-03 | 2073-2075 | persistence gives no leave to reach for access, systems or actions not granted | wanted | Home: part-1; stands there ("never a license to exceed ordinary authorized work"). T11, 2026-12-19: stands in `docs/process/spec-kit-and-reviews/part-1.md`, "THE GM STARTS WORK AND LEAVES", its last clause added. |
| XV-04 | 2076-2083 | it means progress, not changes: when stuck, the next step is a measurement, not another speculative edit | wanted | Home: part-1; stands there. `docs/process/approach-checklist.md`, part B item 7, asks it where that checklist binds. T11, 2026-12-19: stands in the home named, unchanged. |
| XV-05 | 2085-2088 | a question is for doubt about what is wanted, where a wrong guess is dear to undo; never for difficulty in doing it | wanted | Home: part-1, "Stop-and-ask calculus"; stands there. T11, 2026-12-19: stands in the home named, unchanged. |
| XV-06 | 2090-2093 | a regression that cannot be pushed redirects the session's work and does not end it | wanted | Home: part-2 of the same document, its three exits, which say "STOP and say so" and lack this. T11, 2026-12-19: stands in `docs/process/spec-kit-and-reviews/part-2.md`, "NO KNOWN REGRESSIONS". |
| XV-07 | 2095-2097 | a `/goal` means go on until it is met or shown impossible, and a report of progress is no stop | dropped | what it asks is XV-01 and XV-02. No document of ours gives `/goal` a rule, and none was found that needs one. T08, 2026-12-19: stays dropped, on this ground. |

## Principle XVI

| id | lines | the rule | ruling | ground, or home |
|---|---|---|---|---|
| XVI-01 | 2101-2104, 2185-2186 | asked for X, build X, not "X except where Y"; a good argument for an exception is no evidence it is wanted | wanted | Home: part-1, "DO THE LITERAL THING"; stands there, the last clause as "exceptions are presumed wrong". T11, 2026-12-19: stands in `docs/process/spec-kit-and-reviews/part-1.md`, "DO THE LITERAL THING", its last clause added. |
| XVI-02a | 2106-2110 | an exception written into a spec or a plan is ruled on by an independent agent, never by its author | enforced | `SPEC_REVIEWED_BEFORE_BUILD`; `PLAN_REVIEWED_BEFORE_TICK.tick_held`. The contract's MODE 2 and MODE 4 look for the exceptions the author did not label |
| XVI-02b | 2106-2110 | so is one a session would make anywhere else, with the GM's request given verbatim | wanted | Home: part-1; stands there. The contract's MODE 1 is the check, and nothing makes a session ask it. T11, 2026-12-19: stands in the home named, unchanged. |
| XVI-03 | 2110-2112 | an exception allowed is raised with the GM once the work works, not before; one refused, the literal thing is built | wanted | Home: part-1; stands there. T11, 2026-12-19: stands in the home named, unchanged. |
| XVI-04a | 2114-2115 | a spec is reviewed against the GM's words by an independent agent, or its work does not land | enforced | `SPEC_REVIEWED_BEFORE_BUILD`: "the shipping refuses work whose spec review is missing"; `scripts/gates/review-gate.sh`, its first part |
| XVI-04b | 2114-2115 | and before implementation begins | wanted | Home: part-1; stands there. The gate is asked at the push, so nothing stops code written before the verdict. A trial is the exception the GM chose (the same decision). T11, 2026-12-19: stands in the home named, unchanged. |
| XVI-05 | 2115-2118 | the reviewer is given the request as written, not the plan or a paraphrase | enforced | the contract, MODE 2: "If the caller supplies only a plan, a summary, or a paraphrase, STOP and say so" |
| XVI-06 | 2118-2119 | its question: does the spec implement what was asked, and does it add anything that was not | enforced | the contract, MODE 2, questions 1 and 2 |
| XVI-07 | 2121-2123 | the review ends at the first clean verdict | wanted | Home: part-1, which lacks it. The contract tells the reviewer not to make up findings; nothing stops a session asking again. T11, 2026-12-19: stands in `docs/process/spec-kit-and-reviews/part-1.md`, "A SPEC IS REVIEWED AGAINST THE GM'S OWN WORDS". |
| XVI-08 | 2123-2126 | past five rounds the round arbiter rules, and its `accept` stands as the verdict (GM 2026-08-30, 2026-10-10) | enforced | `ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped`: "a spec review's 5"; `SPEC_ROUND_CAP` in `rust/guard/src/guards/review_round_hooks.rs`; `SPEC_VERDICT_READ_ONCE`: "an arbiter's ruling on the spec as it reads now" |
| XVI-09 | 2133-2138 | the cap ends a misunderstanding that repeats, not a review still finding smaller things; if features come to reach five, the drafting is at fault | wanted | Home: part-1; stands there ("Watch the number"). T11, 2026-12-19: stands in the home named, unchanged. |
| XVI-10a | 2140-2149 | an amendment of an accepted spec is reviewed again on five fresh rounds (GM 2026-09-12) | enforced | `LATER_ROUND_READS_DIFF`: the round within the pass, "restarting at a recovered FAITHFUL"; the same guard's `new_pass` |
| XVI-10b | 2149 | the amendment's rounds are numbered as their own series in the Review history | wanted | Home: part-1, which lacks it. The guard counts a pass in its own state, not in the spec. T11, 2026-12-19: stands in `docs/process/spec-kit-and-reviews/part-1.md`, "A SPEC IS REVIEWED AGAINST THE GM'S OWN WORDS". |
| XVI-11 | 2153-2157 | "This spec does more than was asked" is a finding like any other: revised and reviewed again, no stop of its own (GM 2026-08-24) | wanted | Home: part-1, which lacks it. T11, 2026-12-19: stands in `docs/process/spec-kit-and-reviews/part-1.md`, "A SPEC IS REVIEWED AGAINST THE GM'S OWN WORDS". |
| XVI-12 | 2178-2180 | the session goes on working while a review runs | wanted | Home: `docs/process/spec-kit-and-reviews/part-3.md`, which says it of the plan review ("Building may begin before the PLAN review returns"). For a spec's, work the review does not judge: XVI-04b keeps its implementation after the verdict. T11, 2026-12-19: stands in `docs/process/spec-kit-and-reviews/part-3.md`, beside the rule on the plan review, for any review. |
| XVI-13 | 2180-2181 | the GM is not asked to choose among options | wanted | Home: part-1; the same rule as XV-02a, and shares its home. T11, 2026-12-19: stands in `docs/process/spec-kit-and-reviews/part-1.md`, "THE GM STARTS WORK AND LEAVES". |
| XVI-14 | 1962-1963, 2126 | a round arbiter's ruling reaches the GM only as a `for_gm` question that `escalation-check` keeps | enforced | `GM_REVIEW_AFTER_LANDING`: "a ruling's prose handing him a decision without `for_gm` is refused"; `rust/gate/crates/arbiter/src/arbiter.rs`. It stands in Principle XIII too. Added by T07 |
| XVI-15 | 2107 | the agent that rules on an exception or a spec runs on Opus | enforced | `TIERS` in `rust/gate/crates/checks/src/checks/documents/agent_models.rs`, which pins `spec-fidelity` and `spec-fidelity-verify` to `opus`. The pin names no version (the text says Opus 5). Added by T07 |

## The words these rows quote

**XV-02b**, the GM 2026-08-23 (constitution lines 2055-2058), found in no other file, so T11 carries it though its row is `enforced`:

> it is bad for me to come back and find that you could have kept going but decided to just stop and ask what to do next. And if one of the options is actually, yes, go ahead and fix it and make it work, then that is always the option that I want.

**XVI-08**, the GM 2026-10-10: the words under XIII-17, in [regressions-and-defects.md](regressions-and-defects.md).

**XVI-10a**, the GM 2026-09-12, "That is intended for the initial creation of the spec": stands in `docs/gm-rulings/part-3.md`.
