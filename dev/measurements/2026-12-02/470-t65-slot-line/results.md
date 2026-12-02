# 470 T65: the build-slot line priced on the day's samples (measured 2026-12-02)

The question (470 T65, from T62): `SLOT_LINE` (3.0 build-slot wait minutes a tree-hour) sits under the floor's own reading, so a
slot step is rarely given back even on its own mirrored reading. Should the line read only the waits builders cause, or move?
Price each option by the day's mean builder count, and check it against 470 T45/T48's measured memory peaks.

**The answer.** Move the line to 6.0 (a builder waiting 10% of its time). On the day's samples it takes the mean stepped count from
2.34 to 2.94 (2.80 with the readings scaled to the count). Reading only the waits builders cause gives 2.58 at 3.0, but the
sampler cannot read it live yet (below). Memory is unchanged: the memory downs come first and still step the count.

## Method

```
S=/diagram/.clones/diagram-backlog/.git/l7r-events
cat $S/*.jsonl | tr -d '\000' | grep '"ev":"Phase"' | grep '"t0":"2026-12-02T\(0\|1[0-3]\)' > phases.jsonl
python3 -I replay.py $S/samples/mem-samples.jsonl phases.jsonl > replay.out
python3 -I bycount.py $S/samples/mem-samples.jsonl $S/samples/sampler.log $S/samples/mem-samples.1.jsonl > bycount.out
python3 -I mem.py $S/samples/mem-samples.1.jsonl $S/samples/mem-samples.jsonl > mem.out
```

`replay.py` is 470 T62's replay (`470-t62-replay.py`, the sampler's rules under T62's per-reason ups) with the slot reading
swapped per option. Its `now` row gives T62's 2.34 again, which checks it. The window is T62's: 2026-12-02 00:00:06Z to
13:38:58Z, 4,628 samples.

- **Builder-caused reading.** Each second a builder's pool tree waited is split among the other trees then holding a slot.
  A hold is a `build`, `tool-build`, `cover-build`, `prewarm` or `lint` Phase line, less the holder's own waits. The reading
  is multiplied by the share of its window's wait-seconds that fell to other builders' holds.
- **STATIC** uses the readings as recorded. **MODELED** applies where the replayed count c is above the trees the sample held
  h. There it scales the slot reading by the day's median at c over the median at h, and adds 0.25 GiB a tree to the memory
  readings (470 T40's 0.2 to 0.3).

## Who holds the slots while builders wait

There were 479 builder wait-minutes. Other holders were seen in 94% of them. Split by the holders then:

| holder | share |
|---|---|
| other builders | 63% |
| correctness tier | 20% |
| lane | 13% |
| coordinator's clone | 5% |

T62's figures (65 / 15 / 15 / 5) counted builds, tool builds and coverage builds only. So 37% of a builder's waiting is on
slots that no step down frees.

## The reading by trees held

| trees held | samples | median | over 3.0 | builder-caused median | builder-caused over 3.0 |
|---|---|---|---|---|---|
| 2 | 615 | 3.9 | 54% | 1.9 | 43% |
| 3 | 1,360 | 5.2 | 69% | 2.8 | 47% |
| 4 | 1,736 | 7.0 | 76% | 4.1 | 64% |
| 5 | 493 | 7.9 | 85% | 4.7 | 76% |
| 6 | 331 | 10.9 | 95% | 7.7 | 92% |

## The options priced (mean stepped count, 00:00-13:38Z)

| option | static | modeled | steps (static) |
|---|---|---|---|
| now: every wait, line 3.0 (470 T62) | 2.34 | 2.33 | 16 |
| line 3.9 (the 2-tree median) | 2.42 | 2.35 | 18 |
| builder-caused, line 3.0 | 2.58 | 2.58 | 21 |
| line 5.2 (the 3-tree median) | 2.69 | 2.63 | 26 |
| falsifier: a slot step given back an hour on where the reading is no lower, the slot down then off an hour | 2.71 | 2.71 | 39 |
| builder-caused and falsifier | 2.76 | 2.75 | 28 |
| **line 6.0 (adopted)** | **2.94** | **2.80** | 32 |
| builder-caused, line 3.9 | 3.00 | 2.78 | 32 |
| line 6.7 (about the 4-tree median) | 3.07 | 2.93 | 34 |
| line 9.0 | 3.19 | 3.02 | 40 |
| builder-caused, line 5.2 | 3.19 | 3.04 | 36 |
| no slot down at all | 3.46 | 3.34 | 36 |

At 6.0 the memory downs went from 2 to 5 (static) and 7 (modeled). That is the memory reading doing its job at a higher count.

## The count does not hold the trees (bycount.out, 2026-12-01..02)

| stepped count | samples | mean trees held | reading median | over 3.0 |
|---|---|---|---|---|
| 2 | 6,793 | 3.9 | 9.5 | 84% |
| 3 | 667 | 3.1 | 4.1 | 58% |
| 4 | 1,035 | 2.3 | 1.6 | 37% |
| 6 | 2,249 | 1.4 | -0.0 | 4% |

At the floor of 2 the pool held 3.9 trees on the mean, the most of any count. A low count is mostly the reading's effect, not its
cause.

**The falsifier, per slot step.** For each step, the mean reading 10 minutes before is compared with the 10 minutes ending an hour
after. It was lower for 8 of 11 steps, so the step down is not falsified as a rule. Of the 3 that were no lower, 2 were 12-01
21:27Z and 21:37Z, where the reading rose to 31 and 42.

## Memory (mem.out; 470 T40, T45, T48)

| trees held | max shared used, GiB | samples past 9.3 GiB |
|---|---|---|
| 2 | 8.97 | 0 |
| 3 | 9.74 | 3 |
| 4 | 8.33 | 0 |
| 5 | 9.78 | 5 |
| 6 | 8.70 | 0 |

Every sample past 9.3 had the workspace coverage build live (12-01 19:27Z, 12-02 08:42Z). That is the holder 470 T48's lever binds
to both wide slots at `-j 10`, priced at 8.8 GiB worst with the small lane. The compiles are bounded by the slots (2 wide, 1
small), not by the count. A tree adds 0.2 to 0.3 GiB (470 T40), and the shared cap's and the handout's memory downs are
`Reason::ALL`'s first. They step the count down whatever the slot line says.
