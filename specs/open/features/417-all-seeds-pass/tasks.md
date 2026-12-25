# Tasks - feature 417, all seeds pass

## Occasions

- none yet: each engine task names its map delta's occasions in its Approach (`make verify`)

## Tasks

### Speed first (FR-013; the GM 2026-10-26, `request.md` "Speed first"): the tasks that cut a roll's calls, largest first

### Then every seed passing
      verify: DONE. landed: SC-009 NOT MET: seed 39 at 40 households 18,364,392 calls against its 6.3M bound (from 62.6M at 427's start, 29.7M at 417's), measured 2026-10-27 with each fanout job in a fresh process (make perf-fanout LABEL=417-T57; the stage times make perf LABEL=417-speed SCALING=1) - T57's red exit, the miss recorded. Delivered: the analysis, F417/research/t57-analysis.md - per stage, what it places and its calls per thing; two thirds of the calls are scalar inner-loop arithmetic (58% builtins, 10% generator bodies); five multiplier patterns; ten changes ranked by estimated saving per cost, for the GM's choice. The instrument fixed: a reused worker undercounted the 40-household homesteads 8%; the fanout now reports what each stage placed

- [ ] GM review (make gm-reviewed F=417)
