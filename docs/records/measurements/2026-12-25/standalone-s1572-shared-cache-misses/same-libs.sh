#!/bin/bash
# same-libs.sh <tree> ... - of the library metadata files (.rmeta) that two or more trees hold under one name (cargo's name carries the
# crate, version, profile and features, not the source), how many are byte for byte the same in all, and what those of one size differ by.
cd ~/.cache/l7r-cargo-target || exit 2
for t in "$@"; do for f in "$t"/debug/deps/*.rmeta; do [ -s "$f" ] || continue
    path=$(grep -qaF "/diagram/.worktrees/$t/" "$f" && echo path || echo none)
    echo "$t ${f##*/} $(sha256sum <"$f" | cut -c1-16) $(stat -c %s "$f") $path"; done; done |
awk '{k=($2~/^libl7r/)?"own":"outside"; f=$2; kind[f]=k; n[f]++; if(!((f,$3) in s)){s[f,$3]=1; d[f]++} if(!((f,$4) in z)){z[f,$4]=1; sz[f]++} if($5=="path")p[f]++}
END{for(f in n) if(n[f]>1){k=kind[f]; t[k]++; if(d[f]==1){a[k]++; if(p[f])ap[k]++} else {if(sz[f]==1)q[k]++; if(p[f]==n[f])dp[k]++}}
for(k in t) printf "%s: %d names in two or more trees; %d the same bytes in all (%d of them hold a tree path); %d differ, %d of those hold their own tree path in every copy; %d differ at one size\n",k,t[k],a[k],ap[k],t[k]-a[k],dp[k],q[k]}'
