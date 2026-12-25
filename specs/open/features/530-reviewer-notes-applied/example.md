# Ten of your notes, carried all the way

These ten show what the rest would look like. Each was picked to be a different kind.

| What you asked | What we changed | Before | After |
|---|---|---|---|
| "backing off so that the bugs don't trigger ... is almost never the right move" | A new rule | Only the number of builders was covered | Any load that exposes a bug stays on until the bug is mended. A rare exception, such as urgent work, must be named |
| "raise it ... somewhat quickly, keep an eye on it, and then scale it back" | A rule made wider | Only the number of builders was covered | Every limit on how much runs at once is raised in big steps where the machine has carried more before, watched, and lowered if it slows the work |
| Not to raise a time limit to fit a command that is far too slow | A new question for anyone changing a check | Only fixes made by hand were asked | Planned work must also say why the limit is being passed |
| Whether two settings that each make sense "could be nonsensical when considered together" | The same new question | Asked only of hooks | A moved limit is compared with the settings it works with |
| No single metric should be the target | The page on why we measure | One line, with no reason | Your example of cutting every task in half, and why that would help nothing |
| A label for each decision, so that code can point to it | A pointer only | Done long ago, but nothing linked it to your note | The decision's history names your note |
| Landings went from a few minutes to over half an hour and nobody noticed | A task filed for a tool | A run is compared with the last ten, which get slower along with it | Once built, the tool also compares with the week before |
| Someone to look at such trends regularly | The same task | As above | The tool gives the figure. The regular look waits for the process reviewer |
| Three weeks for new tasks to fall well below finished ones | Nothing: you later said more | The old ratio was the test | Marked as replaced by your later words, that filing more than we close "is not inherently a problem" |
| Your thanks for an answer | Nothing | - | Marked as asking for nothing |

**The second row replaces something you said earlier.** On December 16 you spoke of raising the builders one at a time, and on December 23 of
fixing things first and then raising them slowly. We took your words of December 24 as the ones that count. We think that is right: a slow raise
leaves the machine idle, and a step too far is easily undone. The cost is that big steps tell us less about which number was best.

No note so far needs a whole new checklist, so none is shown.

## Where all 264 notes stand

This is the count from before these ten were changed.

| State | Notes |
|---|---|
| Done, and shown to work | 36 |
| Done, but not yet measured | 82 |
| Partly done | 98 |
| Waiting, about half of them for the process reviewer | 35 |
| Replaced by something you said later | 2 |
| Asks for nothing | 11 |

Of the 98 partly done, 47 have a part we can do now: 31 changes to documents and 16 tools. The ten above cover 5 of those changes and 2 of the tools.

## What the rest should cost

- **These ten** took 13 minutes: 4 to make the changes and this page's figures, and 9 for this page, the checks and a second reader, who found
  the point about your earlier words above. About 28,000 tokens were written, not counting that reader's. Six of the ten changed a document.
- **The documents still to change**: 26, in about 4 batches.
- **Pointers**: about 200 notes are answered somewhere that does not say so. That is about 100 files, in about 4 more batches.
- **Together** that is about 8 batches. At about 13 minutes each, it is under two hours if they run one after another, and less once they
  run side by side. In tokens it is about 225,000 written. This is an estimate from one example.
- **Tools**: 14 more notes need one. The task above also meets one of them; the other 13 become ordinary tasks, not in that time.

## Two things we propose

1. **What counts as a fault in the trial batches**: something wrong with the way we do this, or a
   fault that every batch would meet. Examples are a note
   sorted wrongly, a pointer that does not work, or two batches changing one file. A poor wording in one note's change is fixed, but does not
   count.
2. **When the trials end**: after three batches in a row with no such fault. The batches run one at a time until then.

**What we need from you**: your yes to the ten changes and these two proposals, or what you would change.
