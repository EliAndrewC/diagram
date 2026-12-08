# PAID_CI_RUN_CONDITIONS: engine code lands only when the gated route's conditions pass

## The decision

A push whose delta holds engine code takes the gated route, and lands only when its conditions pass - an engine delta, a complete feature, and a green local check of exactly the content it lands - each evaluated and printed even after one fails. The conditions were first those of a paid remote CodeBuild run; that remote path was deleted, not ported (feature 449 FR-001a), and the same conditions now hold the local gated route (`make gated-check`, decided by `sync-with-main.sh`).

## Its guards

| rule | mechanism |
|---|---|
| a paid CodeBuild run starts only when five conditions pass (engine delta; complete feature on a merge; green local check against this code; no verified record - a green build OR a green local `make done` on the same engine content with nothing new from main; breaker up), and never after a red gate without a green local target | [`l7r/diagram/ci/`](../../../l7r/diagram/), `tests/tooling/ci/` (99 cases against recorded AWS responses); the route is decided by `sync-with-main.sh` push, tested by `tests/hooks/test-sync-with-main.sh`; the build-side FULL door by `tests/tooling/ci/test_door.py` |
