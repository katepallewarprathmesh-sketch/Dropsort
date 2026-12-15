"""Ensure missing external OCR tools are reported, not silently described as read."""
from pathlib import Path
import json, os, shutil, socket, subprocess, sys, tempfile, time
from urllib.request import Request, urlopen
from urllib.error import URLError

binary = str(Path(sys.argv[1]).resolve())
fixtures = Path(__file__).parent / 'fixtures'
with tempfile.TemporaryDirectory(prefix='dropsort-no-ocr-') as temp:
    tools = Path(temp) / 'empty-path'; tools.mkdir()
    with socket.socket() as sock:
        sock.bind(('127.0.0.1', 0)); port = sock.getsockname()[1]
    proc = subprocess.Popen([binary], env={**os.environ, 'PATH':str(tools), 'DROPSORT_ROOT':temp,
                            'DROPSORT_ENGINE_ADDR':f'127.0.0.1:{port}'}, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    def call(path, data=None):
        body=json.dumps(data).encode() if data is not None else None
        with urlopen(Request(f'http://127.0.0.1:{port}/api/{path}',data=body,headers={'Content-Type':'application/json'}),timeout=15) as response:
            return json.load(response)
    try:
        for _ in range(100):
            try: call('health'); break
            except (URLError, ConnectionError):
                if proc.poll() is not None: raise RuntimeError('engine exited')
                time.sleep(.1)
        else: raise RuntimeError('engine did not start')
        for name in ('ocr-invoice.pdf','ocr-invoice.png'): shutil.copy(fixtures/name,Path(temp)/'Downloads'/name)
        scan=call('preview',{'folder':'Downloads'})
        assert scan['count']==2 and scan['content_candidates']==2 and scan['content_read']==0 and scan['content_unread']==2,scan
        assert scan['content_improved']==0,scan
        retry=call('preview',{'folder':'Downloads'})
        assert retry['count']==0 and retry['content_candidates']==2 and retry['content_unread']==2,retry
        assert not list((Path(temp)/'Sorted').rglob('*'))
        assert all((Path(temp)/'Downloads'/name).is_file() for name in ('ocr-invoice.pdf','ocr-invoice.png'))
        print('PASS: missing OCR dependencies are reported; no files moved')
    finally:
        proc.terminate()
        try: proc.wait(timeout=5)
        except subprocess.TimeoutExpired: proc.kill();proc.wait()
