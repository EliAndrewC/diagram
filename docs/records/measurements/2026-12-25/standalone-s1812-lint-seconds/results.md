# Why validation's lint takes 14.3 s a crate (S1812, 2026-12-25)

Load this file when: you are changing how validation's lint compiles, or asking why any build of the lane's is slower than it should be.

**The answer.** The machine, not the lint. The landing's lints took 14.3 s a crate after the coverage beside them had ended, waits for a
place taken out. While the processor was free and neither disk nor memory stalled, a lint took 6.6 s, its crate's own quick time. Memory
that stalled and a processor that was short account for the rest. Nothing in `lint.rs` would mend that, so no code is changed.

## The three suspects

685 whole lints in 43 landing runs of 2026-12-18 to 12-22, read from the landing tree's step lines (`split.txt`, `steps.txt`). S1781's page
counts 731 crates in 49 runs, since it takes in the lints that were under way when the coverage ended.

| suspect | what was found |
|---|---|
| crates compiled again | not it: 528 of the 604 green lints compiled one crate, their own, and still took 11.9 s each |
| compilers lent | not measured by itself; with one crate to compile there is little for a second compiler to do |
| load | it: see below |

Asking whether anything is left to compile (`slot-tell`) was looked at too: 485 s of 14,855, 3%.

## Load

489 green lints that compiled one crate, each set beside the memory sampler's readings of those seconds (`machine.txt`). "Quick" is the
quickest quarter's time of the same crate.

| processor | stalled | lints | s a lint | times its quick time | s over quick |
|---|---|---|---|---|---|
| free | nothing | 128 | 6.6 | 1.04 | 36 |
| free | disk alone | 11 | 10.1 | 1.67 | 45 |
| free | memory | 153 | 12.1 | 2.10 | 970 |
| short | nothing | 75 | 12.1 | 2.09 | 475 |
| short | disk alone | 15 | 14.3 | 2.24 | 119 |
| short | memory | 107 | 16.7 | 3.01 | 1,193 |

- Over quick they spent 2,838 s, 5.8 s a lint. The gap the task was filed for is 5 to 6 s a crate.
- 2,163 s of it, 76%, fell while memory stalled, and 1,787 s, 63%, while the processor was short. The two overlap, so they do not add up.
- One run, from 2026-12-22T05:40Z at a load of 94, took 6.3 times the quick time and holds 747 s of it. Without that run the rest took 1.76 times.

## It still stands

`days.txt`: on 2026-12-25 memory stalled in 42% of the samples and the processor was short in 89%, against 31% to 55% and 26% to 77% over the
five days above. Validation has been held since 2026-12-22, so no landing's lint has run since.

**Limits.** "Short" is the host's processor pressure at 5 or more over ten seconds, "stalled" its disk pressure at 10 or its memory pressure
at 1: all three are GUESSES at where to cut. The samples show what stood beside a slow lint, not what caused it. S1781's own runs, 8.2 to 9.3 s
a crate at loads of 12 to 48, touched crates without changing them, and are not like a landing's; why they were that quick at such loads is not
settled.

## What was decided

- **Turned down**: any change to the lint's passes, for the time is not theirs.
- **Left to open tasks**: what stalls the disk and memory, S1804; how far builders yield the processor, S1329.
- **Reopens**: `docs/process/audits/landing-phases-and-steps.md`, its S1812 entry.

## Run it again

`split.py`, `steps.py`, `machine.py` and `days.py`, in that order, each with its command in its first lines. The sampler keeps about a week, so
`machine.py` cannot be run on these days much after 2026-12-25; `machine.txt` is what it said.
