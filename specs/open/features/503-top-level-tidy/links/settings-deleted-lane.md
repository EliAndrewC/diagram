### {T} (the five finished switches of the lane and the builders, a deletion alone)

- **Serves**: FR-023, FR-002. **Kind**: `docs/tooling`, for a tree that compiles nothing; not held for low priority (FR-001).
- **What goes**, by `sorting/settings.md`, asked again by `git grep` first: `run-dispatch` (`runner`), `lane-dispatch` (`runner`), `hand-in-ref` (`branch`),
  `start-base` (`develop`) and `hand-in-base` (`staged`), each finished at the value in brackets. Of each: its entry in `switches.json`, its rows in
  `knobs.json` and `built_in.json`, its reader in `tiers.rs`, and at every site that asks it the way not chosen with the question itself: `if !knob
  { return }` goes whole, and `if knob { A } else { B }` leaves `A`. Then the fixtures, targets and shell that set or read it.
- **How**: a switch at a time, the smallest first; one task, or several where one switch fills a hand-in (`hand-in-base` stands in 122 Rust files, measured
  2026-12-25 (`git grep -l hand-in-base -- "rust/*.rs"`, counted)). What a switch's default was does not matter once it is gone.
- **The reason**, on the hand-in's line `Deletion safe:`: what settled each, and what the search showed.
- **Not lost**: each switch's `why`, author and date, in the record `sorting/settings.md` names; the GM's own words in a dated rulings file here (FR-023).
- **What is left**: a switch with a site that needs code rewritten is taken out of the hand-in, and T70's section names it and the site.
- **Beside `links/settings-deleted.md`**: both take rows out of the same lists; where they meet, the later hand-in takes its own rows out again.
- **Done**: `make tiers` shows none of the five, and the lane and the builders do what they did with each as it stood.

### {T} Approach (checklist part A)

1. **The goal, in the world.** The lane and the builders work one way, with no switch that says so.
2. **The constraints.** FR-002: a deletion alone, its reason stated; FR-023: no reason, author or date lost.
3. **Where each comes from.** G: his words of 2026-12-25, 5:34 PM, and his ruling in S1513. O: `sorting/settings.md`.
4. **Do they describe the world here?** The sites are listed again by `git grep` when the task starts, since they change daily.
5. **The order.** Before T70.
6. **The exits.** Green: the hand-in takes it as deletions, and `make builder-checks` and `make static` pass. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** A site whose removal adds or changes a word: it is no deletion, and goes to the task named under "What is left".
8. **The budget.** One landing a task.
9. **Done, measured.** What "Done" names, printed before and after.
10. **Before moving a constant.** N/A: no constant moves.
11. **Before fitting things into room.** N/A: nothing is fitted into room.
