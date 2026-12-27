<!-- PROCESS: CONCERN_FITS_EXISTING_IDENT.placed_by_checklist -->

Load this file when: you place a concern - a reviewer note, an incident, a setting added or changed, a behavior no card rule names -
under a process decision, or propose a new ident for one.

1. **State its rule.** Write what the concern decides in one sentence, and its reason in another. Two rules in it are two concerns:
   place each. If it chooses nothing about how work is done, or only repeats a rule a card holds, it is no concern to place: cite
   the rule it repeats, or nothing, and stop.
2. **List the idents that could own it.** Search the `summary` of every `docs/process/*/ident.json` and the cards for the concern's
   subject; add the idents cited in the file that carries it, and any its task names.
3. **Ask two questions of each**, on its card and `why.md`. A yes to either means it fits.
   - *The same rule?* The concern applies this decision's rule, for this decision's reason, at another place or moment.
   - *Weighed together?* Changing either one would mean weighing the other again.

   None of these is a yes: the same file, tool, hook or moment; the same subject; this decision being one reason among several
   for the concern.
4. **Take the answer.**
   - One fits: that ident takes it, as a rule of its own where no card rule states it. Widen the summary where it no longer
     covers the card.
   - Several fit: the one whose rule states the whole concern, before one that states a part; then the same rule before weighed
     together. The others may point to it.
   - None fits: it gets an ident of its own (`docs/process/CONCERN_NEEDS_OWN_IDENT/`).
   - One fits but has grown too far to take it: `docs/process/IDENT_SPLIT_WHEN_OVERGROWN/`.
   Then look for a standing rule or text that already says it, or a narrower part of it. The same change takes that one out, or makes it a
   pointer, or its history entry says why both stay.
5. **Record it** in the `history.md` of the ident that takes it: each ident weighed (Weighed), the one taken and which question it
   answered yes (Taken), and for each other why both answers were no (Rejected). Then cite the rule where the concern is carried.
