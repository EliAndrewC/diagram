#!/usr/bin/env bash
# 484 T01: per-folder (20+ files) and per-loose-file summary of paths.tsv and refs.tsv. Usage: summary.sh <outdir>
O=$1
awk -F'\t' '
 FILENAME ~ /paths.tsv$/ { p=$1; n=split(p,c,"/"); top=c[1]"/"c[2]; if(n>2) dirfiles[top]++; P[p]=$0; next }
 FILENAME ~ /refs.tsv$/ { R[++nr]=$0; next }
 END{
  for(p in P){ split(P[p],a,"\t"); n=split(p,c,"/"); top=c[1]"/"c[2]; key=(n>2 && dirfiles[top]>=20)?top:p
    files[key]++; bytes[key]+=a[2]; if(a[4]>last[key]) last[key]=a[4]; if(p ~ /\.md$/ && a[2]>20000) over[key]++; st[key]=a[3]; rowof[p]=key }
  for(i=1;i<=nr;i++){ split(R[i],r,"\t"); t=r[1]; n=split(t,c,"/"); top=c[1]"/"c[2]; key=(t in rowof)?rowof[t]:((dirfiles[top]>=20)?top:t)
    if(!(key in files)) continue; k=key SUBSEP r[2]; if(k in seen) continue; seen[k]=1; rc[key,r[3]]++
    if(r[3]=="code" && cl[key]!~"\\|.*\\|") cl[key]=cl[key] "|" r[2]; if(r[5]=="writer" && wl[key]!~"\\|.*\\|") wl[key]=wl[key] "|" r[2] }
  for(k in files) printf "%s\t%d\t%d\t%s\t%s\tc%d s%d d%d r%d o%d\tover%d\tW%s\tC%s\n", k, files[k], bytes[k], last[k], (st[k]=="untracked"?"UNTR":""), rc[k,"code"],rc[k,"specs"],rc[k,"docsdev"],rc[k,"research"],rc[k,"other"], over[k]+0, wl[k], cl[k]
 }' "$O/paths.tsv" "$O/refs.tsv" | sort > "$O/summary.tsv"
