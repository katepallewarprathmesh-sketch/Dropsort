"""Real-tool extraction test: python tests/document_extraction.py <engine binary>.
Requires Poppler's pdfinfo/pdftotext/pdftoppm and Tesseract English in PATH.
All files used here are synthetic fixtures.
"""
from pathlib import Path
import json, os, shutil, socket, subprocess, sys, tempfile, time
from urllib.request import Request, urlopen
from urllib.error import HTTPError, URLError

missing = [tool for tool in ('pdfinfo', 'pdftotext', 'pdftoppm', 'tesseract') if not shutil.which(tool)]
if missing:
    message = 'OCR dependencies unavailable: ' + ', '.join(missing)
    if os.environ.get('DROPSORT_REQUIRE_OCR') == '1':
        print('FAIL: ' + message, file=sys.stderr)
        sys.exit(1)
    print('SKIP: ' + message)
    sys.exit(0)
binary=str(Path(sys.argv[1]).resolve())
fixtures=Path(__file__).parent/'fixtures'
with tempfile.TemporaryDirectory(prefix='dropsort-extract-') as temp:
    with socket.socket() as sock:
        sock.bind(('127.0.0.1',0));port=sock.getsockname()[1]
    proc=subprocess.Popen([binary],env={**os.environ,'DROPSORT_ROOT':temp,'DROPSORT_ENGINE_ADDR':f'127.0.0.1:{port}'},stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
    def call(path,body=None):
        data=json.dumps(body).encode() if body is not None else None
        # The engine allows up to 60 seconds for extraction and up to 45 for
        # a scan, so the client timeout must not expire first under load.
        with urlopen(Request(f'http://127.0.0.1:{port}/api/{path}',data=data,headers={'Content-Type':'application/json'}),timeout=75) as response:return json.load(response)
    try:
        for _ in range(100):
            try:call('health');break
            except (URLError,ConnectionError):time.sleep(.1)
        folder=Path(temp)/'Downloads'
        for name in ('invoice-text.pdf','invoice-scan.pdf','invoice-scan.png','ocr-invoice.pdf','ocr-invoice.png','ocr-later-page.pdf','mixed-text-scan.pdf','eleven-text-pages.pdf'):
            shutil.copy(fixtures/name,folder/name)
        shutil.copy(fixtures/'ocr-invoice.png',folder/'rule-invoice.png')
        added=call('rule-add',{'name':'Keep in Travel','contains':'rule-invoice','extension':'png','category':'Travel'})
        assert added['count']==1,added
        scan=call('preview',{'folder':'Downloads'})
        assert scan['count']==9,scan
        if scan['content_candidates']!=8 or scan['content_read']!=8:
            # Synthetic fixtures only: report which extraction fails without
            # concealing the original aggregate failure or relaxing the test.
            print('Unexpected scan result:',scan,flush=True)
            for item in call('state')['proposals']:
                name=Path(item['src']).name
                if name=='rule-invoice.png':continue
                try:
                    detail=call('extract',{'id':item['id']})
                    print('Diagnostic:',name,'read',detail['method'],flush=True)
                except HTTPError as exc:
                    print('Diagnostic:',name,'failed',exc.read().decode(errors='replace'),flush=True)
        assert scan['content_candidates']==8 and scan['content_read']==8,scan
        assert scan['content_improved']==4 and scan['content_unread']==0 and scan['content_truncated']==1,scan
        items=call('state')['proposals']
        rule_item=next(x for x in items if Path(x['src']).name=='rule-invoice.png')
        assert rule_item['category']=='Travel' and rule_item['name']=='rule-invoice.png' and rule_item['why']=='Rule: Keep in Travel',rule_item
        for name,method in [('invoice-text.pdf','PDF text layer'),('invoice-scan.pdf','OCR of PDF page 1'),('invoice-scan.png','Image OCR')]:
            p=next(x for x in items if Path(x['src']).name==name)
            result=call('extract',{'id':p['id']})
            assert method in result['method'],result
            assert 'ACME' in result['text'].upper() and '12500' in result['text'],result
            assert (folder/name).exists()
            print('PASS:',name,result['method'])
        for name in ('ocr-later-page.pdf','mixed-text-scan.pdf'):
            p=next(x for x in items if Path(x['src']).name==name)
            result=call('extract',{'id':p['id']})
            assert 'PDF text/OCR' in result['method'] and 'ACME STUDIO' in result['text'].upper(),result
            assert p['category']=='Finance' and p['name']=='2026-11-03 - Acme Studio - INV-1042.pdf',p
            if name=='mixed-text-scan.pdf': assert 'Cover letter' in result['text'],result
            print('PASS: invoice on page two',name)
        p=next(x for x in items if Path(x['src']).name=='eleven-text-pages.pdf')
        result=call('extract',{'id':p['id']})
        assert result['truncated'] and 'Synthetic page 10' in result['text'] and 'Synthetic page 11' not in result['text'],result
        print('PASS: PDF page limit is reported')
        generated=[]
        for name in ('ocr-invoice.pdf','ocr-invoice.png'):
            p=next(x for x in items if Path(x['src']).name==name)
            assert p['category']=='Finance' and p['name']==f'2026-11-03 - Acme Studio - INV-1042.{name.rsplit(".",1)[1]}',p
            assert p['why']=='Invoice details from extracted text',p
            assert (folder/name).exists(),'Preview must not move files'
            generated.append(p['id'])
        result=call('apply',{'ids':generated})
        assert result['count']==2 and not result['errors'],result
        for name in ('ocr-invoice.pdf','ocr-invoice.png'):
            ext=name.rsplit('.',1)[1]
            assert not (folder/name).exists()
            assert (Path(temp)/'Sorted'/'Finance'/f'2026-11-03 - Acme Studio - INV-1042.{ext}').is_file()
        state=call('state');batch=next(x['batch'] for x in state['operations'] if x['status']=='done')
        result=call('undo',{'batch':batch})
        assert result['count']==2 and not result['errors'],result
        for name in ('ocr-invoice.pdf','ocr-invoice.png'):
            assert (folder/name).is_file()
        print('PASS: OCR invoice preview, sort, generated filename and batch undo')
    finally:
        proc.terminate()
        try:proc.wait(timeout=5)
        except subprocess.TimeoutExpired:proc.kill();proc.wait()
