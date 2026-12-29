#!/bin/sh
# karo-kept.sh <event> - the hooks' dispatcher in the copy of `scripts/` kept with develop's tools build (`tools_shell`,
# lib/tool-refresh.sh): it runs the guard it was built with, for the main checkout that build serves (`main-checkout`).
# PROCESS: HOOK_AND_GUARD_BRANCH.shell_from_develop
#
# Its caller, scripts/hooks/karo-hook, is told the guard's answer by exits no broken script gives, 80 a pass, 82 a block, 97 a guard past
# its memory bound (its own exit, S1833) and 99 a crash,
# since a syntax error's own exit is 2, a hook's block. A crash is not logged here, where the hook's input is
# already spent: its caller, which has it, asks another copy and logs the crash (S94), with the guard's exit written to the file it
# names in KARO_GUARD_CRASH_SAID.
#
# POSIX sh, and apart from karo-guard.sh: every hook call pays for it, and that file is bash, which takes about 2 ms longer to start.
k=${0%/scripts/hooks/*}
read -r KARO_GUARD_TREE < "$k/main-checkout"; export KARO_GUARD_TREE
# another project's main checkout, where its hook settings started this copy (scripts/hooks/karo-hook, F532.T33)
[ -z "${KARO_PROJECT_TREE:-}" ] || KARO_GUARD_TREE=$KARO_PROJECT_TREE
# the hook's mark goes no further, as in karo-guard.sh: a suite or a watchdog the guard starts is no hook's call
said=${KARO_GUARD_CRASH_SAID:-}; unset KARO_GUARD_HOOK KARO_GUARD_CRASH_SAID
"$k/karo-guard" "$@"
rc=$?
case $rc in 0) exit 80 ;; 2) exit 82 ;; 97) exit 97 ;; esac
echo "karo-guard: develop's guard exit $rc on ${1:-}; another copy is asked" >&2
[ -z "$said" ] || echo "$rc" > "$said"
exit 99
