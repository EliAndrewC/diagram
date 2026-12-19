R=$1; H=/diagram/.worktrees/b7/tests/hooks/conflict-marker-hooks.sh
export GUARD_LOG_DIR=$2
p() { out=$(cd "$R" && jq -nc --arg c "$1" '{session_id:"t",tool_name:"Bash",tool_input:{command:$c}}' | "$H" pretool 2>&1); rc=$?; printf '%s\t%q\t%s\n' "$rc" "$1" "$(head -c 160 <<<"$out" | tr '\n' ' ')"; }
p "git add -A"; p $'git status\ngit add -A'; p $'echo hi\ngit add -A'; p $'printf ok > a.md && git add a.md'; p "git stage a.md"; p "(git add -A)"; p "git --no-pager add -A"; p "bash -c 'git add -A'"; p $'git add -A CONFLICT_MARKERS_OK="a real fixture"'
