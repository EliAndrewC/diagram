# Stage 3 estimated: what it takes to remove the ties between the factory and the maps

For the GM (FR-008, SC-002; F532.T05), and for the amendment that plans stage 3. Measured 2026-12-28 with `make split-count` and its `TIES=` lists on
base 98f1541387; a figure got another way says so. The count changes with each landing.

**In short: about 50 to 120 tasks.** The spread has one main cause: whether the made-up examples in the tests can be changed by a program, many files at a
time, or need reading file by file. One trial task on a single package would settle that, and should come first.

**After the trial (F532.T09, the same day): about 80 to 120 tasks, before T11.** A program cannot do it: on `rust/gate/crates/review_owed` it changed 699 of the 852 ties in
tests, and 98 of 191 tests then failed, since most names are what the code compares with. So the 3 tasks below are out and the 36 stand. But the trial also found
most of that crate to be map work sorted as the factory's: put on the maps' side, 1,153 of 14,488 ties went in one task, with 47 of them read by hand. The task took a builder 15 minutes. If other crates are
like it, the number falls; F532.T11 read them. The figures are in `docs/process/MAP_DECISIONS_MARKED_APART/measurements/2026-12-28/f532-one-crate-trial/results.md`.

**After the other crates were read (F532.T11, the same day): about 75 to 112 tasks.** 35 modules and 16 suites and scripts more were map work, and are on the maps' side now: 11,819 ties
stand where 13,334 did, and 809 files with ties in tests and comments alone where 842 did. So the rest of the gate was no second `review_owed`: most of the saving had been made.

| what | tasks | rests on |
|---|---|---|
| the list by which a project hands over its checks, guards and commands, and the code that calls them | 8 to 14 (GUESS) | 364 ties, 236 of them working, from 220 and 102: the 35 modules are called from the factory's code |
| one place in the settings for names, and its reader | 1 to 2 (GUESS) | as below |
| working names and words | 12 to 21 | 308 files not written by a program, at 15 to 26 a task |
| tests and comments alone | 31 | 809 files at 26 a task, each read |
| decisions and documents | 15 to 26 | not counted again |
| the maps' files holding factory matter | 4 to 6 (GUESS) | 50 files, from 47 |
| the renaming | 4 to 12 | not counted again |
| **all** | **75 to 112** | |

The figures are in `docs/process/MAP_DECISIONS_MARKED_APART/measurements/2026-12-28/f532-other-crates/results.md`. What follows is the estimate as it was given.

## The sort

| | factory | map project | project settings | unplaced | all |
|---|---|---|---|---|---|
| files | 18,533 | 27,410 | 67 | 1 | 46,011 |
| process decisions | 200 | 98 | 0 | 0 | 298 |
| open tasks | 649 | 127 | 1 | 1 | 778 |

The one unplaced file is a standalone task filed since the sort was finished.

## The ties, and how each kind goes

A tie is one name on one line. "Working" ties stand in what runs or is followed; the others stand in comments, in tests, or in records of work done.

| kind | ties | working | comments | tests | records | how it goes | tasks |
|---|---|---|---|---|---|---|---|
| factory code built on the maps' code | 230 | 112 | 0 | 118 | 0 | the project hands `karo` a list of its own checks, guards and commands, and `karo` calls what is listed | 7 to 11 |
| factory code naming the maps' folders and files | 4,706 | 521 | 224 | 3,961 | 0 | the names move to the project's settings | with the next row |
| factory code naming maps, research or the setting otherwise | 10,320 | 1,674 | 1,393 | 7,253 | 0 | the same; the tests take made-up names | 19 to 63 |
| factory decisions and documents naming any of these | 127,650 | 10,651 | 0 | 0 | 116,999 | reworded, or written anew by their program | 15 to 26 |
| the maps' files holding the factory's rules or code | 465 in 48 files | 294 | 58 | 113 | 0 | each file is split in two, or its general part moves | 4 to 5 |
| the maps' code built on factory code | 639 | 429 | 0 | 210 | 0 | stays | 0 |
| apart from the ties: `l7r` and `diagram` in the factory's files | 64,380 | 13,304 | 2,325 | 15,979 | 32,772 | one renaming, by a program | 4 to 12 |
| **all** | | | | | | | **49 to 117** |

## What the numbers of tasks rest on

- **The size of a task.** Of the 2,509 commits on `develop` since 2026-12-21 whose subject opens with a task's id, the middle one changed 15 files and a
  quarter changed 26 or more (`git log --shortstat`, filings and withdrawals left out). Work that needs each file read is reckoned at 15 to 26 files a task.
- **A renaming is larger.** 503 T62 renamed a package, its program and its command in one task of 398 files. Work that a program can do is reckoned at that.
- The splits below that rest on neither are a reading of the code, and are marked GUESS.

### Code built on the maps' code: 7 to 11 (GUESS, from reading the 84 working lines in code and what the 28 in `Cargo.toml` files name)

- The list itself, by which a project hands over its checks, guards and commands: 1 to 2.
- Guards: 22 lines, for 7 guard modules that the factory's guard program names one by one: 1 to 2.
- Checks, in `rust/gate/crates/checks`: 1. The maps' measurements, in `measure` and `trials`: 1.
- The reviews a landing waits for, in `review_owed`, with `glyph.rs`: 1 to 2.
- The arbiter, the bundles and the landing tools, which ask what research or map work is still owed: 1 to 2.
- General helpers that only stand among the maps' files, `core/src/record/units.rs` first: 1. They move to the factory.

### Code naming folders, files and words: 19 to 63

- One place in the settings for these names, and its reader: 1 to 2 (GUESS).
- The working ties, 2,195 in all. 247 of them are in lists that a program writes, and go by themselves. The rest are in 380 files: 15 to 25.
- Another 947 files hold ties in tests and comments alone: 3 if a program can change them, 36 if each must be read. **This is most of the spread.**
- Of 40 working word ties drawn at random and read, 4 were in the generated `Cargo.lock`. Of the other 36, 23 were names in a list or a constant, which
  become settings; 6 were behavior made for the maps, which needs a design; 4 looked like no true tie, such as a feature's own `research.md`; 3 were made-up examples.
  With so few read, these shares are rough.

### Decisions and documents: 15 to 26

- 5,955 of the 10,651 working ties are in files that a program writes, such as each decision's `refs.json` and the claims index: 1 task (GUESS), for the programs.
- 1,817 are in 374 files written by hand, those of 111 decisions among them: 14 to 25.
- 1,941 are in open tasks and features, and 938 in histories, audits and saved measurements. They need no task if the reading below is accepted.

### The maps' files holding factory matter: 4 to 5 (GUESS)

The half of `rust/gate/crates/claims` that reads process decisions, 15 files: 1 to 2. The `record` and `pages` packages: 1. The agents' files, the guides and the
rest: 2.

### The renaming: 4 to 12

31,608 of the names are outside records, in 4,542 files. Four tasks if it is split by what is renamed: packages and programs; the `L7R_` variables; the folders of
live state under `.git`; documents. Twelve at 398 files a task. It touches so many files that it would collide with every builder's open work, so it is best
done in the pause for the move, which FR-015 allows, and not before.

## What stays, and what it tells

The maps' code uses 24 of the factory's packages outside tests, most of all `core` (100 lines), and `text`, `base` and `os` among the guards' shared ones (184). Those are what
the map project will need from its fixed version of `karo`.

## To settle before stage 3 is planned

1. **Records of work done.** SC-004 asks for no tie of the first five kinds. Read to the letter, that means rewriting 116,999 mentions in records of finished work. This
   estimate takes it that records, histories and open tasks are left as they are.
2. **The trial.** One package first, tests and all, to learn how many files a task can take. `review_owed` is a fair choice: it holds every one of the first
   three kinds.

## How long

Not estimated. In the 48 minutes to 23:11Z on 2026-12-28 builders finished 18 tasks of all sorts (`make pace`). At that rate 49 to 117 tasks are 2 to 5 hours of all the builders'
time, but that is a floor: many of these tasks wait on another, some are larger than usual, and other work goes on beside them.
