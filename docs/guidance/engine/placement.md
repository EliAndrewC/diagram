# Placement: draw order, footprints, and the keep-clear contract

**Load this file when:** You are adding a new map feature, changing where something is placed or drawn, or wondering why the placer allowed an overlap the gate then caught. Read the DRAW ORDER section before moving any placement.

The short always-on version of each rule is in the engine index, [`l7r/diagram/CLAUDE.md`](../../../l7r/diagram/CLAUDE.md).

## Parts

This file is split by its own headings into 3 parts, each within the 20,000-byte bar (484 T05); a section is read in the part that holds it:

- [part-1.md](placement/part-1.md): DRAW ORDER: read this BEFORE changing where anything is placed or drawn; CENTER vs FOOTPRINT: the three ways placement and the checks disagree
- [part-2.md](placement/part-2.md): Centers, footprints, and aggregates: which one a rule is allowed to use; Adding a new map feature: the KEEP-CLEAR CONTRACT (read this before writing the glyph); Two placer bugs of the same shape: INDEX vs POP; RANDOMNESS IS POSITIONAL OR SCOPED - never "wherever the stream happens to be"
- [part-3.md](placement/part-3.md): ROUTING A WAY THROUGH GROUND THAT IS ALREADY FULL; PLACED RIGHT, NEVER REPAIRED; RESERVE BEFORE THE HOUSES, FILL AFTER THEM: the order a stage runs in
