# Why the guard crate's tests take three times as long under the default temp directory (feature 451 T365, measured 2026-11-26)

Measured in the pool tree `diagram-backlog-t270`, 22 cores, 2026-11-26 17:54 to 18:25 EST (22:54 to 23:25Z), load 3 to 23 (other
builders ran throughout). No source file changed. Every script and raw output named here is in this directory.

## Parts

This file is split by its own headings into 2 parts, each within the 20,000-byte bar (484 T05); a section is read in the part that holds it:

- [part-1.md](t365-results/part-1.md): The answer in five lines; 1. The cause; 2. Who else pays; 3. What is in /tmp
- [part-2.md](t365-results/part-2.md): 4. The levers, priced; What these measurements changed outside this directory
