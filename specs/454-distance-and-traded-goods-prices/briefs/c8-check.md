<!-- page-load: kind=check -->
# Brief - feature 454, session C8: translation-check of the four units 454 T15 surfaced

You are a FRESH session for one part of one feature. This brief is the whole of what you need. Work in this tree (`/diagram/.worktrees/pages`, the pages tree); the research record's `CLAUDE.md` applies to you above all.

**What moved.** Nothing new was written. Builder task 454 T15 (commit 7dbec48831) fixed `make translation-owed`: a translated pair whose note changed after its translation-check answered it is now owed, though the merge base already holds the change. Batch lane-292's record gate then named four unanswered units, older debt, and the round arbiter ruled (`ask:lane-292-record-gate`, specs/477-lane-builder-followups/arbiter.jsonl): answer them through a page session at develop's content, and do not waive them. Your units are these four, one pair each:
- `translation-check:0018#wuhurec-wanchun-5` (Chinese; Shen Kuo's Wanchun polder, 1061)
- `translation-check:0093#netease-pingyao-yamen` (Chinese; the Shenming pavilion and the li head)
- `translation-check:0357#kibe-1999-hagi-kaimai-unchin-5` (Japanese; the Meiwa 1 shipping law)
- `translation-check:0358#matsuura-2010-qing-junk-shipping-3` (Japanese; the Chefoo visits, 1882 and 1891)

Their notes are byte-identical on main, develop and this tree's HEAD as of 2026-12-07, so this tree's content is develop's for them.

**Not yours:** any other unit `make record-owed` names, and any page edit beyond a translation-check's own finding on these four pairs.

## Without T15 in this tree: the `L7R_GATE_TOOLS=1` prefix

This tree's own gate build has no T15 until a sync brings it (`git -C /diagram/.worktrees/pages merge-base --is-ancestor 7dbec48831 HEAD` fails while it is missing). Without T15, `make record-owed` owes none of the four, `make check-bundle Q=<n> FOR=translation-check` is refused as owing nothing, and `NOT_OWED_OK=` does not help: such a bundle carries no translation-check `unit:` line and its `translations.txt` lists no pair, so `make record-checked BUNDLE=` answers nothing.

So prefix these five commands, and only these, with `L7R_GATE_TOOLS=1`: `make record-owed`, `make translation-owed`, `make check-bundle`, `make record-checked` and `make arbiter-bundle`. The prefix runs the account's shared gate build of develop's tip, which holds T15, against this tree. The answers go to the clone's one store (`/diagram/.git/record-checks`), which the lane's record gate reads. Every other command runs without the prefix. Once T15 is in this tree the prefix changes nothing.

Before any dispatch, `L7R_GATE_TOOLS=1 make record-owed` must name the four units above as unanswered. If it names none of them, the shared build is not in use (the tools switch is off, or develop's build failed): stop and report that, and do not build a `NOT_OWED_OK` bundle.

## The procedure (check, apply)

1. Build one bundle a question with `L7R_GATE_TOOLS=1 make check-bundle Q=<n> FOR=translation-check` for 0018, 0093, 0357 and 0358. Each MANIFEST carries a `unit:` line for each unit, and `translations.txt` its pairs. The 0357 bundle also carries `canpan-bezaisen-booklet-4`, and the 0358 bundle carries `liu-jin-shanghai-shachuan-2` (two pairs) and `matsuura-1988-ningbo-minchuan`. Those three are already answered (C7, specs/454-distance-and-traded-goods-prices/briefs/c7-checks.md), so tell each agent to rule on your unit's pair and to rule on the others only as a re-read at the words C7 answered. Tested 2026-12-07 in a builder tree: the four bundles held 1, 1, 2 and 4 pairs.
2. Check the round cap before you dispatch. The bundles' `earlier/` folders hold 2 earlier translation-check rounds on 0018, 3 each on 0093 and 0357, and rounds 2 to 4 on 0358. So this is round 3 or later for each, and a third round goes to the round arbiter first: `L7R_GATE_TOOLS=1 make arbiter-bundle TRIGGER="round:translation-check|q:<n>@<round>"`. Where the arbiter has already ruled on a subject at a round (specs/454-distance-and-traded-goods-prices/arbiter.jsonl holds `q:0357@3` accept, and `q:0358@3` and `q:0358@4` continue), use the next round's trigger. If the dispatch guard names a different trigger, take its trigger. Ask that each ruling scope the round to the unit's own pair.
3. In ONE message, in the FOREGROUND, dispatch the four translation-check agents, each on its own bundle and naming its own MANIFEST.md. Four of one check go as ONE `check-wave` workflow.
4. Run `make apply-edits FROM=<each output_file>`. In one message, apply by hand only what it refuses or lists as `EDIT: none`. Where a translation changed, run `make record CHECK=1`, `make record`, `make glossary` and `make question-sizes` once, and commit each fix with a message opening `454: `. Answer each check with `L7R_GATE_TOOLS=1 make record-checked CHECK=translation-check RESULT="<its counts>" BUNDLE=<its bundle>`, and pass `REPLY=<its output file>` where the reply has findings. A translation you changed re-owes its unit: re-check it once (step 5).
5. Re-check once only what moved, under step 2's round rule. Do not push.
6. Append one line per check to `specs/454-distance-and-traded-goods-prices/briefs/c8-checks.md` with `make append`, then a last line `STILL OWED:` naming anything left. Include `L7R_GATE_TOOLS=1 make record-owed`'s count of units still unanswered. Your last message is one paragraph.
