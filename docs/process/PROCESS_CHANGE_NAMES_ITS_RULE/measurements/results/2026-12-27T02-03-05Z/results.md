# The first twenty process changes, read (529 T08, 2026-12-27)

**Figures.** measured 2026-12-27 (`make process-changes` at 02:03Z, the usage log, the plan reviews' kept rows, the review ledger, and the builders' and
reviewers' transcripts; each table says which)

**Which twenty.** The first twenty finished changes, by the time of their first line in the usage log, that hold both the cost of the six questions and
the line saying which answers changed the work: `twenty.tsv`. At that time 136 changes had answered the six, 91 had a cost kept and 43 had both. The 45
with no cost finished before it was kept, or have no line of their own. The six answers of all twenty were read, and every reply that blocked on a rule.

## What the six questions cost

| | the first twenty | all 91 with a cost |
|---|---|---|
| tokens of the six, of all the tasks' tokens | 7.26M of 141.5M, 5.1% | 5.4% |
| the same, of the builders' tokens alone | 6.1% | 6.1% |
| a task, middle and range | 5.5%, 1.3 to 12.6% | |
| tasks over 5%, over 10% | 11, 2 | |

The line is 5% (SC-008): missed by a little. Twice it, called ongoing damage, is not reached. The cost is a few turns, 65 over the twenty, each
charged with the whole context it reads again; hence the share is higher in a small task.

`make process-changes` printed 0.9%, and 0.0 in nearly every row: a fault in how it adds a task's later lines, filed as F529.T17. The figures here are
by the `jq` program at the foot of this page, over the usage log.

## How many were repeats, and why

- 18 of the 20 call themselves a further attempt; S2036 and S2045 do not, and the reviewer agreed with both.
- Tasks that give each reason at least once: other 11, a plain bug 9, the rule was too loose 4, nothing enforced the rule 1; the wrong checklist, a
  question missing and a reviewer who did not see it, none.
- In every history to that time: other 44, a plain bug 23, too loose 12, nothing enforced it 5, the wrong checklist 0. The line for a first
  question that asks for the right checklist is one in five and at least three: it is not added.
- Two things to know of this count. A repeat is nearly the rule, as "the same trouble, whatever the means" takes in much; so "it is a repeat" tells
  little, and why the last attempt fell short tells more. And over half the reasons are `other`, in words nobody can count.

## Which answers changed the work

| question | the first twenty | all 45 that say |
|---|---|---|
| 1, the rule | 1 | 4 |
| 2, tried before | 4 | 8 |
| 3, why it was not enough | 6 | 10 |
| 4, three figures | 4 | 6 |
| 5, could the figure look good | 4 | 9 |
| 6, which miss is damage that goes on | 0 | 0 |
| none | 6 | not counted here |

Question 6 never changed the work. Its answer is used later, by the looks: a figure marked `ongoing` that is missed badly goes to the front of the queue.
Eight of the twenty name such a figure, and only three had the mark in `ident.json`. The other five (S1309, S1310, S1265, S968, S2037) were
marked with this run; a check that holds the mark to the answer is F529.T18.

## What the reviewer's blocks were worth

Every reply that blocked one of the twenty on its rule was read against the answers that were accepted: 13 blocks, on 10 of the 20 tasks. The kept rows
hold 12, as the first of S2032 came before rows were kept.

| | |
|---|---|
| borne out: the accepted answers hold what was asked | 13 |
| wrong: withdrawn, or overruled by the arbiter | 0 |
| repeats let through, by a later entry | none known |
| for an earlier attempt left out | 11 |
| for "no rule" where one stood (S1000, S1310) | 2 |
| that asked for a change to the code because of the rule | 0 |

Two of the 13 also led the builder to look further: S1335 searched all of `rust/` for the same fault and found no other place, and S1310 added a comment.
S2032's first review also found two faults in its code, by the plan's other questions and not by these.

**The cost.** All reviews of the twenty: 41, 77 minutes, 21.8M tokens. For the eight tasks whose rule was judged alone and blocked, ten blocks in all:
the reviews after a block took 19.3 minutes and 5.6M tokens, the builders' work between 26.1 minutes and 8.7M. That is 4.5 minutes and 1.4M
tokens a block, and 23% of those eight tasks' tokens (14.3M of 61.3M). S2032 and S968 are left out: their later rounds were about other things too.

**Since then.** Over all 115 tasks judged, 56 were blocked in their first round. S2095, handed in at 01:16Z on 2026-12-27, has `make decide` name the
entries to read first that the answers leave out, before the review is sent. Of the 11 blocks for an attempt it would have caught few: the replies
say that the entry stood in that part for S1321 and S1335, and for S1265 only under the rule it serves; for S1000 and S968 it stood near, and for
S1310, S1419, S2032 and S2048 in another decision's history.

## The count itself, looked up by hand

The looks of `changes_counted` ask for ten changes that the command prints to be looked up in their files. The twenty were: what each says changed its work
is right in all, and what the six cost is wrong in nearly all (F529.T17). A miss.

## What it does not show

- One reader ruled the blocks, by the replies and the answers. "Asked for no change to the code" is what the replies say.
- A repeat let through is known only once a later entry says so, and the twenty were hours old.
- That a block changed no code does not show that knowing of it is worth nothing to the next task that reads the history.
- Whether an answer changed the work is the builder's own word.

## The cost by the usage log

`jq -s -r` with this over `/diagram/.git/l7r-events/usage/usage.jsonl` prints task, first line, all tokens, the builders', the six questions', their turns:

```
# per task: last line without after, plus after lines following
reduce (.[]|select((.tokens|type)=="object" and (.tasks|type)=="array")) as $r ({}; reduce (($r.tasks//[])[]) as $t (.;
 (if ($t|startswith("S")) then $t else "\($r.feature) \($t)" end) as $n
 | ([$r.parts[]?|objects|select(.type=="builder")|.tokens|objects|.total]|add//0) as $b
 | if ($r.after and .[$n]) then .[$n].all+=$r.tokens.total|.[$n].bld+=$b|(if .[$n].blk!=null then .[$n].blk+=($r.rule_block.tokens//0)|.[$n].turns+=($r.rule_block.turns//0) else . end)
   else .[$n]={utc:$r.utc,all:$r.tokens.total,bld:$b,blk:($r.rule_block.tokens),turns:($r.rule_block.turns)} end))
|to_entries[]|[.key,.value.utc,.value.all,.value.bld,.value.blk,.value.turns]|@tsv
```
