# build-slot - part 3 of 3

Part 3 of [build-slot.md](../build-slot.md), which lists every part; opened within the 20,000-byte bar (497 T12).

## A token nobody builds on is taken back (497 T12)

Adopted 2026-12-19. The shell's broker (`build-slot.sh`, `_build_slot_broker`) could block for good in a timed `read`: bash looks at
the fifo, then reads it, and a byte cargo takes between the two leaves the read waiting past its timeout (shown on bash 5.3.9 by a
preloaded `pselect` that takes the byte there: the 1 ms read stood until killed at 5 s, and without the preload it returned at once).
Where that cargo is then killed the byte never comes back, and the launcher waits on its broker at the drop, its first token held. Three
such launchers held 3 of the 4 tokens in use from about 18:24Z to 19:22Z on 2026-12-19. The broker now empties the fifo by a read that
cannot wait. Beside it, a call waiting for its first token ends a holder whose working directory is deleted and which has no compiler
under it, at two notices running, a minute apart (`rustc/slot/orphan.rs`; `build-slot.sh`'s `_build_slot_orphans`).
Falsifier: one `a compiler token taken back` line naming a build somebody still waited for, or a token held past two notices by a
process with no compiler and no directory.
