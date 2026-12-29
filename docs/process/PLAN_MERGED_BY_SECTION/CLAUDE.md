Git merges a feature's `plan.md` section by section, a merge run by hand included, or leaves it to its text merge

A section is a `### T<n>` heading with all below it down to the next one. The driver is `karo-gate land --merge-plan`
(`rust/gate/crates/land_carry/src/carry/pull_plan.rs`); `.gitattributes` names it for `plan.md` and its numbered parts, `plan/<n>-*.md`.

- `sections_kept_whole`: in every `git merge`, whoever runs it, a section only one side added or changed is taken whole from that
  side, by the section rule `make carry` uses.
- `rest_left_to_git`: the driver writes nothing, and git's text merge runs in its place, where one side archived a section the other
  changed, the base holds a conflict's lines, the two commits have more than one merge base, or the section rule stops. It stops where:
  - both sides changed, added or replaced one section differently, or one removed a section the other changed.
  - both changed the words before the first section. Text further down belongs to the section above it.
  - one side holds a heading over two different texts, or has archive markers among the words of a section the other changed.

  Where that marks a conflict, settle it by hand: give each heading its own body, never two
  headings over one.
- `git_merge_alone`: in a cherry-pick or a `git merge-tree` the driver steps aside in the same way. The tools that run those settle
  a plan by their own rules once git stops.
- `set_for_every_tree`: `make git-settings` sets the driver in the git config every tree shares. It runs the gate binary there is,
  however old. With no driver set, or a binary that lacks the verb, git's text merge runs.

It refuses nothing, so there is no escape.
