# how many files a tree's given-times names rightly are taken for put back by hand, by the reader in $1
. "$1"; for g in /diagram/.git/worktrees/b*; do b=${g##*/}; tree=/diagram/.worktrees/$b; [ -s $g/given-times ] && [ -d $tree ] || continue
mapfile -t f < <(cut -d' ' -f3- $g/given-times | while read -r p; do [ ! -f "$tree/$p" ] || echo "$tree/$p"; done); [ ${#f[@]} -gt 0 ] || continue
stamp=/tmp/none since=$g/given-times paths=("$tree/rust"); echo "$b $(_put_back "${f[@]}" | wc -l) of ${#f[@]}"; done
