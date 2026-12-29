# Which agents can run on Sonnet 5.6 (S2582, 2026-12-28)

The GM, 2026-12-28: Sonnet for what follows a procedure or asks whether something was done; "anything that involves real analytical work
should remain on Opus". Price is in fresh Opus tokens by S2536's weights, Sonnet at half, every cache write at the 5-minute rate (`price.py`).
The answer key is `known.md`. It holds the first three cases as written before any run, and the other three as added before their own runs.

## The answer

| agent | on Sonnet | verdict | price a run, Sonnet against Opus |
|---|---|---|---|
| plan review of a task's section (`spec-fidelity`, MODE 4) | medium: right in 9 of 9 runs, three cases | PASSED; three more cases, then the move: S2609 | 143 k against 227 k, 37% less |
| `coverage-check` | medium and high: missed the known gap in 3 of 4 runs | FAILED; back to Opus: S2610 | 109 k against 206 k |
| `builder-step-check` | medium and high: refused a sound page in 5 of 6 runs | FAILED; back to Opus: S2610 | 79 k against 209 k |
| `session-desk` | nine live runs read, no replay | nothing done wrong; stays on Sonnet | 91 k against 216 k (live, cache at its real rate) |
| `pace-look` | not tried | stays on Opus | - |
| `tier-cycle`, `spec-cycle`, `verdict-apply` | no run on Sonnet yet | not known | - |
| builders of plain measurements | on Sonnet since S2591, none read | not known; `docs/process/audits/builder-model.md` | - |

The two marked FAILED were judged by the older rule, every known finding in every run. Both stay on Sonnet since (S2610): `coverage-check`, now
`note-mark-check`, by the GM's bars, and `builder-step-check` once S2625 had put its questions anew.

Sonnet did not take twice the tokens here, as it had on `escalation-check` in November.

## The runs

| case | what is known | Sonnet medium | Sonnet high | Opus, run again |
|---|---|---|---|---|
| plan review S2087 | blocked: 489 T77 or 501 T72, and S1788, left out | 3 of 3, no other block | - | 3 of 3 |
| plan review S2532 | sound | CLEAR 3 of 3 | - | - |
| plan review S2544 | blocked: one in five is the GM's to allow; the 12 of 14 lost | 3 of 3 | - | - |
| coverage, RN-125 | PARTIAL in both recorded runs | missed, 1 run | found in 1 of 3 | - |
| coverage, six items both runs passed | CAPTURED | all passed | all passed, 3 runs | - |
| steps, `light.md` | adopted | refused in 2 of 3 | refused in 3 of 3 | adopted in 3 of 3 |
| steps, `repair.md`; `rust comments` | refused | refused in 3 of 3, each | refused in 3 of 3, each | refused in 3 of 3, each |
| steps, `rust format` | refused | refused in 1 of 3 | refused in 1 of 3 | refused in 2 of 3 |

- **Opus is not steady on steps.** Of the eight steps judged, its four runs split on five: `common.md`, `common-end.md`, `fix.md`,
  `builder-report-format.md` and `rust format`. Only the three it is steady on tell the models apart, and Sonnet fails one.
- **Nor on notes.** Two recorded Opus runs on the same ten items, their bundles alike but for some lines, disagreed on two (RN-123, RN-255).
- **What Sonnet got wrong is one kind of thing.** It took the words before it for the fact: a rule that comes near a note for one that answers
  it, a count of an occasion for no count of a fault. On `rust format` it took the row's own figure where the recorded run timed the step again.
- **It also found what Opus passed over.** In the first setup of S2087 it blocked on a real fault in `again/ran.rs` (S2612). At least one of the three Opus runs named it, as a note.

## Whether parting a check from its judgment pays

- **Plan review**: yes, by mode. MODE 4 passed whole, the judgment in S2544 with it; modes 1 and 2 weigh the GM's words, were not tried, and stay.
- **Coverage-check, builder-step-check**: no. The part that failed is the judgment, and what is left (is a figure there, is a sum there) is a program's.
- **Desk**: it needs none. **Pace-look**: nearly all of it is finding a cause.

## How far to trust it

- **Three plan reviews, one of them sound.** No miss in 9 runs leaves room for one in some 28% of runs (the 95% bound).
  The runs of one case are not independent, so the room is wider.
- **S2544's other blocks were not counted**: its tree lacked the change's code. All three runs blocked on more than the recorded one did.
- **No plan verdict could be recorded**: the task's section was not in the replayed tree. Each run spent some calls on it, on both models.
- **One setup was unfair and is left out**: the first run of S2087, whose tree lacked the change's card. It found the known gap too.
- **The desk was read by its commands and replies**, by one reader. Nine runs in 27 minutes. One ended on a line that was no report, as one
  of 104 Opus runs did.
- **`pace-look` and the desk were not replayed**, since they file, hold and close things in the live lane; no sandbox could be had here.
- **Some clones compiled a gate** when a replayed agent called `make`. Nine runs were ended for it, or for a wrong setup, and begun again; they are in
  no figure. A few others waited through such a build and stand: it lengthened their time, which is why no time is given here.
- **Spent**: 6.8 M of price on finished runs, by the real cache rate; the stopped ones were not summed. The limit was 15 M.

## Again

`scripts/gates/l7r-gate.sh measure model-trial prepare <transcript> <out> --model claude-sonnet-5-6 --at <commit>`, then what S2614 lists by
hand, then `python3 price.py <run.json>...`. The replies stand until the sweep takes them in `/diagram/.git/l7r-tmp-kept/builders/standalone-s2582-trial/`.
