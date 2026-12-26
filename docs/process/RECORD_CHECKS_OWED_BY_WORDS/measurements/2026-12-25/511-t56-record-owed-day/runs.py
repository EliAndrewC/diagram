import json,sys,collections,datetime as D
p=lambda s:D.datetime.fromisoformat(s.replace('Z','+00:00'))
L=[json.loads(l) for l in open(sys.argv[1])]
for w in ('record-owed','apply-edits'):
    pre={};post={};bg={}
    for d in L:
        if d.get('make')!=w and w not in d.get('makes',[]): continue
        e=d['ev']
        if e=='PreToolUse': pre[d['id']]=d
        elif e.startswith('PostToolUse'): post[d['id']]=d
        elif e=='BgEnd': bg[d['id']]=d
    alone=[i for i in pre if pre[i].get('make')==w and 'makes' not in pre[i]]
    print(w,'calls',len(pre),'alone',len(alone))
    r=[];lost=0;b=0
    for i in alone:
        if i in bg: r.append((p(bg[i]['t'])-p(pre[i]['t'])).total_seconds()); b+=1
        elif i in post and not post[i].get('bg'): r.append(post[i]['ms']/1000)
        else: lost+=1
    r.sort();n=len(r)
    print(' timed',n,'bg',b,'no end',lost,'sum min',round(sum(r)/60,1),'median',r[n//2],'p90',r[int(n*.9)],'max',r[-1])
