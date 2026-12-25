# usage: census.sh <repo> <rev>
r=$1; v=$2
git -C "$r" grep -hoE '^- \[[ xX]\] T[0-9]+[a-z]?' "$v" -- 'specs/*/tasks.md' 'specs/*/tasks/*.md' 'specs/*/tasks-done.md' 'specs/*/archive/tasks-done/*.md' | wc -l | sed 's/^/task lines /'
git -C "$r" grep -oE '^- \[[ xX]\] T[0-9]+[a-z]?' "$v" -- 'specs/*/tasks.md' 'specs/*/tasks/*.md' 'specs/*/tasks-done.md' 'specs/*/archive/tasks-done/*.md' \
 | sed -E 's/^[^:]*:specs\/(closed\/|open\/)?([^\/]*)\/[^:]*:- \[.\] /\2 /' | sort | uniq -d | sed 's/^/twice: /'
git -C "$r" grep -hE '^      folded in: ' "$v" -- specs | wc -l | sed 's/^/folded notes /'
