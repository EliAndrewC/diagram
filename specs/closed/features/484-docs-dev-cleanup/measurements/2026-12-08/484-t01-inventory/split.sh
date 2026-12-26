#!/usr/bin/env bash
# 484 T01: dev/measurements' units (dev/measurements/<date>/<name>, or a file at a date's top) by what cites them,
# and the tracked .md a tool appends to, repository-wide (D3's writer test on append markers), and GM-quote counts.
O=$1
awk -F'\t' '
 FILENAME ~ /paths.tsv$/ { if($1 ~ /^dev\/measurements\//){ n=split($1,c,"/"); u=c[1]"/"c[2]"/"c[3]; if(n>4) u=u"/"c[4]; U[u]++ } next }
 { t=$1; if(t !~ /^dev\/measurements\//) next; n=split(t,c,"/"); if(n<3) next; u=c[1]"/"c[2]"/"c[3]; if(n>=4) u=u"/"c[4]; if(!(u in U)) next; f=$2
   if(f ~ /^dev\/process\/[A-Z_0-9]+\//){ split(f,g,"/"); ID[u]=ID[u] (index(ID[u],g[3])?"":" " g[3]) }
   else if(f ~ /^(docs\/process-decisions.md|dev\/audits\/|dev\/process\/)/) PD[u]=1
   else if($3=="code") CO[u]=1; else if($3=="specs") SP[u]=1 }
 END{ for(u in U){ k=(u in ID)?"ident":(u in PD)?"decision-entry":(u in CO)?"code":(u in SP)?"specs-only":"uncited"; cnt[k]++; fl[k]+=U[u]; print u"\t"U[u]"\t"k"\t"ID[u] > "/dev/stdout" }
      for(k in cnt) printf "SUM %s units=%d files=%d\n", k, cnt[k], fl[k] > "/dev/stderr" }' "$O/paths.tsv" "$O/refs.tsv" 2>&1 >"$O/measurements-units.tsv" | sort
# repository-wide appended .md: append markers, a .md name quoted
git grep -l -E 'append\(true\)|>> *"?\$|>> *[A-Za-z"]|tee -a' -- rust scripts Makefile '*.mk' .claude | grep -v '/tests\?[/.]\|tests\.rs$' > "$O/.appenders.tmp"
while read -r f; do grep -o -E '[A-Za-z0-9_<>{}./-]*[A-Za-z0-9_-]+\.md\b' "$f" | sort -u | sed "s|^|$f\t|"; done < "$O/.appenders.tmp" > "$O/.appmd.tmp"
git ls-files '*.md' | awk -F/ '{print $NF"\t"$0}' > "$O/.mdbase.tmp"
awk -F'\t' 'FILENAME ~ /mdbase/ {n[$1]++; if(n[$1]==1) one[$1]=$2; next} { m=$2; b=m; sub(/.*\//,"",b); if(b in n) print b"\t"n[b]"\t"(n[b]==1?one[b]:"(" n[b] " files)")"\t"$1 }' "$O/.mdbase.tmp" "$O/.appmd.tmp" | sort -u -k1,1 > "$O/appended-md.tsv"
rm -f "$O"/.*.tmp
