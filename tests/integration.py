"""Exercise the real engine against disposable files: python tests/integration.py <binary>."""
import json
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
    proc = subprocess.Popen([binary], env={**os.environ, 'DROPSORT_ROOT':temp, 'DROPSORT_ENGINE_ADDR':f'127.0.0.1:{port}'}, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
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
        print('PASS: duplicate scan, validation, edit, apply, undo, stale refresh and dismiss')
    finally:
        proc.terminate()
        try: proc.wait(timeout=5)
        except subprocess.TimeoutExpired: proc.kill(); proc.wait()
