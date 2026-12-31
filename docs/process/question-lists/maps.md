# The question list for map work

Written on 2026-12-25 (S1102), at the GM's word that the lists still missing be written now. He has not seen this one, and the trial of
the first lists (S1092) will tune it. `make task-add` writes its questions
into each new task of the type, and `make decide` and the hand-in ask for the answers (S1090).

Map work is a change to what the engine draws, or to the claims in its code about why ([types.md](/home/agent/.cache/l7r-tools/running/source/docs/process/question-lists/types.md)). There are only six
questions, because only two were ever collected about maps. The other four are asked of every type of work, and are here because each
fits a fault that maps have had. None was made up to fill the list. They go in order: if the first answer is "nothing", the drawing is
left as it is.

Each has two lines. **SETTLED BY** is the cheap look that answers it in the common case: do that, write one or two sentences naming what
you saw, and go on. **DEEPER WHEN** says what sends you further, and how far. "Yes" or "no" alone is not an answer. The rules are in
[answering.md](/home/agent/.cache/l7r-tools/running/source/docs/process/question-lists/answering.md). No question here asks for another agent: the reviews a map is owed come on their own occasions
([reviews](/home/agent/.cache/l7r-tools/running/source/docs/process/reviews/part-1.md)).

This list is about whether the map comes out right. How a kind of thing, a rule of placement or a page is built is asked by the
[map work checklist](../map-work-checklist.md), which stands beside it and is not repeated here.

| # | The question | Something drawn or placed | A fault mended | A claim alone |
|---|---|---|---|---|
| 1 | What would someone looking at the map see wrong? | no | yes | yes |
| 2 | Has the GM ruled on this, and where are his words? | yes | yes | yes |
| 3 | Is it what was asked for, or something easier? | yes | yes | no |
| 4 | Does the map still agree with the research where no test looks? | yes | yes | yes |
| 5 | Is a guess called a guess, and kept from becoming a target? | yes | if touched | yes |
| 6 | Does it look right to a person? | yes | yes | no |

<!-- PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.small_work_asked_less -->
**A claim alone** is a change to what the code or a building procedure says about why, with nothing drawn differently. It is the small
piece of map work, and has no lighter way of its own.

# The questions

## 1. What would someone looking at the map see wrong?

- **SETTLED BY**: one map by name, the place on it, and what is wrong there: it reads as something it is not, or it goes against a page of
  the research. If only the wording of a claim is off, say so, and mend the claim and not the drawing (`DEFECT_IS_WRONG_OUTCOME`).
- **DEEPER WHEN**: the fault was found by reading the code and nobody has seen it on a map. Then look for it on the maps in `pool/` of that
  kind. If none shows it, say that, and say which map could.
- **What happened**: no map work prompted this one. The session filed a task to flag large features, and the GM had it withdrawn, as nobody
  knew they were a problem.
- **It would have caught**: that task. For a map, see the trial below.
- **From**: RN-179, RN-181.

## 2. Has the GM ruled on this, and where are his words?

- **SETTLED BY**: one search of his rulings (the features' dated `rulings-<YYYY-MM-DD>.md` files), of the feature's `request.md` and of the comment beside the code: the
  words searched for, and what they found. Where the code says he ruled, his own words, with their date.
- **DEEPER WHEN**: the code or a page says he ruled and his words are not found, or they are about something near this and not this. Then
  read the passage whole and say what it does cover. If it does not cover this, it is not a ruling: say so where the claim is made, and
  settle the matter by question 4.
- **What happened**: a remark of his about test coverage was taken as a new requirement, and undid his standing rule for 18 hours.
- **It would have caught**: that reading, if someone had set his words beside the rule they were said to change.
- **From**: RN-063, RN-211.

## 3. Is it what was asked for, or something easier?

- **SETTLED BY**: the words of the request beside what the map now shows, part by part. Any part not drawn is named, with the reason.
- **DEEPER WHEN**: a part proved hard and was drawn another way, made smaller or left out. Then it is not done. Say what stopped it, and
  keep it open as a task ([when a fix fails](/home/agent/.cache/l7r-tools/running/source/docs/process/when-a-fix-fails.md) says how to go on).
- **What happened**: he has asked for things on the maps that turned out to be difficult, and were dropped for something that did not meet
  what he had asked.
- **It would have caught**: those, if whoever did the work had been honest about it.
- **From**: RN-001, RN-026, RN-206.

## 4. Does the map still agree with the research where no test looks?

- **SETTLED BY**: the drawing page of the research question the code cites (`research/questions/<number>-....drawing.html`), its rule read
  whole, not only the sentence cited. Then one line for each thing it says of what you changed: the map does this, or it does not. Say
  which of them a test holds.
- **DEEPER WHEN**: the page and the map differ, two pages differ, or the code cites no page. Where they differ, the map follows the page,
  and nobody is asked first (`MAPS_FOLLOW_RESEARCH_UNASKED`), unless a departure is already labeled or he has ruled. Where two pages differ
  or there is none, search the research once. If that does not settle it, write "not settled": while `make switches` says research is
  deferred, the choice is labeled unresearched and goes no further.
- **What happened**: maps drifted from the research while every test passed.
- **It would have caught**: a drift in what was being changed. One somewhere else on the map it does not see.
- **From**: RN-001.

## 5. Is a guess called a guess, and kept from becoming a target?

- **SETTLED BY**: for each number and choice you add or rely on, its label: from the research, a deliberate departure from it, a convention
  of map drawing, a guess (searched, nothing found) or unresearched. For one from the research, the page.
- **DEEPER WHEN**: one has no label, the page cited does not say it, or the work is being bent to meet a number labeled a guess or
  unresearched. Then look the number up on its page. If no page holds it, label it so. It may then be moved to make room, and is never
  defended.
- **What happened**: "10,000 to 20,000 lines" for a code package was written from memory into a task as its goal. Earlier, research pages
  lost content to fit a size limit.
- **It would have caught**: both, by asking where the number came from.
- **From**: RN-126, RN-207.

## 6. Does it look right to a person?

- **SETTLED BY**: the map drawn again (`make map MAP=`) and looked at as a picture, first whole and then close up at each place that changed.
  One sentence on what a stranger would take it for. Look above all at ways that turn for no reason, lines that nearly meet, and one thing
  running into another. Passing tests are not an answer to this one.
- **DEEPER WHEN**: something looks odd, even if no rule is broken, or the change can show on other maps. Then look at the same place on the
  map as it was, and at one more map of that kind. If it is still odd, find what the code was given there before changing anything.
- **What happened**: village lanes zigzagged for no reason, and waterways nearly met but did not. Everything passed.
- **It would have caught**: both, as anyone who looks can see them.
- **From**: RN-001, RN-005.

# Tried on seven past cases

This was done on paper, from the task lines alone, on 2026-12-25. The first three are the examples [types.md](/home/agent/.cache/l7r-tools/running/source/docs/process/question-lists/types.md) gives of map
work. The other four were picked from a search of feature 449's finished tasks for faults in what is drawn. They were picked because they
are plain, so they are not a fair sample. All seven were read before the list was written, though no question names any as its source: this
shows that the list can catch them, not that it would have.

| Case | What went wrong | Caught by |
|---|---|---|
| **The pond's reeds** (474 T05) | The engine refused to seat a building in a pond's reeds, on a ruling nobody had recorded. The words cited were about farmhouses on marshland. Read again, the research page allowed the refusal, and no code changed. | **2**, deeper, then **4** |
| **The shrine's dedication** (474 T50) | Which god a country shrine serves was labeled a matter of map drawing. It decides how the shrine is furnished, and a research page covers it. | **5** |
| **The cart's way to the granary** (478 T05) | The claim did not say what the code does. The drawing was fine. | **4** finds it, **1** says to mend only the claim |
| **The water that stopped short** (449 T263) | A canal and a drain ended 8.5 feet short of the ring canal they join. | **6** |
| **The line through the stables** (449 T384) | The line from a privy's caption ran 76 pixels through the stables. | **6** |
| **The fish pond's channels** (449 T420) | They were drawn as narrow as field ditches. One research page says they are not field ditches, and another calls them ditches. | **4**, deeper |
| **The belt of trees** (449 T415) | A hamlet strung out along a line was given a shared belt of trees half the time. The research gives such a place a grove at each farm. | **4** |

What the trial shows:

- **Questions 4 and 6 do most of the work**: the two collected about maps catch six of the seven between them, one of these with help
  from question 2.
- **Question 3 caught none of the seven**, as a task line says what went wrong and not what was first asked for. It stands on the GM's own
  complaint. The trial in real use will show whether it earns its place: a question that never catches anything is dropped.
- **It does not show** whether an agent looking at a picture sees what a person would. That is the weak point of question 6. Nor does it
  show how long the answers take.

# What was left out, and where it went

The two questions collected under Map are 4 and 6. No question under another type names Map as well, and the second collection added
none. Of the 16 asked of every type, five are in questions 1, 2, 3 and 5; two are joined in question 2, whether he has ruled and whether
his words change an earlier rule. The other 11 are about how we work and not about what is drawn, such as "do the settings make sense
together?", and are not repeated.

Map work was set aside in the weeks the questions were collected from, so this list rests on little. When it is taken up again, new
faults should add to it.
