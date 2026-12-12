"""Exercise the real engine against disposable files: python tests/integration.py <binary>."""
import json
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from threading import Thread
import os
from pathlib import Path
import socket
import subprocess
import sys
import tempfile
import time
from urllib.error import HTTPError, URLError
from urllib.request import Request, urlopen

binary = str(Path(sys.argv[1]).resolve())
with tempfile.TemporaryDirectory(prefix='dropsort-test-') as temp:
    root = Path(temp)
    with socket.socket() as sock:
        sock.bind(('127.0.0.1', 0))
        port = sock.getsockname()[1]
    base = f'http://127.0.0.1:{port}/api/'
    class MockOllama(BaseHTTPRequestHandler):
        def log_message(self, *args): pass
        def do_POST(self):
            payload=json.loads(self.rfile.read(int(self.headers['Content-Length'])))
            if self.path == '/api/embed':
                vectors = [[1.0,0.0] if 'matching example' in t else [0.0,1.0] for t in payload['input']]
                if payload['model']=='malformed': vectors = [[0.0,0.0]]
                response=json.dumps({'embeddings':vectors}).encode()
            else:
                assert self.path == '/api/generate'
                stem='../escape' if payload['model']=='unsafe' else 'Thoughtful document'
                response=json.dumps({'response':json.dumps({'stem':stem,'category':'Documents','reason':'A text document'})}).encode()
            self.send_response(200);self.send_header('Content-Type','application/json');self.send_header('Content-Length',str(len(response)));self.end_headers();self.wfile.write(response)
    model=ThreadingHTTPServer(('127.0.0.1',0),MockOllama)
    model_thread=Thread(target=model.serve_forever,daemon=True);model_thread.start()
    proc = subprocess.Popen([binary], env={**os.environ, 'DROPSORT_ROOT':temp, 'DROPSORT_ENGINE_ADDR':f'127.0.0.1:{port}', 'DROPSORT_OLLAMA_PORT':str(model.server_port)}, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    def call(path, body=None, expected=200):
        data = None if body is None else json.dumps(body).encode()
        req = Request(base+path, data=data, headers={'Content-Type':'application/json'})
        try:
            with urlopen(req, timeout=10) as response:
                status, result = response.status, json.load(response)
        except HTTPError as error:
            status, result = error.code, json.load(error)
        assert status == expected, (path, status, result)
        return result
    try:
        for _ in range(100):
            try:
                call('health'); break
            except (URLError, ConnectionError, TimeoutError):
                if proc.poll() is not None: raise RuntimeError('Engine exited during startup')
                time.sleep(.1)
        else: raise RuntimeError('Engine did not start')
        folder=root/'Downloads'
        (folder/'alpha.txt').write_text('matching example\n')
        (folder/'beta.txt').write_text('matching example\n')
        (folder/'different.txt').write_text('different text\n')
        result=call('duplicates', {'folder':'Downloads'})
        assert result['scanned']==3 and len(result['groups'])==1
        assert {f['name'] for f in result['groups'][0]['files']}=={'alpha.txt','beta.txt'}
        assert (folder/'alpha.txt').exists() and (folder/'beta.txt').exists()
        call('duplicates', {'folder':'../'}, 400)
        assert call('preview', {'folder':'Downloads'})['count']==3
        proposals=call('state')['proposals']
        p=next(p for p in proposals if p['src'].endswith('alpha.txt'))
        extracted=call('extract', {'id':p['id']})
        assert extracted['text']=='matching example' and extracted['method']=='Plain text'
        search=call('search', {'query':'matching example','model':'test-model'})
        assert search['scanned']==3 and search['hits'][0]['source'].endswith(('alpha.txt','beta.txt'))
        assert search['hits'][0]['excerpt']=='matching example' and search['hits'][0]['similarity']>0.99
        call('search', {'query':'matching example','model':'malformed'}, 400)
        suggestion=call('ai-suggest', {'id':p['id'],'model':'test-model'})
        assert suggestion['name']=='Thoughtful document.txt' and suggestion['category']=='Documents'
        assert (folder/'alpha.txt').read_text()=='matching example\n'
        assert next(q for q in call('state')['proposals'] if q['id']==p['id'])['name']==p['name']
        call('ai-suggest', {'id':p['id'],'model':'unsafe'}, 400)
        call('ai-suggest', {'id':p['id'],'model':'https://evil'}, 400)
        for name, category in [('../bad.txt','Finance'),('changed.pdf','Finance'),('ok.txt','../bad')]:
            call('edit', {'id':p['id'],'name':name,'category':category}, 400)
        assert call('edit', {'id':p['id'],'name':'Custom name.txt','category':'Travel'})['count']==1
        assert call('preview', {'folder':'Downloads'})['count']==0
        assert next(q for q in call('state')['proposals'] if q['id']==p['id'])['name']=='Custom name.txt'
        assert call('apply', {'ids':[p['id']]})['count']==1
        out=root/'Sorted'/'Travel'/'Custom name.txt'
        assert out.read_text()=='matching example\n' and not (folder/'alpha.txt').exists()
        batch=next(o['batch'] for o in call('state')['operations'] if o['status']=='done')
        assert call('undo', {'batch':batch})['count']==1
        assert (folder/'alpha.txt').read_text()=='matching example\n' and not out.exists()
        q=next(q for q in call('state')['proposals'] if q['src'].endswith('beta.txt'))
        (folder/'beta.txt').write_text('changed after preview!')
        assert call('apply', {'ids':[q['id']]})['count']==0
        assert call('preview', {'folder':'Downloads'})['count']>=1
        new=[p for p in call('state')['proposals'] if p['src'].endswith('beta.txt')]
        assert len(new)==1 and new[0]['id']!=q['id']
        assert call('dismiss', {'ids':[new[0]['id']]})['count']==1
        print('PASS: mocked local AI and semantic retrieval, source excerpts, validation, no AI side effects, duplicate scan, edit, apply, undo, stale refresh and dismiss')
    finally:
        proc.terminate()
        try: proc.wait(timeout=5)
        except subprocess.TimeoutExpired: proc.kill(); proc.wait()
        model.shutdown(); model.server_close()
