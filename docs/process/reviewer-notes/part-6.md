# The GM's goal for how development runs - his words, 2026-11-26 (the talk before the port resumes) - part 6 of 15

Part 6 of [reviewer-notes.md](../reviewer-notes.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T34).

## His twenty-fourth message (2026-11-28): THE BATCH RULE, AND LANDING FOREVER - for the reviewer's periodic look

<!-- item: RN-026 -->
The GM's words: `specs/461-landing-lane/request.md`, "The GM, 2026-11-28 (later that afternoon): a landing under way pulls nothing more in", from "Okay, yeah, that sounds good. And this is exactly".

"This" was the lane's batch size: the threshold he agreed on 2026-11-26 gated everything staged when the pipeline drained, and the
lane had built its "about six" as the most a batch may hold, with a cut at another feature's hand-in besides, so batches averaged
2.4 (461's request.md, 2026-11-28; 461 T101 builds the batch as everything waiting). For the reviewer: the size of a batch against
what was waiting when it formed; how long a batch stays open against the rate hand-ins arrive (his "landing forever": repairs
slower than completions); and a rule built as the opposite of the one agreed, the same number kept.

## His twenty-fifth message (2026-11-28): A DECISION THAT METRICS CAN MEASURE BUT THAT IS NOT A METRIC - the builders' base

<!-- item: RN-027 -->
The GM's words: `specs/463-develop-branch-layout/request.md`, "His question on the builders' base (2026-11-28, later that afternoon)", from "Actually, I do have one more process question, which".

The answer is in feature 463's request.md (builders branch off `origin/main`, a knob, chosen deliberately in 461's plan with one
alternative priced, its cost to throughput unweighed). For the reviewer, the category: a structural DECISION of the process - a
base, a layout, an order - recorded with its reason and its priced alternatives, which no metric names but several show the effect
of; the reviewer keeps a list of them, each with the measures that would show it wrong, and may propose changing one and measuring
(his nineteenth message's route from noticing to remedy).

## His twenty-sixth message (2026-11-28): PROMISES CHECKED FOR TOOLING, and the rejection rate as a measure with no target

<!-- item: RN-028 -->
The GM's words: `specs/461-landing-lane/request.md`, "The GM, 2026-11-28 (evening): a promise to do something differently is checked for whether it deserves tooling", from "Okay, so we already have an escalation check that".

Filed as a task of feature 461 (the promise check and the owed list). For the reviewer, measures with no target set: the
promises detected and how each was ruled; the tasks and features the reviews rejected or the session withdrew, as a share of those
filed - a share of exactly zero is itself a signal (his words), a large one a process issue, the band unknown and to be read
beside the other measures; and for each guard that came of a promise, how often it fired and how often its escape was taken, in
the hours, days and weeks after it landed.

## His twenty-seventh message (2026-11-28): THE REVIEWER PROPOSES ITS OWN HOOKS - and a reversal rate by KIND of intervention

<!-- item: RN-029 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-11-28/part-1.md`, "RN-029: His twenty-seventh message (2026-11-28): THE REVIEWER PROPOSES ITS OWN HOOKS - and a reversal rate by KIND of intervention", from "More generally, I wonder if the process reviewer could".

For the reviewer (the session's reading, no more than his words): it may itself notice the need for a hook and propose one, under
the same guardrails as any change it makes - a measure taken before, a check afterwards on whether it does its job or costs more
than it saves (his nineteenth message's route). Every process change it makes is recorded with its KIND - his examples: a checklist
edit; a threshold or number tuned; a new hook on the session's messages; a larger change such as the merge queue's shape - and
whether it was later reversed. The reversal rate is read per kind, with no target set: zero in a kind speaks well of those changes
and may mean too few are being tried there; a high rate in a kind is a process issue of that kind; the bands are unknown and read
beside the other measures (his fourth message: no single metric is the target).

## His twenty-eighth message (2026-11-28): A PRIORITY THAT STOPS SHORT OF THE QUEUE IT WAITS IN - where a rule's reach ends

<!-- item: RN-030 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-11-28/part-1.md`, "RN-030: His twenty-eighth message (2026-11-28): A PRIORITY THAT STOPS SHORT OF THE QUEUE IT WAITS IN - where a rule's reach ends", from "Okay, so that all sounds good, though I do".

<!-- item: RN-031 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-11-28/part-1.md`, "RN-031: His twenty-eighth message (2026-11-28): A PRIORITY THAT STOPS SHORT OF THE QUEUE IT WAITS IN - where a rule's reach ends", from "Okay. That all sounds good and is more or".

The case (2026-11-28): 461 T101, the task that removes the lane's batch limit, stood built and about an hour from main. The
session's answer between his two messages: the scheduling policy (461 FR-011: performance and process bugfixes first) governs who
gets a BUILDER, and T101 got one at once each time; it waited at the LANE, which lands hand-ins in the order they arrive (FR-003,
plan D5), four earlier hand-ins ahead of it, none of them competing performance work - and beside that, three tasks edited one
file that day, so their order of landing mattered. No new level of priority was added: once a gate takes everything waiting
(T101) there is no order within the queue to mind, and the staging branch (FR-012) brings same-file work together at hand-in; a
class order for what the next gate takes was named as the cheap knob if the gate still backs up after both, and not built.
For the reviewer: when a priority is set, where its reach ENDS - each queue the prioritized work still passes through in arrival
order; how long the top-ranked finished work waits to reach main; and whether a wait seen in an unusual stretch (his words: "a very
uncharacteristic batch of development") recurs once the work returns to the port, before a rule is added for it.

## His twenty-ninth message (2026-11-28): A SAFEGUARD THAT HAS NEVER FIRED is reviewed for its COST, not its strictness

<!-- item: RN-032 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-11-28/part-1.md`, "RN-032: His twenty-ninth message (2026-11-28): A SAFEGUARD THAT HAS NEVER FIRED is reviewed for its COST, not its strictness", from "That all sounds good. And then these are the".

"These thresholds" are the backup pushes of `staging` and `develop` (461's request.md, the same evening: pushed only when work
has stood ahead of main past a bound, a GUESS knob seeded at about an hour). For the reviewer, the asymmetry he states: a safeguard
against a loss that has never happened - no local work has been lost, no backup branch ever relied on - is looked at for what it
COSTS (time on the path it sits in, pushes made), and relaxed where that is noticeable; it is not tightened for strictness' sake.
What would change that reading: a loss, once.
