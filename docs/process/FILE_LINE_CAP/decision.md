# FILE_LINE_CAP: no source file past 1,000 lines

## The decision

A source file past the 1,000-line bar fails the gate and the push, and the refusal prints how to split it, so a file stays small enough to read; the rule holds for every source file, in whatever language, the Makefile among them, since reading a whole file for one part costs the same in any language; the escape is for ordered data, stated in the file with its reason. The GM, 2026-08-31. The record of his words: `specs/173-files-at-human-scale/request.md`.

A file that is split becomes a directory whose `CLAUDE.md` indexes its parts, a "look here when" line each, so that a later session loads only the part it needs. The refusal prints this; nothing checks the index.

The escape is for one ordered dataset alone, such as a registry whose row order is the order of execution: cutting such a file up damages it more than its length does. No check can judge whether a file is one, so what holds the line is that the reason stands in the file, in its history and in `make audit`. A list that only repeats what the code declares is neither split nor excused, but derived: `docs/guidance/engine/rust-code.md`, "A list that repeats the code is derived from it".

## Its guards

| rule | mechanism |
|---|---|
| a source file (code in any language the tree holds, by its extension or its `#!` line, and a Makefile; a document or data is not one) past **1,000 raw lines** fails, on the gate AND on both routes to main (GM 2026-08-31: *"if any of them are too large ... then we fail the gate with a message that explains that the clone responsible for this work must split up the file in the manner prescribed in our project guidelines"*). The refusal PRINTS the procedure: the directory-module shape, the `CLAUDE.md` "look here when" index, a named exemplar package, and both carve-outs, so a reader whose file is genuinely ordered data or a derived roster is not sent to do the wrong work. The escape, for ordered data alone, is `FILE_SIZE_OK: <reason>` in the file's first 40 lines with a reason of 40+ characters, enumerated by `make audit`. The cap on FUNCTIONS is clippy's `too_many_lines` (`docs/guidance/engine/rust-code.md`, "Functions") | [`l7r-gate check file-scale`](../../../scripts/gates/l7r-gate.sh) `--selftest` then the scan, in the skill Makefile's `lint` (which the gate runs first, so it reports before the map roll is paid for) and in `sync-with-main.sh` at push time - the same two places as `check-duplicate-defs.py`; `tests/tooling/test_file_scale.py` proves each rule fires |
