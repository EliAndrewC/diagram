# Logging pass-through proxy: ANTHROPIC_BASE_URL=http://127.0.0.1:PORT; writes each /v1/messages request body to OUTDIR/req-N.json
import http.server, json, os, sys, threading, urllib.request, itertools, ssl
PORT=int(sys.argv[1]); OUT=sys.argv[2]; UP="https://api.anthropic.com"
os.makedirs(OUT, exist_ok=True); n=itertools.count()
HOP={'host','content-length','connection','accept-encoding','transfer-encoding'}
class H(http.server.BaseHTTPRequestHandler):
    protocol_version="HTTP/1.1"
    def log_message(self,*a): pass
    def _go(self, method):
        body=self.rfile.read(int(self.headers.get('content-length') or 0)) if method=='POST' else None
        if body and '/messages' in self.path and 'count_tokens' not in self.path:
            with open(os.path.join(OUT, f"req-{next(n):03d}.json"),'wb') as f: f.write(body)
        req=urllib.request.Request(UP+self.path, data=body, method=method,
            headers={k:v for k,v in self.headers.items() if k.lower() not in HOP})
        try: r=urllib.request.urlopen(req, timeout=600)
        except urllib.error.HTTPError as e: r=e
        self.send_response(r.status if hasattr(r,'status') else r.code)
        for k,v in r.headers.items():
            if k.lower() not in HOP: self.send_header(k,v)
        self.send_header('transfer-encoding','chunked'); self.end_headers()
        while True:
            c=r.read1(65536) if hasattr(r,'read1') else r.read(65536)
            if not c: break
            self.wfile.write(b"%x\r\n%s\r\n"%(len(c),c)); self.wfile.flush()
        self.wfile.write(b"0\r\n\r\n")
    def do_POST(self): self._go('POST')
    def do_GET(self): self._go('GET')
http.server.ThreadingHTTPServer(('127.0.0.1',PORT),H).serve_forever()
