# The question list for research

Written on 2026-12-25 (S1101) from the questions the GM signed off on 2026-12-22 (495 T43), at his word that the lists not yet written
come first. The trial of the first lists (S1092) has not run, so nothing here is tuned by it, and he has not read this page yet. `make task-add` writes its questions
into each new task of the type, and `make decide` and the hand-in ask for the answers (S1090).

Research is a search of the internet for sources we do not have yet, and nothing else ([types.md](/home/agent/.cache/l7r-tools/running/source/docs/process/question-lists/types.md); the GM, 2026-12-25,
S1578). This list was written when the type also took in work on the record we hold and on its tools. That work now has another type and
answers that type's list, so its two columns and the four questions asked of it alone were taken out the same day (S1586).

The two collections hold no question gathered from research work itself. So this list draws on those asked of every type of work, and on the two under other types that name Research. None was made up to fill it. There are four.

Each has two lines. **SETTLED BY** is the cheap look that answers it in the common case: do that, write one or two sentences naming what
you saw, and go on. **DEEPER WHEN** says what sends you further, and how far. "Yes" or "no" alone is not an answer, and neither is a
review nobody asked for. The rules are in [answering.md](/home/agent/.cache/l7r-tools/running/source/docs/process/question-lists/answering.md). No question here starts an agent. A bar marked GUESS has not
been measured.

**A finding** is a new question, or a new answer on a page that stands, from a source found by the search. It is the one sort there is.

| # | The question | A finding |
|---|---|---|
| 1 | Is it answered already, or has the GM ruled on it? | yes |
| 2 | Was each statement taken from its source, or from memory? | yes |
| 3 | Is a guess called a guess, and did no size or number shape what we say? | yes |
| 4 | What else says the old thing? | yes |

The record has checks of its own, which read each quotation, source and translation once a page is written. These questions do not
repeat them. They are for whoever writes, while the source is still open in front of them.

# The questions

## 1. Is it answered already, or has the GM ruled on it?

- **SETTLED BY**: one search of the record and of the sources we keep, before the web (`make research-search`): the words searched for,
  and the nearest page found.
- **DEEPER WHEN**: a page answers part of it. Then read that page whole, and say what is still missing. If nothing is, stop.
- **What happened**: nothing of this kind is on record for research. In measuring, whether a build had done any work was guessed from
  its length, when the build tool could say.
- **It would have caught**: that guess.
- **From**: RN-063, RN-143, RN-203; reversed: check-tier-checks.

## 2. Was each statement taken from its source, or from memory?

- **SETTLED BY**: each new or changed sentence laid beside the words it quotes. The small additions are the ones to look at: a
  person's profession, a date, a place, "most", "always", "only". Each is in the quoted words, or has a source of its own, or goes.
- **DEEPER WHEN**: the statement hangs on one word, and that word was read by a machine from a picture of the page, or was translated.
  Then look at the picture of the page, or at the word in its own language, for that one word. If neither can be seen, say so where
  the statement stands.
- **What happened**: the first six papers read whole bore out only about half of what the record had drawn from them. The rest is
  labeled a guess now.
- **It would have caught**: the statements those papers did not make, when each was written.
- **From**: conversion 6, 10 and 18; verdict 4. The case is from 195 T07.

## 3. Is a guess called a guess, and did no size or number shape what we say?

- **SETTLED BY**: each new statement that has no source, with the label it carries: a guess if we searched and found nothing,
  unresearched if nobody has looked. For a page made shorter, one sentence on what was taken out and why it was not needed.
- **DEEPER WHEN**: something was taken out to get under a size limit, or a number was chosen because it was a goal. Then put it back,
  and divide the page by its topics, or find where the number came from.
- **What happened**: two pages were once cut to fit a size limit, and lost claims.
- **It would have caught**: both, when they were cut.
- **From**: RN-126, RN-207. The case is from `RESEARCH_QUESTION_SIZE_CAPPED`. Answers RN-126.

## 4. What else says the old thing?

A finding is told again in many places: the page's notes, the page on how our maps draw it, other questions, the map's pop-ups, the
code.

- **SETTLED BY**: one search for the page's number and one for the thing itself, by the name or figure that changed (`git grep`), and
  each place found: changed too, or still true.
- **DEEPER WHEN**: a finding was reversed or narrowed, a page was divided or renamed, or something is newly called a guess. Then open
  each place that points to the page, and read what it says about this one thing. A search by name misses a place that tells it in
  other words.
- **What happened**: a page was changed to say that nobody had looked up how the ground lies at the edge of a marsh. The pop-up on
  the map went on saying that it was drawn as the real ground lay. No check was asked for, and it was found by chance.
- **It would have caught**: that pop-up, as it names the page it was written from.
- **From**: RN-204; conversion 9 and 15. The case is 451 T241.

# Tried on eight past cases

This was done on paper, from the records, on 2026-12-25. They are mistakes in the record that a task was filed to mend, found by
searching the task lists for them. They were picked by hand and not at random, and the list was written after reading them. So this
shows that it can catch them, not that it would have. No question gives one of them as its example.

| Case | What went wrong | Caught by |
|---|---|---|
| **The cart gate** (449 T374) | Our guide named a cart gate at a house in Kochi. A machine had misread the picture of the page: the word was "rear gate". | **2**, going deeper |
| **The soil scientist** (480 T10) | A page gave a traveler a profession that no quoted source gives him. | **2** |
| **"Were not to be surveyed"** (480 T10) | A translation made a ban out of an exemption: the goods did not need to be surveyed. | **2**, going deeper |
| **The two true statements** (474 T11) | Both were right, but their footnotes did not quote the line they rest on. | **2** |
| **The village hall** (449 T266) | A page's findings were corrected. Its notes and its page on drawing still said the old thing. | **4** |
| **The page that was divided** (451 T234) | Part of a page moved to a new one. A pop-up no longer named the page that held its rules. | **4**, going deeper |
| **The new guess** (451 T226) | A page gained a guess about how long a barracks is drawn. The pop-up on barracks said nothing of it. | **4**, going deeper |
| **The temple halls** (449 T197) | A page said that small halls run from about 21 to 35 feet. The same page had one of 13. | **none** |

What the trial shows:

- **Questions 2 and 4 do all the work**, with four and three of the eight.
- **The temple halls show a gap.** Nothing here asks whether a page agrees with itself, and no collected question does either. It is
  left open, since this list was to invent none.
- **Questions 1 and 3 caught none of the eight.** Question 1 has no case from research, and the weakest claim to a place. One that never
  catches anything in real use is dropped.
- **Three of the eight** (480 T10 twice, 474 T11) were mended by work that is Rule text now. They stay as cases of what goes wrong when a
  finding is written.
- **It does not show** whether someone in a hurry would answer honestly, or how long the answers take.

# What was left out, and where it went

The two collections hold 16 questions asked of every type, 2 under other types that name every type as well, and 2 that name
Research. Of these 20, nine were left out from the start, because none of the cases collected under them comes from research:

- Is it what was asked for?
- Does it help the work as a whole, or only one task or one number?
- Do we keep changing this, or keep undoing changes like it?
- Was this number ever measured, and has anything around it changed since?
- Do the settings make sense together?
- What do others already do?
- Do his words change an earlier rule, and has he been told we read them so?
- If a setting may need changing, is it in one place with its reason, and can each change be measured?
- What does it leave behind, and is what we delete still saving us time?

Four that the list did ask left with the work on the record and its tools (S1586), which the lists of its types now ask about:

- Does the trouble cost us anything, and is the reason for today's way still true?
- What checks will it set off, and could it have affected what they check?
- Does it hold without anyone remembering it?
- What will show whether it worked, and when do we look?
