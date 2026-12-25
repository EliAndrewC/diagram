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
