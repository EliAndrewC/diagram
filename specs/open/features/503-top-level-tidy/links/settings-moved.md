### {T} (`docs/settings/` to `.settings/`, behind a link)

- **Serves**: FR-027, FR-023.
- **What changes**: `git mv docs/settings .settings`, and the checked-in link `docs/settings` to `../.settings`. Each file keeps its present format and
  its text, but for the relative links of its `CLAUDE.md`. No code changes: a site found to need it goes to the task before this one.
- **Handed in from a builder's tree that compiles**: a documentation tree's hand-in takes no moved data file.
- **Trees at work**: one on an older base has the folder itself at the old path, one on a newer base the link, so every reader still on the old path
  finds its file in both.
- **After it lands, by the session**: one knob set by `make tiers` and set back, read from `/diagram`, the coordinator's tree and a pool tree.
- **Done**: `make tiers` and `make switches` print the same before and after, and `git ls-files docs/settings` gives the link alone.

### {T} Approach (checklist part A)

1. **The goal, in the world.** The settings stand where he asked for them, and nobody at work notices.
2. **The constraints.** FR-027: the move and its link alone. The policy's content unchanged.
3. **Where each comes from.** G: his words of 11:10, and of 2026-12-25, 5:41 PM. O: the trial of a link, and what it does not serve, 2026-12-25.
4. **Do they describe the world here?** 152 commits touched the folder in the seven days 2026-12-18 to 2026-12-24, measured 2026-12-25 (`git log --since=2026-12-18T00:00 --until=2026-12-25T00:00 --oneline -- docs/settings`, counted). So work begun before the move will meet it: an edit and a new file follow it, a deletion stops as a conflict and is made again at the new path.
5. **The order.** After the task that teaches both paths; before T70 and T71.
6. **The exits.** Green: `make builder-checks` and `make static` pass. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: the folder is moved whole.
8. **The budget.** One landing a task.
9. **Done, measured.** The two printings compared.
10. **Before moving a constant.** N/A: no constant moves.
11. **Before fitting things into room.** N/A: nothing is fitted into room.
