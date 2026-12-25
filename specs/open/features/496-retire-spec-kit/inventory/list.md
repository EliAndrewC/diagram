# The list: what goes with the constitution and Spec Kit's files

Load this file when: you rule on what feature 496 deletes (T08), or look for what became of a rule that is gone (feature 496 T07; plan
D3; spec FR-002, SC-001, SC-002).

Made on 2026-12-18 at tree commit `9e9636de82`, by a builder who had ruled no row. Nothing is deleted by it.

## Parts

- [dropped.md](list/dropped.md): the 73 rules ruled dropped, each with why, the 68 dropped on judgment marked so
- [enforced-a-to-c.md](list/enforced-a-to-c.md): the 61 rules of units a to c ruled already enforced, each with what enforces it
- [enforced-d-to-f.md](list/enforced-d-to-f.md): the 39 of units d to f
- [search-at-deletion.md](search-at-deletion.md): what still names the constitution since T14 deleted it, and how the wanted rows were checked

Each entry is its inventory row's own rule and ground, copied by a script. A ruling of T08 is recorded on the row in the inventory, and
where the two then differ the row is right. Not in the list: the 210 `wanted` rows, which move to their homes (T09 to T11) and stay in
the inventory.

## What else goes

- **The constitution's change log**, the comment before its title (lines 1 to 726), is not carried anywhere: spec FR-004. Git history
  holds it, as it holds the rest of the file. No rule in it was looked for.
- **The text that holds no rule**: each unit's head file lists it by line, under "Headings and clauses that hold no rule", and unit f's
  under "Files that hold no rule of ours".
- **Three templates** nothing of ours reads: `tasks-template.md`, whose rules are unit f's rows, `checklist-template.md` and
  `constitution-template.md`.

## Counts

| unit | enforced | dropped | of them on judgment | wanted |
|---|---|---|---|---|
| a: Principle VI, the Development Workflow | 22 | 19 | 14 | 36 |
| b: Principles X and XVIII, the Technical Standards | 18 | 9 | 9 | 42 |
| c: Principles XII and XIX | 21 | 7 | 7 | 52 |
| d: the opening, Principles XIII to XVI, Governance | 17 | 11 | 11 | 45 |
| e: Principles I to V, VII to IX, XI, XVII | 7 | 17 | 17 | 20 |
| f: the rules of ours in Spec Kit's files | 15 | 10 | 10 | 15 |
| all 383 | 100 | 73 | 68 | 210 |

The five on a RETIRED mark are VI-08, VI-26, DW-18, DW-20 and DW-26b. A NOT APPLICABLE mark (I-01 to I-05, II-01 to II-03) is not a
RETIRED one: those eight are judgment, the mark's reason being no longer true.

## Short names in the entries

| an entry says | it means |
|---|---|
| "see below" | the GM's words are quoted under the tables of the row's own file in the inventory |
| "the head file" | the unit's own file in `inventory/`, such as [e-writing-and-pool.md](e-writing-and-pool.md) |
| an id, such as VI-09 | that row, in this list or among the wanted rows of the inventory |
| "owed at the push" | the push refuses the change until the named check has an answer recorded |
| "the build" | `make record CHECK=1`, which the push runs |
| "the contract" | `.claude/agents/spec-fidelity.md` |
| "the doctrine" | `docs/guidance/research/research-doctrine.md` |
| "the record's rules" | `research/CLAUDE.md` |

## What the second reader did

- **Every line has a row or a mark** (SC-001). A script laid the line numbers of the units' rows and no-rule tables over lines 727 to
  2594 of the constitution. The lines it left were read, and each was the rest of a sentence a row begins. The file has not changed
  since the units read it (last commit `5d9037d897`).
- **Spec Kit's files**: the sha256 search, run again, gives unit f's figures, 5 files of the 54 as installed and 49 not. The five files
  that unit's tables rule, and `common.sh`, were read against their first commit; no rule without a row was found in them.
- **The text was then read against the rows**, for a rule inside a line a row already covered. It found 15, each now a row in its unit's file
  marked "Added by T07": VI-25c, VI-29, DW-37 to DW-39, X-01c, X-01d, X-05f, X-15g, XII-15h, XII-16c, XII-18h, XIV-09, XVI-14 and
  XVI-15. Eight are wanted, five enforced and two dropped on judgment, DW-38 and XII-16c.
- **The enforced rows were checked**: every decision and path they name is in the tree, and every sentence they quote was found in
  what they name, by a script with the misses looked up by hand.
- **An owner was looked for** where a row says none was found (VI-02, VI-06, VI-11, VI-29, X-09 to X-11, X-14a, TS-11, XII-01). The
  opening of each of the 110 process decisions was read, its title where that is all it opens with, and the decisions, guides and
  agents were searched for each rule's words. None owns one. The whole text of every decision was not read.

## For T08

- **Two judgment rows are not on T08's task line**, having been added here: DW-38 and XII-16c.
- What each unit asks T08 to weigh is in its head file: unit b's under "How a rule was ruled" (X-07, X-08), and units d's and e's under
  "For T08" (XIV-01 and GV-01; Principles I and II, and XI-03).
- **No words of the GM's are lost with a dropped or an enforced rule but these**, which stand in no other live file (a search of the
  tracked text, 2026-12-18): XII-08a's, XV-02b's and XVII-01's, which T10 and T11 carry, and GV-05's, whose rule is about the
  constitution's version and which nothing carries.

## T08's rulings

Made on 2026-12-19 by the coordinating session in the GM's place (the GM, 2026-12-19: "I trust you to handle them based on the plan
you've outlined"), the list read whole, each ruling on its row in the inventory.

- Of the 68 rows dropped on judgment, 65 stay dropped. Three are now wanted, restated: I-01, I-02 (the pages this repository has) and
  GV-01 (which document wins).
- Two wanted rows were ruled on too: XIV-01 moves narrowed, X-13b stays wanted with a task for its check.
- The 100 enforced rows stand.
- So 100 enforced, 70 dropped (5 of them on a RETIRED mark), 213 wanted: unit a 36, b 42, c 52, d 46, e 22, f 15.
