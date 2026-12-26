# the filing's stops named in the transcripts, one for each clone commit, and those that name a feature's archive
# input: rg --no-ignore --hidden -g '*.jsonl' -oI 'untouched at its commit [0-9a-f]{10}: [^"]{0,80}stops on [^"]{0,6000}' <transcripts>
import re, sys
stops = {}
for line in open(sys.argv[1], errors='replace'):
    for piece in line.split('untouched at its commit ')[1:]:
        m = re.match(r'(\w{10}): .{0,80}?stops on (.*)', piece)
        if m:
            body = re.split(r' - (?:merge it by hand|an archive is never)|\\n', m[2])[0]
            stops.setdefault(m[1], set()).add(body)
fixtures = {k for k, v in stops.items() if any('451-x' in b for b in v)}
archive = [k for k, v in stops.items() if any(re.search(r'specs/\S*/archive/', b) for b in v)]
print(f'{len(stops)} commits, {len(fixtures)} of tests, {len(archive)} on an archive of a feature')
