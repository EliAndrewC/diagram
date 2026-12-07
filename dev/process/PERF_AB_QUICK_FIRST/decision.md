# PERF_AB_QUICK_FIRST: a performance comparison ran one seed before many

## The decision

A many-seed or full performance comparison of two engines was refused until a quick comparison of the same two engines at one seed and one size was recorded, so the expensive run was not paid before the cheap one had been looked at. The GM, 2026-10-27. The record of his words: `specs/436-perf-ab-quick-first/request.md`. Retired: `make perf-ab` and `perf_ab.py` were deleted with the Python engine (feature 444 T39, ea5638968e; the target's name by feature 449 T223), and no file under the citation reader's roots runs a comparison of the kind.

## Its guards

| rule | mechanism |
|---|---|
| RETIRED (feature 449 T223, T225: `make perf-ab` and `perf_ab.py` left with the Python engine) - QUICK FIRST, FOR TIMING TOO (feature 436, the GM 2026-10-27: "if we find ourselves running everything with a lot of seeds before we have done A/B testing on just a single seed ... our makefile should probably actively prevent this"): `make perf-ab` with more than one seed or size, or `FULL=1`, refuses before it rolls unless a quick comparison (one seed at one size) of the same two engines - keyed by their code, docstrings aside - is recorded in this clone (`.git/perf-ab/quick/`); the refusal prints the quick command. It refuses a skipped step, never a timing. Escape: `PERF_AB_QUICK_OK="<reason>"`, logged as guard `perf-ab-quick-first`. | `l7r/diagram/tools/perf_ab.py` `main`; `tests/tools/test_perf_ab.py` |
