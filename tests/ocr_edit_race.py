"""A user edit during slow extraction must not be overwritten by OCR results.
Uses a fake local OCR command only to control timing; no user files are used.
"""
import json, os, socket, subprocess, sys, tempfile, threading, time
from pathlib import Path
from urllib.request import Request, urlopen
from urllib.error import URLError

binary=str(Path(sys.argv[1]).resolve())
with tempfile.TemporaryDirectory(prefix='dropsort-ocr-race-') as temp:
    root=Path(temp); tools=root/'tools'; tools.mkdir(); signal=root/'ocr-started'
    fake=tools/'tesseract'
    fake.write_text("#!/bin/sh\n: > \"$DROPSORT_OCR_SIGNAL\"\n/bin/sleep 2\n[ \"$OMP_THREAD_LIMIT\" = 1 ] || exit 22\nprintf 'TAX INVOICE\\nVendor: Acme Studio\\nInvoice date: 2026-11-03\\nInvoice No: INV-1042\\n'\n")
    fake.chmod(0o755)
    with socket.socket() as sock:
        sock.bind(('127.0.0.1',0)); port=sock.getsockname()[1]
    proc=subprocess.Popen([binary],env={**os.environ,'PATH':str(tools),'DROPSORT_OCR_SIGNAL':str(signal),'DROPSORT_ROOT':temp,'DROPSORT_ENGINE_ADDR':f'127.0.0.1:{port}'},stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
    def call(path,body=None):
        data=json.dumps(body).encode() if body is not None else None
        with urlopen(Request(f'http://127.0.0.1:{port}/api/{path}',data=data,headers={'Content-Type':'application/json'}),timeout=15) as response:return json.load(response)
    errors=[]; out=[]
    def scan():
        try:out.append(call('preview',{'folder':'Downloads'}))
        except Exception as e:errors.append(e)
    try:
        for _ in range(100):
            try:call('health');break
            except (URLError,ConnectionError):
                if proc.poll() is not None:raise RuntimeError('engine exited')
                time.sleep(.1)
        else:raise RuntimeError('engine did not start')
        (root/'Downloads'/'scan.png').write_bytes(b'synthetic test content')
        worker=threading.Thread(target=scan);worker.start()
        for _ in range(100):
            if signal.exists():break
            time.sleep(.05)
        else:raise RuntimeError('OCR stub did not start')
        item=call('state')['proposals'][0]
        result=call('edit',{'id':item['id'],'name':'My chosen name.png','category':'Travel'})
        assert result['count']==1,result
        worker.join(15);assert not worker.is_alive() and not errors,errors
        assert out[0]['content_read']==1 and out[0]['content_improved']==0,out
        item=call('state')['proposals'][0]
        assert (item['name'],item['category'],item['why'])==('My chosen name.png','Travel','Manually edited'),item
        assert (root/'Downloads'/'scan.png').is_file()
        print('PASS: manual edit wins over concurrent OCR result')
    finally:
        proc.terminate()
        try:proc.wait(timeout=5)
        except subprocess.TimeoutExpired:proc.kill();proc.wait()
