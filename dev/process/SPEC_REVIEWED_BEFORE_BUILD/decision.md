# SPEC_REVIEWED_BEFORE_BUILD: a spec is reviewed before it is implemented

## The decision

A feature's spec is reviewed by an independent reviewer before its implementation ships (constitution XVI); the shipping refuses work whose spec review is missing.

## Its guards

| rule | mechanism |
|---|---|
| a spec is reviewed before implementation (XVI); a Mode B map before it ships | [`scripts/gates/review-gate.sh`](../../../scripts/gates/review-gate.sh), run by `sync-with-main.sh` at PUSH time |
