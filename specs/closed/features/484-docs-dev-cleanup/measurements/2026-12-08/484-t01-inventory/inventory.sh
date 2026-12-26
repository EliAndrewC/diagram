#!/usr/bin/env bash
# 484 T01 (plan D1, D3): metadata for every docs/ and dev/ path, from metadata alone.
# Tracked paths: the pool tree at its handout commit. Untracked and ignored: /diagram, read-only (find, stat, git ls-files).
# Usage: inventory.sh <tree> <outdir> <scratchdir>
set -euo pipefail
T=$1; O=$2; S=$3; mkdir -p "$O" "$S"
git -C "$T" rev-parse HEAD > "$O/commit.txt"
# 1. tracked files with size
git -C "$T" ls-files -- docs dev | grep -v '^dev/measurements/2026-12-08/484-t01-inventory/' > "$S/tracked.txt"
( cd "$T" && xargs -d '\n' stat -c '%s	%n' < "$S/tracked.txt" ) | awk -F'\t' '{print $2"\t"$1"\ttracked"}' > "$S/files.tsv"
# 2. untracked and ignored in the checkout tools write to
git -C /diagram ls-files -o --directory -- docs dev > "$O/untracked-in-diagram.txt" || true
while read -r p; do find "/diagram/$p" -type f -printf '%P\t%s\t%TY-%Tm-%Td\n' 2>/dev/null | awk -F'\t' -v base="${p%/}" '{print base"/"$1"\t"$2"\tuntracked\t"$3}'; done < "$O/untracked-in-diagram.txt" > "$S/untracked.tsv"
grep -nE '(^|/)(docs|dev)/' "$T/.gitignore" > "$O/gitignore-entries.txt" || true
# 3. last change per tracked path (first time a path appears going back)
git -C "$T" log --no-renames --format='@%cs' --name-only -- docs dev | awk '/^@/{d=substr($0,2);next} NF && !($0 in s){s[$0]=d; print $0"\t"d}' > "$S/lastchange.tsv"
# 4. references: every tracked file of every type, the path written whole
git -C "$T" grep -I -o -E '(^|[^A-Za-z0-9_.-])(docs|dev)/[A-Za-z0-9_./-]*' > "$S/rawrefs.txt" || true
# 5. built paths (D3): a quoted last component in a code file that also quotes "dev" or "docs"
git -C "$T" grep -l -E '"(dev|docs)"' -- rust scripts .claude Makefile '*.mk' > "$S/builtfiles.txt" || true
( cd "$T" && while read -r f; do grep -o -E '"[A-Za-z0-9_.-]+"' "$f" | sort -u | sed "s|^|$f\t|"; done < "$S/builtfiles.txt" ) > "$S/builtquotes.tsv"
# 6. writer files (D3 heuristic, GUESS): code naming a path that also writes or appends
( cd "$T" && git ls-files -- rust scripts .claude Makefile '*.mk' | while read -r f; do
   case "$f" in *.rs) pat='fs::write|OpenOptions|File::create|\.append\(true\)|write_all';; *) pat='>>|> *"?\$|fs::write|open\(.*"a"|tee -a|OpenOptions|File::create';; esac
   grep -qE "$pat" "$f" 2>/dev/null && echo "$f" || true; done ) > "$S/writers.txt"
# map refs to the longest known path (file or folder)
awk -F'\t' -v S="$S" '
 BEGIN{ while((getline l < (S"/writers.txt"))>0) W[l]=1 }
 FILENAME==S"/files.tsv" || FILENAME==S"/untracked.tsv" { n=split($1,c,"/"); p=c[1]; known[p]=1; for(i=2;i<=n;i++){p=p"/"c[i]; known[p]=1}; next }
 FILENAME==S"/rawrefs.txt" {
   i=index($0,":"); f=substr($0,1,i-1); m=substr($0,i+1); sub(/^[^d]*/,"",m); sub(/[.\/-]+$/,"",m)
   while(!(m in known) && index(m,"/")) sub(/\/[^\/]*$/,"",m)
   if(!(m in known) || m=="docs" || m=="dev") next
   if(f==m) next
   k=m"\t"f; if(k in seen) next; seen[k]=1
   cls = (f ~ /^(docs|dev)\//) ? "docsdev" : (f ~ /^specs\//) ? "specs" : (f ~ /^research\//) ? "research" : (f ~ /^(rust|scripts|\.claude|Makefile|.*\.mk$|\.gitignore|clippy\.toml|\.specify)/) ? "code" : "other"
   print m"\t"f"\t"cls"\twhole\t"((f in W)?"writer":"")
 }' "$S/files.tsv" "$S/untracked.tsv" "$S/rawrefs.txt" > "$O/refs.tsv"
# built: quoted component equal to a known path component, its top quoted in the same file
awk -F'\t' -v S="$S" '
 BEGIN{ while((getline l < (S"/writers.txt"))>0) W[l]=1 }
 FILENAME==S"/files.tsv" { n=split($1,c,"/"); p=c[1]; for(i=2;i<=n;i++){p=p"/"c[i]; if(!((c[i],p) in seenc)){seenc[c[i],p]=1; cnt[c[i]]++; tgt[c[i]]=p; top[c[i]]=c[1]}}; next }
 { q=$2; gsub(/"/,"",q); file=$1; if(q=="dev"||q=="docs") hastop[file,q]=1; Q[file]=Q[file] " " q }
 END{ for(f in Q){ n=split(Q[f],qs," "); for(i=1;i<=n;i++){ q=qs[i]; if(q in cnt && cnt[q]==1 && hastop[f,top[q]] && length(q)>4) print tgt[q]"\t"f"\tcode\tbuilt\t"((f in W)?"writer":"") } } }' "$S/files.tsv" "$S/builtquotes.tsv" >> "$O/refs.tsv"
# per-path metadata file
awk -F'\t' -v S="$S" -v O="$O" '
 BEGIN{ while((getline l < (S"/lastchange.tsv"))>0){split(l,a,"\t"); lc[a[1]]=a[2]}
        while((getline l < (O"/refs.tsv"))>0){split(l,a,"\t"); r[a[1],a[3]]++; if(a[5]=="writer"){wr[a[1]]=wr[a[1]] (wr[a[1]]?",":"") a[2]} } }
 { p=$1; d=($3=="tracked")?lc[p]:$4; print p"\t"$2"\t"$3"\t"d"\t"r[p,"code"]+0"\t"r[p,"specs"]+0"\t"r[p,"docsdev"]+0"\t"r[p,"research"]+0"\t"r[p,"other"]+0"\t"wr[p] }' "$S/files.tsv" "$S/untracked.tsv" > "$O/paths.tsv"
echo "path	bytes	state	last	refs_code	refs_specs	refs_docsdev	refs_research	refs_other	writer_files" > "$O/paths.header"
wc -l "$S/tracked.txt" "$S/untracked.tsv" "$O/refs.tsv" "$O/paths.tsv"
