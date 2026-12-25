# Feature 489 - request

The GM's words this feature comes from.

<!-- request split into request/ (477 T294): the GM's words, whole dated sections, in the parts listed below -->

Load this file when: you need feature 489's request - the GM's words verbatim, the request and every amendment - or are sent to one of its sections. Past the md-size bar (20000 bytes) its dated sections moved, whole and in order, to the parts below (`make request-split`, 477 T294); a section added since stands after the index's end. Read the part whose headings hold the section you need; a reader of the whole request reads every part in order, then what follows the index. A part is his writing: never edit one.

- `request/01-2026-12-16-close-out-a-long-lived.md` (18293 bytes)
  - 2026-12-16: close out a long-lived feature, a 100-task cap until the process reviewer looks
  - 2026-12-16: moving the open tasks while they are being worked
  - 2026-12-16: measurement tasks rank right after showstoppers
  - 2026-12-16: the map code switched off while the process work runs
  - 2026-12-16: map code kept apart from the process tooling; the extraction later
  - 2026-12-16: Rust build suggestions from another system (not the GM's directives)
  - 2026-12-16: how fast a test should be
  - 2026-12-16: test speed the primary focus, stopped by measurement
  - 2026-12-16: the lower-priority build suggestions kept for the reviewer; tests then compilation before other work
  - 2026-12-16: mechanical methods before reading, by default
  - 2026-12-16: big savings for little effort first, on principle
- `request/02-2026-12-17-validation-off-promotion-and.md` (2054 bytes)
  - 2026-12-17: validation off, promotion and builders on

<!-- the index ends here: a section below it was added since the last split and follows every part -->

## 2026-12-17: a hook never compiles the gate (489 T01)

> skip the hook if it's not compiled while then checking to see if a compile is in process, and then if it's not, then we can kick one off ... it's okay if we skip a few hooks at the very beginning of a session in a new container

(the GM, 2026-12-17, as 489 T01's task line quotes him - a hook-time gate query skips where no gate is built and starts one detached build where none runs)

## 2026-12-18: validation back on

> Sounds good, thanks.  This is probably as good a time as any to turn the validation queue back on then.  There's less stuff competing for RAM and CPU and disk usage and such, and the extra validation will shake out any required followup tasks overnight.

(the GM, 2026-12-18 ~03:4xZ)

## 2026-12-18: the GM approves the move's further successors

> I see - yes I approve the creation of these new features.

(the GM, 2026-12-18, answering 489#0: approve features 492, 493, 494 and 495, the further successors 489 T07's move claimed)

## 2026-12-16: what makes the reviews crate's tests take that long (493 T34)

> Okay. Um, I think we have some kind of checks that are automated to test whether any individual unit test ends up taking a long time, don't we? Or is that something that I'm misremembering, and therefore it didn't catch this because it doesn't exist? Or is this a case where, like, there are just a whole bunch of tests, and so the number of tests somehow made it take this long? Like, what actually is making it take that long? And, uh, I think as we go and figure this out, you should add it to the process reviewer notes, just so that we know that it's the kind of thing that the process reviewer will eventually be able to handle.

(the GM, 2026-12-16 ~15:1xZ, copied from feature 477's request, where the task was T622 - RN-193)

## 2026-12-16: merge conflicts in generated files (493 T24)

> Sure, merge conflicts will never go away completely, but e.g. generated files could surely avoid them since we design the generation process, right?  And it sounds like the rest are being handled?

(the GM, 2026-12-16 04:27Z, on 477 T577's measurement of what stops merges; the task was then 477 T592)
