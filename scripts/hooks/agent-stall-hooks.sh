#!/usr/bin/env bash
# PROCESS: AGENT_STALL_REPORTED.ack_ends_it
# PROCESS: AGENT_STALL_REPORTED.watched_midturn
# PROCESS: AGENT_STALL_REPORTED.pending_listed
# agent-stall-hooks.sh <check|watch|pending|ack> ... - the path a session runs by hand (feature 449 T015 decision (b)).
#
# The guard is Rust since T015: `rust/guard/run_state/src/guards/agent_stall_hooks.rs`, run by `scripts/hooks/karo-guard.sh`. Its report and
# engine-freeze's refusal print the exact command `scripts/hooks/agent-stall-hooks.sh ack <dir> <id>`, and a Monitor runs `watch`, so
# this path stays, holding nothing else, until T051.
case "${1:-}" in
  check|watch|pending|ack) exec "${BASH_SOURCE[0]%/*}/karo-guard.sh" --agent-stall "$@" ;;
  *) echo "usage: $0 check <dir>|watch <dir>|pending <dir>|ack <dir> <id>  (the guard itself is rust/guard/run_state/src/guards/agent_stall_hooks.rs)" >&2; exit 2 ;;
esac
