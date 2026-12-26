# What an ordinary build may borrow of the kept compile places (511 T14, 2026-12-23)

Load this file when: you are judging or re-measuring the places never lent (`KEPT` in `rust/gate/crates/rustc/src/rustc/slot/policy.rs`).

**The answer.** The critical path's two places, `token-0` and `token-1`, are lent to no ordinary build. In a replay of two days the critical
path's waits for a first place fall from 113 to 328 minutes to none on the busy day, and from 16 to 88 minutes to 3 to 7 on the other.
**Ordinary builds pay for it**: their time from asked to done is 23 to 55% longer on the busy day and 5 to 22% on the other.

Keeping back `token-0` alone is cheaper: 7 to 26% longer on the busy day, and the critical path's waits as low. It is not what was built,
because it leaves the fault the task names: a critical build that begins beside borrowers can stand on that one place, and a second
critical build on none. The plan review refused it for that (2026-12-23). The policy's word `one` turns it on.

The two designs the task named, read as it words them:

- **Taking a place back as a compiler ends** is what the pool has done since 497 T91: while a critical build is short of a place, no
  byte an ordinary build's cargo returns is lent again. The wait of 2026-12-23T03:54Z happened with that live. Cargo returns a byte only
  when it has no crate ready (497 T91 on a real cargo: 12 crates ready, one byte back after the 12th), so there is nothing to take.
- **At most two kept places a build** changes little and in no one direction: the critical path's waits move by -56 to +35 minutes. Two
  builds of more than one crate ran beside 10,253 of the busy day's 10,452 seconds of critical waiting, and two such builds borrow all four.

## The replay

Minutes over the day, critical and ordinary (`wide`) builds; the range is over three guesses at how many compilers one build uses (2, 4, 6).
Every row, with the short lane's, is in `out.txt`.

| rule | critical wait | critical, asked to done | ordinary, asked to done | the day's last build ends after |
|---|---|---|---|---|
| **12-22T11:00Z to 12-23T11:00Z, 2,213 calls** | | | | |
| all lent (before) | 113 to 328 | 693 to 799 | 4,638 to 5,529 | 22.1 to 22.8 h |
| at most two a build | 113 to 305 | 693 to 794 | 4,806 to 5,529 | 21.9 to 22.7 h |
| one never lent | 0 | 576 to 595 | 5,716 to 6,084 | 22.0 to 22.3 h |
| **two never lent (built)** | 0 | 517 to 563 | 6,822 to 7,385 | 23.1 to 23.4 h |
| **12-21T11:00Z to 12-22T11:00Z, 3,778 calls** | | | | |
| all lent (before) | 16 to 88 | 623 to 648 | 2,500 to 3,426 | 23.3 to 25.0 h |
| at most two a build | 16 to 113 | 623 to 667 | 2,525 to 3,134 | 23.3 to 25.0 h |
| one never lent | 1 to 17 | 565 to 633 | 2,646 to 3,197 | 23.6 to 25.0 h |
| **two never lent (built)** | 3 to 7 | 543 to 635 | 3,050 to 3,581 | 24.5 to 25.4 h |

Beside one kept back, two saves the critical builds 32 to 60 more minutes on the busy day and costs the ordinary ones 928 to 1,488 more.
What is built is the task's second design with its limit on all ordinary builds together, two of the four kept places, in place of two a build.

## Promotion's waits before

`waits.py` of `docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-22/502-t51-tier-joined/`, 2026-12-22T11:00Z to 12-23T11:00Z: 102 runs, 744 compiling
builds, 10,284 s waiting. The task's own window, 12-21T21:55Z to 12-22T21:55Z, held 4,143 s.

## How far to trust it

- THE MINUTES ARE NOT A FORECAST: with everything lent the replay's critical waits are 113 to 328 minutes where 174 were observed. The
  busy day's order of the rules held at every guess; the other day's ordinary builds moved both ways.
- GUESSES: how many compilers a build uses; a borrowed place held to its build's end; no slowdown for cores or memory; a tree's next
  call asked as long after its last as that day.
- Left out: 9 `rust-compiles` calls, whose lines count no crates and so look like the research record's checks. The other day has 2,563
  memory samples to the busy day's 5,553, so its builds' work is known less well.
- Tested on a scratch pool, not under the live load: a critical build finds both kept places free beside a build that borrowed all it may.
- NOT MEASURED: the after. It needs a day with this in the trees' tools.

## Run again

`extract.py <out.json> <from> <to>` of `docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-20/494-t22-slots-or-tokens/`, then `replay.py <out.json>`.
