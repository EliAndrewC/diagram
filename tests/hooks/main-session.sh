# PROCESS: CHECK_PROVEN_TO_FIRE.escape_spares_its_test
# main-session.sh - sourced first by a suite that must read the same whoever starts it: it clears what the session above it exported.
#
# `hookrun.sh` clears these for the suites `make` runs; a suite started by its path went without. From a headless builder's shell the
# guards then took each fixture for a builder's session and said nothing (`karo_lane_facts::agent::headless_here`): test-coordinator-hooks.sh
# 76 checks red, test-escalation-hooks.sh 87, test-pool-idle-hooks.sh 33 (2026-12-29, S2850). hookrun keeps its own lines, since its
# fixtures copy it alone; test-parts.2.sh holds the two lists together. A case that tests one of these sets it for itself.
while IFS="=" read -r name _; do case "$name" in *_OK) unset "$name" 2>/dev/null ;; esac; done < <(env)
unset KARO_LANE_AGENT CLAUDE_CODE_CHILD_SESSION CLAUDE_CODE_ENTRYPOINT
unset SPECIFY_FEATURE SPECIFY_FEATURE_DIRECTORY KARO_FEATURE_DIRECTORY KARO_EVENTS_DIR
