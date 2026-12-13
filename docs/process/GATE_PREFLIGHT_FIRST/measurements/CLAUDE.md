- `make done`'s run records (`<git common dir>/l7r-records/run-log/`, one JSON file a run), read by `jq`: each run's result,
  `failed: tree moved` being the tree check's, and its `phases.preflight` seconds; a red preflight exits before its run is
  recorded, so it is not counted there.
- `make guard-log SINCE=<date> EVENT=escaped` - the `preflight-ok` escapes.
