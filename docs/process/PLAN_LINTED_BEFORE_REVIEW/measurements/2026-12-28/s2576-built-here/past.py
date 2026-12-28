import re,glob,os
pat=re.compile(r"([ST]\d+[a-z]?)'s plan section has been filled in: a task built here keeps only its unfilled stub.{0,170}?: '([^']{0,90})")
seen={}
for f in glob.glob(os.path.expanduser('~/.claude/projects/*/**/*.jsonl'),recursive=True):
    try: fh=open(f,errors='replace')
    except OSError: continue
    with fh:
        for line in fh:
            if 'plan section has been filled in: a task built here' not in line: continue
            ts=re.search(r'"timestamp":"([^"]+)"',line)
            for m in pat.finditer(line):
                if 'Built here' in m[2]:
                    seen.setdefault((m[1],m[2][:80]),[]).append((ts[1] if ts else '',f.split('/projects/')[1][:60]))
for k,v in sorted(seen.items(),key=lambda x:min(x[1])): print(min(v)[0],len(v),k,min(v)[1])
