# 461 T177 - which of the four fix-forwards still stand (2026-11-29)

Measured on the tree held for T177 (`/diagram/.clones/diagram-backlog-t271`, develop at 1e99012493, which contains
1301736e18, where the audit found items 1 to 3). Verdict: NONE of the four items stands; nothing was built.

| item | check run | result |
|---|---|---|
| 1 agent files out of step with dev/modals*.md | `make agent-sync`, then `git status --short` | `agent-sync: 0 agent file(s) written - all in step`; no file changed |
| 2 builder_brief.rs naming `make rust-fmt` | `grep -rn rust-fmt rust scripts Makefile* tests .claude` | no hit anywhere; the only formatting target is `make format` (`FILE=`, `CRATE=`) |
| 3 test-sync-with-main.sh's plan-review fixture | `grep -n review-tier tests/hooks/test-sync-with-main.sh` | line 220 pins `{"review-tier": {"state": "builder"}}` in the fixture, as 462 T595 did for test-plan-gate.sh |
| 4 four guard wordings owing a review | `make guard-messages` | `guard-messages: 9 wordings, each reviewed or baselined and within its budget` - none owed |

T177 can be ticked on this record.
