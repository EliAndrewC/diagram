# Rulings that rested on a fact that did not hold (S2251, 2026-12-28)

**The question.** In RN-054 the round arbiter (`ask:lane-16-route`, 2026-11-29) kept filing on `main` because the session described
a path that the three tiers had closed that morning. Is that one case, or do more rulings rest on such a fact?

**Method.** `rulings.sh` gathers every ruling recorded from 2026-11-28 04:22 UTC to 2026-12-28 04:22 UTC: 771 (304 asks, 460 rounds,
7 others). All 771 were searched, by pattern, for words that take a ruling back or correct its ground. For the 103 that a later ruling
names, the list of pairs was read, then about 40 rulings of the pairs that looked like a second ask on one jam. The rest were not read
one by one, so the count is a floor: a wrong fact that nobody came back about is not in it. A command that does not exist, named by the
arbiter alone and offered by no question (`ask:tier-dcd61d460b-stuck`), is left out.

**Found: 8, the known one and 7 more.** Each is shown by a later ruling's or a later ask's own words.

| ruling | the fact it rested on | what was so | shown by |
|---|---|---|---|
| `ask:lane-16-route` | a brief needs the task line on `main` | the tiers had made `develop` the shared branch that morning | RN-054 |
| `ask:r324-handin-tools` | an escape can waive one push check | the hand-in has no such escape | `ask:r324-handin-tools-2` |
| `ask:promotion-stuck-route` | `make land-tooling` lands a lane-crate fix | it refuses that crate | `ask:promotion-stuck-route-2` |
| `ask:take-main-stall-1a64a0691d` | the session can file an integrate repair again | only the runners file one | `ask:take-main-no-refile-command` |
| `ask:r576-t653-deadlock` | a task can be briefed past the lane's reservation | the reservation has no escape | `ask:r576-land-from-ref` |
| `round:spec-fidelity\|plan:501-lane-builder-followups-8#T32@3` | the bundle's diff is all that changed | it left out the staged edits, one decision reversed among them | `ask:501-T32-third-plan-round` |
| `round:spec-fidelity\|plan:489-lane-builder-followups-2#T78@3` | the bundle shows T78's section and rounds | it was built in a tree without them; the ruling was voided and is not among the 771 | `ask:t78-ruling-on-wrong-tree` |
| `ask:IDLE_SESSION_RUNS_TESTS-drift` | the old decision agrees with the code | 136's D10, not in the bundle, says otherwise | `ask:IDLE_SESSION_RUNS_TESTS-drift-d10` |

The first five are facts the session stated or a route it offered; the last three are what the bundle showed or left out.

**Where the arbiter looked for itself, it caught them.** `ask:handouts-blocked-stray-test-commits` corrected two premises of its
question from git, and `ask:end-lane-648` one, though its instructions told it to read nothing in the repository.

**Decided.** More than one was found, so the line is in `.claude/agents/round-arbiter.md`, with leave to make those reads.
