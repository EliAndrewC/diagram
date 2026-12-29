exec(open('common.py').read())
want=['516 T08','511 T23','516 T01','511 T21','511 T19','509 T48','main r698','511 T76','516 T54','501 T18','511 T93','511 T27','511 T12','502 T29','516 T19','516 T03','511 T22','511 T13','519 T07','511 T63','502 T20']
fm=lambda x:datetime.datetime.fromtimestamp(x,datetime.timezone.utc).strftime('%H:%M:%S')
for i in sorted(iv,key=lambda i:(i['start'])):
    if i['task'] not in want or i['tree'].startswith('light'): continue
    for r in sorted(P,key=lambda r:r['t0']):
        if r.get('clone','').endswith('/.worktrees/'+i['tree']) and i['start']<=ts(r['t0'])<=(i['end'] or NOW) and r['src']=='rust' and r['step'] in('tool-build','tool-wait','guard-cases'):
            print(i['task'],i['tree'],fm(ts(r['t0'])),'%.0f'%(ts(r['t1'])-ts(r['t0'])),r['step'],r.get('name'),r.get('make'),r.get('code'),r.get('wide','')[:90])
