#!/usr/bin/env python3
"""Walk a builder's subagent transcript (JSONL): one line per model turn / tool call,
with timestamps, the gap to the tool's result (tool wall seconds), the gap from the
previous result to this call (model seconds), and the turn's usage. Read-only."""
import json, sys, datetime as dt
def ts(s): return dt.datetime.fromisoformat(s.replace('Z','+00:00'))
def main(path, width=150):
    rows=[]; results={}
    for line in open(path):
        try: e=json.loads(line)
        except Exception: continue
        t=e.get('timestamp'); m=e.get('message') or {}
        c=m.get('content')
        if e.get('type')=='assistant' and isinstance(c,list):
            u=m.get('usage') or {}
            for b in c:
                if b.get('type')=='tool_use':
                    i=b.get('input') or {}
                    d=i.get('command') or i.get('file_path') or i.get('prompt') or i.get('query') or json.dumps(i)[:200]
                    if b['name']=='Bash':
                        import re
                        d=re.sub(r'cd /diagram/\S+ *(&&|;) *','',d); d=re.sub(r'export SPECIFY_\S+( SPECIFY_\S+)? *(&&|;) *','',d)
                        d=d.replace('/tmp/claude-1000/-diagram/c6fd72d1-ab6c-4736-b723-0697a1f5ca51/scratchpad','$S')
                        mk=re.findall(r'make +([a-z][a-z-]+)',d)
                        if mk: d='{'+','.join(mk)+'} '+d
                    extra=''
                    if b['name'] in('Edit','Write'): extra=' [%d chars]'%len(i.get('new_string') or i.get('content') or '')
                    if i.get('run_in_background'): extra+=' [BG]'
                    rows.append(dict(t=ts(t),kind='call',name=b['name'],id=b['id'],d=' '.join(str(d).split())+extra,u=u,mid=m.get('id')))
                elif b.get('type')=='text' and b.get('text','').strip():
                    rows.append(dict(t=ts(t),kind='text',name='TEXT',d=' '.join(b['text'].split()),u=u,mid=m.get('id'),n=len(b['text'])))
                elif b.get('type')=='thinking':
                    rows.append(dict(t=ts(t),kind='think',name='THINK',d='',u=u,mid=m.get('id')))
        elif e.get('type')=='user':
            if isinstance(c,list):
                for b in c:
                    if b.get('type')=='tool_result':
                        rc=b.get('content'); 
                        if isinstance(rc,list): rc=' '.join(x.get('text','') for x in rc if isinstance(x,dict))
                        results[b['tool_use_id']]=(ts(t),' '.join(str(rc).split()))
                    elif b.get('type')=='text':
                        rows.append(dict(t=ts(t),kind='user',name='USER',d=' '.join(b['text'].split()),u={},mid=None))
            elif isinstance(c,str):
                rows.append(dict(t=ts(t),kind='user',name='USER',d=' '.join(c.split()),u={},mid=None))
    rows.sort(key=lambda r:r['t'])
    t0=rows[0]['t']; last=t0; seen=set()
    for r in rows:
        model=(r['t']-last).total_seconds()
        tool=''; res=''
        if r['kind']=='call' and r['id'] in results:
            rt,rc=results[r['id']]; tool='%6.1f'%(rt-r['t']).total_seconds(); res=' => '+rc[:int(sys.argv[3]) if len(sys.argv)>3 else 90]
            last=max(last,rt)
        else:
            last=max(last,r['t'])
        out=''
        if r['mid'] and r['mid'] not in seen:
            seen.add(r['mid']); out=str(r['u'].get('output_tokens',''))
        print('%s +%5.1fm gap%6.1f tool%7s out%6s %-6s %s%s'%(r['t'].strftime('%H:%M:%S'),(r['t']-t0).total_seconds()/60,model,tool,out,r['name'][:6],r['d'][:width],res))
main(sys.argv[1], int(sys.argv[2]) if len(sys.argv)>2 else 150)
