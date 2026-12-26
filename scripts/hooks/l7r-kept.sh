#!/bin/sh
# l7r-kept.sh <event> - the hooks' dispatcher in the copy of `scripts/` kept with develop's tools build (`tools_shell`,
# lib/tool-refresh.sh): it runs the guard it was built with, for the main checkout that build serves (`main-checkout`).
# PROCESS: HOOK_AND_GUARD_BRANCH.shell_from_develop
#
# Its caller, scripts/hooks/l7r-hook, is told the guard's answer by exits no broken script gives, 80 a pass, 82 a block, 97 a guard past
# its memory bound (its own exit, S1833) and 99 a crash,
# since a syntax error's own exit is 2, a hook's block. A crash is not logged here: the main checkout's l7r-guard.sh, asked next, meets
# the same guard and logs it.
#
# POSIX sh, and apart from l7r-guard.sh: every hook call pays for it, and that file is bash, which takes about 2 ms longer to start.
k=${0%/scripts/hooks/*}
read -r L7R_GUARD_TREE < "$k/main-checkout"; export L7R_GUARD_TREE
# the hook's mark goes no further, as in l7r-guard.sh: a suite or a watchdog the guard starts is no hook's call
unset L7R_GUARD_HOOK
"$k/l7r-guard" "$@"
rc=$?
case $rc in 0) exit 80 ;; 2) exit 82 ;; 97) exit 97 ;; esac
echo "l7r-guard: develop's guard exit $rc on ${1:-}; the main checkout's copy is asked" >&2
exit 99
