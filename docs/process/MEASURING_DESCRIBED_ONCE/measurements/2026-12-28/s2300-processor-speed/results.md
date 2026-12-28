# How near processor seconds times speed is to the work done (S2300, 2026-12-28)

Load this file when: you would correct a time by the processor's speed, or doubt the limit part 3 of `docs/process/measurement.md` states.

**Asked.** The processor's power limit is lowered as it warms, so the same work takes more processor seconds. Are seconds times speed the
work done?

**How.** One fixed command at a time on one core of each kind (processors 10, 12 and 20), over and over, while the speed moved by itself
as the machine warmed and cooled (`run.py`, `fixed_work.c`): a loop in the registers, a walk through 64 MiB of memory, and `gcc -O2` on 600
functions. The core's speed is `scaling_cur_freq`; the machine's is its mean over the 22, as each sampler line holds it. The limit
was read twice: 17.5 W of a rated 28 at 06:17Z, and 33.75 W at 06:39Z, the package then at 100 C.

**Found.** `scatter` is the 90th percentile over the 10th, 1.00 where every run gave the same; `follows` is 1 where the seconds are the speed's
alone. The first table is `first.jsonl` (loops alone), the second `second.jsonl`.

`first.jsonl`, 99 runs:

| core | command | runs | slowest third: GHz, cpu s | fastest third: GHz, cpu s | scatter: cpu s | x core GHz | x machine GHz | follows |
|---|---|---|---|---|---|---|---|---|
| performance | compute | 17 | 0.67, 1.26 | 1.81, 0.45 | 3.13 | 1.05 | 1.42 | 1.04 |
| performance | memory | 17 | 0.66, 1.87 | 1.87, 1.08 | 1.82 | 1.72 | 1.41 | 0.47 |
| efficiency | compute | 17 | 0.56, 2.21 | 1.53, 0.80 | 3.47 | 1.01 | 1.21 | 1.01 |
| efficiency | memory | 16 | 0.58, 1.94 | 2.06, 1.21 | 1.86 | 2.20 | 2.13 | 0.43 |
| low-power | compute | 16 | 0.40, 3.08 | 1.53, 0.79 | 4.07 | 1.02 | 1.60 | 1.01 |
| low-power | memory | 16 | 0.40, 2.29 | 0.79, 1.63 | 1.49 | 1.67 | 1.55 | 0.45 |

`second.jsonl`, 107 runs:

| core | command | runs | slowest third: GHz, cpu s | fastest third: GHz, cpu s | scatter: cpu s | x core GHz | x machine GHz | follows |
|---|---|---|---|---|---|---|---|---|
| performance | compute | 12 | 0.71, 1.19 | 1.62, 0.66 | 3.48 | 1.02 | 1.06 | 1.01 |
| performance | memory | 12 | 0.69, 1.78 | 1.59, 1.45 | 1.48 | 2.17 | 2.19 | 0.33 |
| performance | compile | 12 | 0.71, 18.73 | 1.30, 10.42 | 1.97 | 1.08 | 1.08 | 0.96 |
| efficiency | compute | 12 | 0.60, 2.05 | 1.93, 0.63 | 3.39 | 1.02 | 1.05 | 1.01 |
| efficiency | memory | 12 | 0.57, 1.98 | 2.00, 1.24 | 1.63 | 2.22 | 2.15 | 0.37 |
| efficiency | compile | 12 | 0.61, 19.91 | 1.10, 11.84 | 2.21 | 1.09 | 1.08 | 0.93 |
| low-power | compute | 12 | 0.40, 3.08 | 1.37, 0.89 | 3.56 | 1.02 | 1.24 | 1.01 |
| low-power | memory | 12 | 0.40, 2.30 | 1.52, 1.41 | 1.79 | 2.22 | 2.25 | 0.39 |
| low-power | compile | 11 | 0.40, 28.88 | 0.87, 14.36 | 2.01 | 1.14 | 1.28 | 0.90 |


- **A compile is corrected**: its seconds follow the core's speed nearly one for one, so the product is the work done to within the scatter shown.
- **The mean speed of all the cores corrects it less well**, and worst on a low-power core, whose speed the others' do not show. It is still far
  better than the seconds alone.
- **Waits on memory are not corrected**: such a walk follows the speed by under half. The product scatters more than the seconds in five rows of six.

**Bounds.** One core of each kind, 19 minutes' speeds (06:18 to 06:37Z), a machine at a load of 38 to 85. The compile is of C, small and by one process; our
own steps are tried by S2306. A mean over ten-second samples misses a speed that moves faster, as it did here.

**Again.** `gcc -O1 -o <work> fixed_work.c`, `python3 run.py <work> <lines> <seconds>`, `python3 read.py <lines>`.
