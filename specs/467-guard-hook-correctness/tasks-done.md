# 467-guard-hook-correctness - the ticked tasks, archived by `make tick` (feature 449 T142; the open ones are in tasks.md)

- [x] T28 [bugfix] the research-pointer check (rust/gate/crates/checks, research_pointers) reads 'rust/gate/crates/research/src/' as a retired page directory of the record (the one named src under research) - a substring match, not a path from the repository root: 463's plan.md:625 went red at the correctness tier's check-491 (2026-12-01) and r104 only dropped the slash; 463's steps 1, 10 and 11 rebuild that list and would turn it red again. Match a pointer as a root-relative path (on a path component boundary), red-first on 'rust/gate/crates/research/src/'. Briefed before 463's step 1
      research: rendering
      verify: DONE. fixed by repair r106 (74f7853c7d, on origin/main): a research/ under another directory counts only when its path leads back to the root
