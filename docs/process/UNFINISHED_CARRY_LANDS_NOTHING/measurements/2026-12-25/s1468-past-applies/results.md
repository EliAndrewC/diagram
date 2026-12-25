# Past applies looked at for lost or doubled work, by kind of file (S1468, 2026-12-25)

**Asked**: which of the kinds of conflict that the hand-in, the filing and the taking of main resolve lost or doubled work.

**Population**: every carry the event log calls `resolved`, 2026-12-02T02:04Z to 2026-12-25T19:40Z: 2,333, of which 2,330 are the no-commit
form (a hand-in, a repair, an ejection) and 3 `make carry`. The log holds no row for the filing's replay or the taking of main, so
those two are judged by the same rules at work in the hand-in. Not sampled.

**Method**: `tally.py` sorts each conflicted path by kind. `check.py` reads the path at the parent, the base, the commit and the landed
commit, and lists each line of 20 characters or more that a side added and the result lacks (for `specs/`, that the feature's whole
folder lacks), and each that stands more often than on any side (in plans and task lists, headings and open boxes alone).
`archive.py` compares the archive indexes entry by entry. Each listed line was then read, save the open plan's part links and archive
notes, which are written anew. The scripts read their input from `/tmp`: the
rows of `src` `overlap`, `step` `carry`, `outcome` `resolved` in `.git/l7r-events/*.jsonl`.

**Compared on the landed commit itself** (a child of the apply's base with the commit's own subject):

| kind | merges | lost or doubled |
|---|---|---|
| task list, lines both sides added | 347 | 0 |
| task list, a line both sides changed | 67 | **1 lost**, its cause mended since; 2 more edits, of a box the other side had closed, were dropped as the rule says (477 T279, 499 T94) |
| plan, by section | 405 | 0 |
| archive index and parts | 276 | 0 in the 122 `index.json` compared by entry |
| an ident's `refs.json`, regenerated | 49 | 0 |
| the make page, regenerated | 3 | 0 |
| request, dated sections both added | 10 | 0 |
| `.jsonl`, by record | 7 | 0 |
| prose both sides changed, by words | 26 | **1 lost** |
| whole blocks both added at one place | 7 | 0 |
| `ident.json` | 1 | 0 |

**The task line**: 494 T83 (7df6c9c432, 2026-12-19) mended one word of its own open box, "we are" to "we're" in the GM's quoted words. The base had
rolled that box into a part of the task list, the merge read that as a removal, and the edit was dropped. 494 T96 (7bbdfbd68d, 2026-12-20)
mended the cause: such an edit is carried to the part (`rolled.rs`).

**The prose**: 481 T13 (6fe702abc3), `docs/guards/CLAUDE.md`. The parent read "parts 06 to 08", the base "parts 07 and 08", the task's commit "parts
06 and 08". The merge wrote "parts 07 and 08", in the commit that deleted part 07; the true text was part 08 alone. Both sides had changed
"to" into "and", which is made once, and the task's edit was gone. 481 T14's landing, 10 minutes later, rewrote the line.

**Bounds**: for about half the applies no landed commit stands on that base, since the hand-in was applied again on a newer one. Those were
compared with the task's later commit, where a missing line may have been taken out since; only doubled headings and boxes were
judged there, and there were none. The log shows no merge of a page session's checks brief or of a part of the reviewer's notes, so
nothing is known of those two. A line that both sides reworded is judged by reading, not by the count.
