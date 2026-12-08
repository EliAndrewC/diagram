# `/diagram` iteration timings - part 2 of 3

Part 2 of [timings.md](../timings.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T38).

## Ledger

### 2026-08-15

*22 cpus, python 3.14.4, resvg 0.46.0, at commit `60f62b0` - 28 map gen scripts (24 hand-authored + 4 scripted), 2863 tests.* Baseline. First block with breakdowns.

| loop / part | what | wall clock | share |
|---|---|---|---|
| **`hamlet_gen_gate`** | scripted hamlet: one map, generated + gated + rendered (THE inner loop) | **14.2 s** | |
| &nbsp;&nbsp;↳ generate (compose + draw) | | 11.6 s | 82% |
| &nbsp;&nbsp;↳ gate (check_village, 189 checks) | | 0.7 s | 5% |
| &nbsp;&nbsp;↳ render PNG (resvg) | | 1.9 s | 13% |
| **`cohort_4`** | cohort of 4 hamlets (does a fix generalize?) | **44.3 s** | |
| &nbsp;&nbsp;↳ per map | | 11.1 s | - |
| &nbsp;&nbsp;*parts do not sum to the total: `per map` is the average, not a component* | | | |
| **`map_regen_minami`** | heaviest hand-authored map through `regen.py` | **15.5 s** | |
| &nbsp;&nbsp;↳ cold (cache miss: compose + draw + gate) | | 15.5 s | 100% |
| &nbsp;&nbsp;↳ warm (cache hit) | | 1.3 s | - |
| &nbsp;&nbsp;*the total is the COLD run; the warm row is what the cache buys* | | | |
| **`cohort_24`** | cohort of 24 hamlets (the bar for an archetype) | **4 min 58.7 s** | |
| &nbsp;&nbsp;↳ per map | | 12.4 s | - |
| &nbsp;&nbsp;*parts do not sum to the total: `per map` is the average, not a component* | | | |
| **`pool_sweep`** | regenerate + gate all hand-authored maps, 22 workers | **40.6 s** | |
| &nbsp;&nbsp;↳ test_a_map_is_immune_to_an_upstream_change_in_the_nu | | 32.5 s | - |
| &nbsp;&nbsp;↳ test_village_passes_gate[sawada.gen.py] | | 21.8 s | - |
| &nbsp;&nbsp;↳ test_village_passes_gate[minami.gen.py] | | 18.8 s | - |
| &nbsp;&nbsp;↳ test_village_passes_gate[kashikawa.gen.py] | | 17.5 s | - |
| &nbsp;&nbsp;↳ test_village_passes_gate[tango.gen.py] | | 17.1 s | - |
| &nbsp;&nbsp;↳ test_village_passes_gate[nagahara.gen.py] | | 15.8 s | - |
| &nbsp;&nbsp;↳ test_village_passes_gate[inashiro.gen.py] | | 14.5 s | - |
| &nbsp;&nbsp;↳ test_village_passes_gate[hoshizora.gen.py] | | 12.8 s | - |
| &nbsp;&nbsp;*parts are the 8 slowest tests' own CPU time; they overlap in wall clock because the sweep runs parallel* | | | |
| **`full_gate`** | `make done` - the whole gate | **4 min 15.1 s** | |
| &nbsp;&nbsp;↳ lint (ruff check + duplicate-def scan) | | 1.5 s | 1% |
| &nbsp;&nbsp;↳ format (ruff format --check) | | 0.1 s | 0% |
| &nbsp;&nbsp;↳ typecheck (mypy --strict, 9 modules) | | 0.2 s | 0% |
| &nbsp;&nbsp;↳ test (pytest -n auto + 100% coverage gate) | | 4 min 13.4 s | 99% |

### 2026-08-15

*22 cpus, python 3.14.4, resvg 0.46.0, at commit `9778593` - 28 hand-authored maps, 2863 tests.* cohort_audit.py + regen.py fan out across processes (cpus-2); cohort/sweep wall clock now bounded by the slowest single map

| loop / part | what | wall clock | share |
|---|---|---|---|
| **`hamlet_gen_gate`** | scripted hamlet: one map, generated + gated + rendered (THE inner loop) | **14.2 s** | |
| &nbsp;&nbsp;↳ generate (compose + draw) | | 11.6 s | 81% |
| &nbsp;&nbsp;↳ gate (check_village, 189 checks) | | 0.7 s | 5% |
| &nbsp;&nbsp;↳ render PNG (resvg) | | 1.9 s | 14% |
| **`cohort_4`** | cohort of 4 hamlets (does a fix generalize?) | **13.8 s** | |
| &nbsp;&nbsp;↳ per map | | 3.4 s | - |
| &nbsp;&nbsp;*parts do not sum to the total: `per map` is the average, not a component* | | | |
| **`map_regen_minami`** | heaviest hand-authored map through `regen.py` | **14.2 s** | |
| &nbsp;&nbsp;↳ cold (cache miss: compose + draw + gate) | | 14.2 s | - |
| &nbsp;&nbsp;↳ warm (cache hit) | | 1.3 s | - |
| &nbsp;&nbsp;*the total is the COLD run; the warm row is what the cache buys* | | | |
| **`cohort_24`** | cohort of 24 hamlets (the bar for an archetype) | **28.5 s** | |
| &nbsp;&nbsp;↳ per map | | 1.2 s | - |
| &nbsp;&nbsp;*parts do not sum to the total: `per map` is the average, not a component* | | | |
| **`pool_sweep`** | regenerate + gate all hand-authored maps, 22 workers | **46.0 s** | |
| &nbsp;&nbsp;↳ test_a_map_is_immune_to_an_upstream_change_in_the_nu | | 37.8 s | - |
| &nbsp;&nbsp;↳ test_village_passes_gate[sawada.gen.py] | | 30.8 s | - |
| &nbsp;&nbsp;↳ test_village_passes_gate[minami.gen.py] | | 25.4 s | - |
| &nbsp;&nbsp;↳ test_village_passes_gate[tango.gen.py] | | 25.2 s | - |
| &nbsp;&nbsp;↳ test_village_passes_gate[kashikawa.gen.py] | | 23.6 s | - |
| &nbsp;&nbsp;↳ test_village_passes_gate[kikuta.gen.py] | | 23.0 s | - |
| &nbsp;&nbsp;↳ test_village_passes_gate[inashiro.gen.py] | | 21.6 s | - |
| &nbsp;&nbsp;↳ test_village_passes_gate[nagahara.gen.py] | | 20.5 s | - |
| &nbsp;&nbsp;*parts are the 8 slowest tests' own CPU time; they overlap in wall clock because the sweep runs parallel* | | | |
| **`full_gate`** | `make done` - the whole gate | **4 min 10.2 s** | |
| &nbsp;&nbsp;↳ lint (ruff check + duplicate-def scan) | | 1.4 s | 1% |
| &nbsp;&nbsp;↳ format (ruff format --check) | | 0.1 s | 0% |
| &nbsp;&nbsp;↳ typecheck (mypy --strict, 9 modules) | | 0.2 s | 0% |
| &nbsp;&nbsp;↳ test (pytest -n auto + 100% coverage gate) | | 4 min 08.5 s | 99% |

### 2026-08-15

*22 cpus, python 3.14.4, resvg 0.46.0, at commit `19fa16f` - 28 hand-authored maps, 2872 tests.* regression replay switched to targeted check execution (feature 022): gate() split into a 586-segment registry, replay runs only each fixture's fires

| loop / part | what | wall clock | share |
|---|---|---|---|
| **`hamlet_gen_gate`** | scripted hamlet: one map, generated + gated + rendered (THE inner loop) | **14.4 s** | |
| &nbsp;&nbsp;↳ generate (compose + draw) | | 11.8 s | 82% |
| &nbsp;&nbsp;↳ gate (check_village, 189 checks) | | 0.7 s | 5% |
| &nbsp;&nbsp;↳ render PNG (resvg) | | 2.0 s | 14% |
| **`cohort_4`** | cohort of 4 hamlets (does a fix generalize?) | **13.5 s** | |
| &nbsp;&nbsp;↳ per map | | 3.4 s | - |
| &nbsp;&nbsp;*parts do not sum to the total: `per map` is the average, not a component* | | | |
| **`map_regen_minami`** | heaviest hand-authored map through `regen.py` | **15.9 s** | |
| &nbsp;&nbsp;↳ cold (cache miss: compose + draw + gate) | | 15.9 s | - |
| &nbsp;&nbsp;↳ warm (cache hit) | | 1.5 s | - |
| &nbsp;&nbsp;*the total is the COLD run; the warm row is what the cache buys* | | | |
| **`cohort_24`** | cohort of 24 hamlets (the bar for an archetype) | **31.4 s** | |
| &nbsp;&nbsp;↳ per map | | 1.3 s | - |
| &nbsp;&nbsp;*parts do not sum to the total: `per map` is the average, not a component* | | | |
| **`pool_sweep`** | regenerate + gate all hand-authored maps, 22 workers | **39.9 s** | |
| &nbsp;&nbsp;↳ test_a_map_is_immune_to_an_upstream_change_in_the_nu | | 31.7 s | - |
| &nbsp;&nbsp;↳ test_village_passes_gate[sawada.gen.py] | | 20.1 s | - |
| &nbsp;&nbsp;↳ test_village_passes_gate[kashikawa.gen.py] | | 18.5 s | - |
| &nbsp;&nbsp;↳ test_village_passes_gate[tango.gen.py] | | 18.4 s | - |
| &nbsp;&nbsp;↳ test_village_passes_gate[minami.gen.py] | | 18.2 s | - |
| &nbsp;&nbsp;↳ test_village_passes_gate[nagahara.gen.py] | | 15.7 s | - |
| &nbsp;&nbsp;↳ test_village_passes_gate[inashiro.gen.py] | | 14.8 s | - |
| &nbsp;&nbsp;↳ test_village_passes_gate[hoshizora.gen.py] | | 12.9 s | - |
| &nbsp;&nbsp;*parts are the 8 slowest tests' own CPU time; they overlap in wall clock because the sweep runs parallel* | | | |
| **`full_gate`** | `make done` - the whole gate | **2 min 38.6 s** | |
| &nbsp;&nbsp;↳ lint (ruff check + duplicate-def scan) | | 1.5 s | 1% |
| &nbsp;&nbsp;↳ format (ruff format --check) | | 0.1 s | 0% |
| &nbsp;&nbsp;↳ typecheck (mypy --strict, 9 modules) | | 0.2 s | 0% |
| &nbsp;&nbsp;↳ test (pytest -n auto + 100% coverage gate) | | 2 min 36.8 s | 99% |

### 2026-08-16

*22 cpus, python 3.14.4, resvg 0.46.0, at commit `0d00672` - 28 hand-authored maps, 2899 tests.* first block after the legacy freeze - 19 hand-authored maps FROZEN, gate regenerates only the 4 scripted hamlets + 5 compounds

| loop / part | what | wall clock | share |
|---|---|---|---|
| **`hamlet_gen_gate`** | scripted hamlet: one map, generated + gated + rendered (THE inner loop) | **20.6 s** | **(FAILED - number is not trustworthy)** |
| &nbsp;&nbsp;↳ generate (compose + draw) | | 18.8 s | 91% |
| &nbsp;&nbsp;↳ gate (check_village, 189 checks) | | 0.0 s | 0% |
| &nbsp;&nbsp;↳ render PNG (resvg) | | 1.8 s | 9% |
| **`cohort_4`** | cohort of 4 hamlets (does a fix generalize?) | **17.5 s** | |
| &nbsp;&nbsp;↳ per map | | 4.4 s | - |
| &nbsp;&nbsp;*parts do not sum to the total: `per map` is the average, not a component* | | | |
| **`map_regen_minami`** | heaviest hand-authored map through `regen.py` | **0.1 s** | |
| &nbsp;&nbsp;↳ cold (cache miss: compose + draw + gate) | | 0.1 s | - |
| &nbsp;&nbsp;↳ warm (STILL A MISS) | | 0.1 s | - |
| &nbsp;&nbsp;*the total is the COLD run; the warm row is what the cache buys - and it did NOT hit, which is itself the finding* | | | |
| **`cohort_24`** | cohort of 24 hamlets (the bar for an archetype) | **70.6 s** | |
| &nbsp;&nbsp;↳ per map | | 2.9 s | - |
| &nbsp;&nbsp;*parts do not sum to the total: `per map` is the average, not a component* | | | |
| **`pool_sweep`** | regenerate + gate all hand-authored maps, 22 workers | **55.0 s** | |
| &nbsp;&nbsp;↳ test_a_map_is_immune_to_an_upstream_change_in_the_nu | | 51.9 s | - |
| &nbsp;&nbsp;↳ test_village_passes_gate[sawada.gen.py] | | 28.5 s | - |
| &nbsp;&nbsp;↳ test_village_passes_gate[kashikawa.gen.py] | | 18.5 s | - |
| &nbsp;&nbsp;↳ test_village_passes_gate[inashiro.gen.py] | | 15.5 s | - |
| &nbsp;&nbsp;↳ test_village_passes_gate[mizuguchi.gen.py] | | 13.4 s | - |
| &nbsp;&nbsp;↳ test_slow_gen_budget_fires_and_the_override_silences | | 0.1 s | - |
| &nbsp;&nbsp;↳ test_every_pool_gen_is_classified | | 0.0 s | - |
| &nbsp;&nbsp;*parts are the 8 slowest tests' own CPU time; they overlap in wall clock because the sweep runs parallel* | | | |
| **`full_gate`** | `make done` - the whole gate | **3 min 45.2 s** | |
| &nbsp;&nbsp;↳ lint (ruff check + duplicate-def scan) | | 1.5 s | 1% |
| &nbsp;&nbsp;↳ format (ruff format --check) | | 0.1 s | 0% |
| &nbsp;&nbsp;↳ typecheck (mypy --strict, 9 modules) | | 0.3 s | 0% |
| &nbsp;&nbsp;↳ test (pytest -n auto + 100% coverage gate) | | 3 min 43.4 s | 99% |

### 2026-08-16

*22 cpus, python 3.14.4, resvg 0.46.0, at commit `27295b4` - 28 pool gen scripts, 2907 tests.* 026 cache-backed gate: full_gate is now explicitly cold (GATE_NO_CACHE=1, comparable with pre-026 rows), warm_gate is the same gate on a warm cache - the feature's payoff; bench_hamlet fixed (024 package), bench_cache retargeted frozen minami -> sawada

| loop / part | what | wall clock | share |
|---|---|---|---|
| **`hamlet_gen_gate`** | scripted hamlet: one map, generated + gated + rendered (THE inner loop) | **20.1 s** | |
| &nbsp;&nbsp;↳ generate (compose + draw) | | 17.4 s | 87% |
| &nbsp;&nbsp;↳ gate (check_village, 189 checks) | | 0.7 s | 4% |
| &nbsp;&nbsp;↳ render PNG (resvg) | | 2.0 s | 10% |
| **`cohort_4`** | cohort of 4 hamlets (does a fix generalize?) | **16.5 s** | |
| &nbsp;&nbsp;↳ per map | | 4.1 s | - |
| &nbsp;&nbsp;*parts do not sum to the total: `per map` is the average, not a component* | | | |
| **`map_regen_sawada`** | heaviest LIVE scripted map through `regen.py` | **25.5 s** | |
| &nbsp;&nbsp;↳ cold (cache miss: compose + draw + gate) | | 25.5 s | - |
| &nbsp;&nbsp;↳ warm (cache hit) | | 1.3 s | - |
| &nbsp;&nbsp;*the total is the COLD run; the warm row is what the cache buys* | | | |
| **`cohort_24`** | cohort of 24 hamlets (the bar for an archetype) | **67.5 s** | |
| &nbsp;&nbsp;↳ per map | | 2.8 s | - |
| &nbsp;&nbsp;*parts do not sum to the total: `per map` is the average, not a component* | | | |
| **`pool_sweep`** | regenerate + gate every LIVE scripted map, parallel workers (GATE_NO_CACHE=1: cold) | **50.7 s** | |
| &nbsp;&nbsp;↳ test_a_map_is_immune_to_an_upstream_change_in_the_nu | | 47.9 s | - |
| &nbsp;&nbsp;↳ test_village_passes_gate[sawada.gen.py] | | 27.5 s | - |
| &nbsp;&nbsp;↳ test_village_passes_gate[kashikawa.gen.py] | | 19.4 s | - |
| &nbsp;&nbsp;↳ test_village_passes_gate[inashiro.gen.py] | | 17.1 s | - |
| &nbsp;&nbsp;↳ test_village_passes_gate[mizuguchi.gen.py] | | 13.5 s | - |
| &nbsp;&nbsp;↳ test_slow_gen_budget_fires_and_the_override_silences | | 3.0 s | - |
| &nbsp;&nbsp;↳ test_every_pool_gen_is_classified | | 0.0 s | - |
| &nbsp;&nbsp;*parts are the 8 slowest tests' own CPU time; they overlap in wall clock because the sweep runs parallel* | | | |
| **`full_gate`** | `make done` - the whole gate (GATE_NO_CACHE=1: cold, comparable with pre-026 rows) | **3 min 09.0 s** | |
| &nbsp;&nbsp;↳ lint (ruff check + duplicate-def scan) | | 1.1 s | 1% |
| &nbsp;&nbsp;↳ format (ruff format --check) | | 0.1 s | 0% |
| &nbsp;&nbsp;↳ typecheck (mypy --strict, 9 modules) | | 0.2 s | 0% |
| &nbsp;&nbsp;↳ test (pytest -n auto + 100% coverage gate) | | 3 min 07.7 s | 99% |
| **`warm_gate`** | `make done` again, warm gen cache - what feature 026 buys | **3 min 39.6 s** | |
| &nbsp;&nbsp;↳ lint (ruff check + duplicate-def scan) | | 1.1 s | 0% |
| &nbsp;&nbsp;↳ format (ruff format --check) | | 0.1 s | 0% |
| &nbsp;&nbsp;↳ typecheck (mypy --strict, 9 modules) | | 0.2 s | 0% |
| &nbsp;&nbsp;↳ test (pytest -n auto + 100% coverage gate) | | 3 min 38.3 s | 99% |

### 2026-08-16

*22 cpus, python 3.14.4, resvg 0.46.0, at commit `f22569b` - 28 pool gen scripts, 2909 tests.* 026 cache-backed gate, REMEASURED after the key-poisoning fix (the previous block's warm_gate was measuring a gate whose hits never happened - transient miss-drivers in the skill dir contaminated every concurrent key)

| loop / part | what | wall clock | share |
|---|---|---|---|
| **`hamlet_gen_gate`** | scripted hamlet: one map, generated + gated + rendered (THE inner loop) | **19.7 s** | |
| &nbsp;&nbsp;↳ generate (compose + draw) | | 17.1 s | 87% |
| &nbsp;&nbsp;↳ gate (check_village, 189 checks) | | 0.7 s | 4% |
| &nbsp;&nbsp;↳ render PNG (resvg) | | 1.9 s | 9% |
| **`cohort_4`** | cohort of 4 hamlets (does a fix generalize?) | **16.4 s** | |
| &nbsp;&nbsp;↳ per map | | 4.1 s | - |
| &nbsp;&nbsp;*parts do not sum to the total: `per map` is the average, not a component* | | | |
| **`map_regen_sawada`** | heaviest LIVE scripted map through `regen.py` | **25.3 s** | |
| &nbsp;&nbsp;↳ cold (cache miss: compose + draw + gate) | | 25.3 s | - |
| &nbsp;&nbsp;↳ warm (cache hit) | | 1.4 s | - |
| &nbsp;&nbsp;*the total is the COLD run; the warm row is what the cache buys* | | | |
| **`cohort_24`** | cohort of 24 hamlets (the bar for an archetype) | **69.6 s** | |
| &nbsp;&nbsp;↳ per map | | 2.9 s | - |
| &nbsp;&nbsp;*parts do not sum to the total: `per map` is the average, not a component* | | | |
| **`pool_sweep`** | regenerate + gate every LIVE scripted map, parallel workers (GATE_NO_CACHE=1: cold) | **54.5 s** | |
| &nbsp;&nbsp;↳ test_a_map_is_immune_to_an_upstream_change_in_the_nu | | 50.8 s | - |
| &nbsp;&nbsp;↳ test_village_passes_gate[sawada.gen.py] | | 29.9 s | - |
| &nbsp;&nbsp;↳ test_village_passes_gate[kashikawa.gen.py] | | 22.6 s | - |
| &nbsp;&nbsp;↳ test_village_passes_gate[inashiro.gen.py] | | 19.9 s | - |
| &nbsp;&nbsp;↳ test_village_passes_gate[mizuguchi.gen.py] | | 14.4 s | - |
| &nbsp;&nbsp;↳ test_slow_gen_budget_fires_and_the_override_silences | | 3.5 s | - |
| &nbsp;&nbsp;↳ test_every_pool_gen_is_classified | | 0.0 s | - |
| &nbsp;&nbsp;*parts are the 8 slowest tests' own CPU time; they overlap in wall clock because the sweep runs parallel* | | | |
| **`full_gate`** | `make done` - the whole gate (GATE_NO_CACHE=1: cold, comparable with pre-026 rows) | **3 min 10.1 s** | |
| &nbsp;&nbsp;↳ lint (ruff check + duplicate-def scan) | | 1.2 s | 1% |
| &nbsp;&nbsp;↳ format (ruff format --check) | | 0.1 s | 0% |
| &nbsp;&nbsp;↳ typecheck (mypy --strict, 9 modules) | | 0.2 s | 0% |
| &nbsp;&nbsp;↳ test (pytest -n auto + 100% coverage gate) | | 3 min 08.7 s | 99% |
| **`warm_gate`** | `make done` again, warm gen cache - what feature 026 buys | **2 min 51.2 s** | |
| &nbsp;&nbsp;↳ lint (ruff check + duplicate-def scan) | | 1.1 s | 1% |
| &nbsp;&nbsp;↳ format (ruff format --check) | | 0.0 s | 0% |
| &nbsp;&nbsp;↳ typecheck (mypy --strict, 9 modules) | | 0.2 s | 0% |
| &nbsp;&nbsp;↳ test (pytest -n auto + 100% coverage gate) | | 2 min 49.8 s | 99% |

### 2026-08-24

*22 cpus, python 3.14.4, resvg 0.46.0, at commit `5487a09` - 28 pool gen scripts, 3490 tests.*

| loop / part | what | wall clock | share |
|---|---|---|---|
| **`hamlet_gen_gate`** | scripted hamlet: one map, generated + gated + rendered (THE inner loop) | **0.0 s** | **(FAILED - number is not trustworthy)** |
| &nbsp;&nbsp;↳ generate (compose + draw) | | 0.0 s | 0% |
| &nbsp;&nbsp;↳ gate (check_village, 189 checks) | | 0.6 s | 2859% |
| &nbsp;&nbsp;↳ render PNG (resvg) | | 0.0 s | 21% |
| **`cohort_4`** | cohort of 4 hamlets (does a fix generalize?) | **2 min 19.6 s** | |
| &nbsp;&nbsp;↳ per map | | 34.9 s | - |
| &nbsp;&nbsp;*parts do not sum to the total: `per map` is the average, not a component* | | | |
| **`map_regen_sawada`** | heaviest LIVE scripted map through `regen.py` | **39.3 s** | |
| &nbsp;&nbsp;↳ cold (cache miss: compose + draw + gate) | | 39.3 s | - |
| &nbsp;&nbsp;↳ warm (cache hit) | | 1.3 s | - |
| &nbsp;&nbsp;*the total is the COLD run; the warm row is what the cache buys* | | | |
| **`cohort_24`** | cohort of 24 hamlets (the bar for an archetype) | **8 min 27.1 s** | **(FAILED - number is not trustworthy)** |
| &nbsp;&nbsp;↳ per map | | 21.1 s | - |
| &nbsp;&nbsp;*parts do not sum to the total: `per map` is the average, not a component* | | | |
| **`pool_sweep`** | regenerate + gate every LIVE scripted map, parallel workers (GATE_NO_CACHE=1: cold) | **3 min 48.1 s** | |
| &nbsp;&nbsp;↳ test_a_map_is_immune_to_an_upstream_change_in_the_nu | | 3 min 44.2 s | - |
| &nbsp;&nbsp;↳ test_village_passes_gate[kashikawa.gen.py] | | 83.9 s | - |
| &nbsp;&nbsp;↳ test_village_passes_gate[sawada.gen.py] | | 43.9 s | - |
| &nbsp;&nbsp;↳ test_village_passes_gate[inashiro.gen.py] | | 33.2 s | - |
| &nbsp;&nbsp;↳ test_village_passes_gate[mizuguchi.gen.py] | | 28.2 s | - |
| &nbsp;&nbsp;↳ test_slow_gen_budget_fires_and_the_override_silences | | 3.0 s | - |
| &nbsp;&nbsp;↳ test_every_scripted_comb_fan_records_its_design_cell | | 0.0 s | - |
| &nbsp;&nbsp;↳ test_every_pool_gen_is_classified | | 0.0 s | - |
| &nbsp;&nbsp;*parts are the 8 slowest tests' own CPU time; they overlap in wall clock because the sweep runs parallel* | | | |
| **`full_gate`** | `make done` - the whole gate (GATE_NO_CACHE=1: cold, comparable with pre-026 rows) | **3 min 44.7 s** | |
| &nbsp;&nbsp;↳ lint (ruff check + duplicate-def scan) | | 1.2 s | 1% |
| &nbsp;&nbsp;↳ format (ruff format --check) | | 0.1 s | 0% |
| &nbsp;&nbsp;↳ typecheck (mypy --strict, 9 modules) | | 0.2 s | 0% |
| &nbsp;&nbsp;↳ test (pytest -n auto + 100% coverage gate) | | 3 min 43.3 s | 99% |
| **`warm_gate`** | `make done` again, warm gen cache - what feature 026 buys | **3 min 46.6 s** | |
| &nbsp;&nbsp;↳ lint (ruff check + duplicate-def scan) | | 1.1 s | 0% |
| &nbsp;&nbsp;↳ format (ruff format --check) | | 0.1 s | 0% |
| &nbsp;&nbsp;↳ typecheck (mypy --strict, 9 modules) | | 0.2 s | 0% |
| &nbsp;&nbsp;↳ test (pytest -n auto + 100% coverage gate) | | 3 min 45.2 s | 99% |

