# Usage: awk -F"\t" -f tally.awk cmds.tsv. Each `make done` typed, with the last test run before it in its transcript.
$1!=p {last="none"; p=$1}
{ c=$3; n0=split(c,s,/ ; |[;&|]+/)
  for(i=1;i<=n0;i++){ x=s[i]; sub(/^ +/,"",x); while (x ~ /^([A-Z_0-9]+=[^ ]*|timeout [0-9]+|nohup|time) +/) sub(/^([A-Z_0-9]+=[^ ]*|timeout [0-9]+|nohup|time) +/,"",x)
    if (x !~ /^make /) continue
    if (x ~ /rust-test/) last=(x ~ /ONLY=/)?"only":"whole"
    else if (x ~ /builder-checks|crate-checks/) last="whole"
    else if (x ~ /^make( +([A-Za-z_0-9]+=[^ "]*|"[^"]*"|-[A-Za-z-]+( +[^ ]*)?|quick))* +done( |$)/ && x !~ / -n /) {n++; k[last]++; m[substr($2,1,10)]++; print last,$2,substr(x,1,90); last="done"} } }
END {print "make done runs:", n+0; for (y in k) print "  before it:", y, k[y]; for (y in m) print "  day", y, m[y] | "sort"}
