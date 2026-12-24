S=$(git rev-parse --path-format=absolute --git-common-dir)/record-checks
ls "$S" | grep -c '^quote-check'
grep -lE '"result": "settled - another check.s fix outside the quotation and its claim: the .* round.s EDIT blocks' "$S"/quote-check* | wc -l
grep -lE '"result": "settled - another check.s fix outside the quotation and its claim: ' "$S"/quote-check* | xargs grep -LE 'claim: the .* round.s EDIT blocks' | wc -l
grep -hoE '"result": "settled - another check.s fix outside the quotation and its claim: the [a-z/-]+ round' "$S"/quote-check* | sed 's/.*claim: the //' | sort | uniq -c | sort -rn
grep -hoE '"result": "settled - another check.s fix outside the quotation and its claim: [^"]*' "$S"/quote-check* | sed 's/.*claim: //' | grep -vE '^the .* round.s EDIT blocks'
grep -lE '"result": "settled - another check.s fix outside' "$S"/quote-check* | xargs grep -h '"utc"' | sort | sed -n '1p;$p'
