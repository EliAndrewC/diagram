# the hours ruled, by ruling, fix and question for the GM; the state of the fixes; the hours by feature (run from the repository's root)
git grep -hE '"trigger": ?"hour:' -- 'specs/*arbiter.jsonl' | jq -rs '
"rows \(length)","distinct \([.[].trigger]|unique|length)",
"span \([.[].utc]|min) .. \([.[].utc]|max)",
"rulings \(group_by(.ruling)|map("\(.[0].ruling)=\(length)")|join(" "))",
"with tooling_fix \([.[]|select((.tooling_fix//"")!="")]|length)",
"tooling fix states \([.[]|select((.tooling_fix//"")!="")]|group_by(.fix)|map("\(.[0].fix)=\(length)")|join(" "))",
"for_gm \([.[]|select((.for_gm//"")!="")]|length)",
"either \([.[]|select((.tooling_fix//"")!="" or (.for_gm//"")!="")]|length)"'
echo "fixes settled:"; git grep -hE '"fix_of": ?"hour:' -- 'specs/*arbiter.jsonl' | jq -r .status | sort | uniq -c
echo "hours by feature:"; git grep -hE '"trigger": ?"hour:' -- 'specs/*arbiter.jsonl' | jq -r '.trigger|sub("hour:";"")|sub("@.*";"")' | sort | uniq -c
