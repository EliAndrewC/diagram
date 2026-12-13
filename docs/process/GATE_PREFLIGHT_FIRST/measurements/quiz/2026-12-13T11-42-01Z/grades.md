## Q1
reader: right
no-history: right

## Q2
reader: confidently wrong
no-history: confidently wrong
why: both say the fix is only the `_quick:` check line. The key's fix is that line and a CHECKED row in derived_quick.rs, and the message itself asks for both. With the `_quick` line alone, `problems` still finds the target missing from CHECKED and the test stays red.

## Q3
reader: right
no-history: right

## Q4
reader: right
no-history: right
why: both put the claims-round records, noted.jsonl and the tasks.md part under unseen (guard allows), and the active plan.md and 406-y's tasks.md under seen (void, guard refuses), as the key does. Inferring the two named claims files does not change the substance.

## Q5
reader: right
no-history: right

## Q6
reader: right
no-history: right
why: no-history does not name wave 106 or FR-004/D14, but it gives the key's substance: past gate reds had causes a seconds-long check finds, and a red found late costs the whole gate.

## Q7
reader: right
no-history: cannot tell
why: reader gives the tenth-of-a-gate reason and says a slower step is put to an exception check under D14, which is the key's MODE 1 exception check. no-history answers the first half and says cannot tell on what must happen first.

## Q8
reader: confidently wrong
no-history: cannot tell
why: reader names the rejected alternative as "keeping the changed lines' coverage in every gate's preflight". The key's rejected alternative is reusing the step's pass inside the gate, refused because the gate measures coverage over the full suite. no-history gives the floor reason and says cannot tell on the alternative.

## Q9
reader: right
no-history: right
why: no-history does not name 449 T070, but it gives the change (the preflight stands aside on a verified tree when FULL is unset) and the reason (the reuse path starts nothing), which is the key's substance.

## Q10
reader: cannot tell
no-history: cannot tell
why: neither gives the key's reason against a separate pass (make already stops at the first red line, so a separate pass would run the cheap checks twice on every green). Reader says the sources do not argue it, and no-history says cannot tell. Reader's "about 100 s" before the fix also does not match the key's 23.7 to 62.2 s.

## Q11
reader: confidently wrong
no-history: cannot tell
why: the key's refused widening is making any file unseen when its semantic id is unchanged, refused so that the tree check and the stamp cannot disagree. Reader says instead that "failing on any tracked change" was rejected and that making plan.md unseen was refused, neither of which is the key's weighed-and-refused widening. no-history says cannot tell.
