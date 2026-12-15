"""Desktop bridge smoke test for automatic folder scanning, with synthetic files."""
from playwright.sync_api import sync_playwright
import os,sys
url=sys.argv[1] if len(sys.argv)>1 else 'http://127.0.0.1:3005/'
with sync_playwright() as p:
    options={'headless':True,'args':['--no-sandbox']}
    if os.environ.get('DROPSORT_CHROMIUM_PATH'):options['executable_path']=os.environ['DROPSORT_CHROMIUM_PATH']
    browser=p.chromium.launch(**options)
    page=browser.new_page(viewport={'width':1200,'height':850});page.set_default_timeout(12000)
    page.add_init_script('''
      let selected=false, scanned=false, applied=false;window.calls=[];
      window.__TAURI__={core:{invoke:async(cmd,args)=>{
        window.calls.push({cmd, path:args?.path, body:args?.body});
        if(cmd==='watch_status')return null;
        if(cmd==='choose_folder'){selected=true;return 'C:\\\\Users\\\\Sample\\\\Documents';}
        if(cmd==='desktop_api'&&args.path==='preview'){if(args.body.folder!=='.')throw new Error('Wrong folder');scanned=true;return {count:1,scanned:1,skipped:0,limited:false,errors:[],content_improved:0,content_unread:1,content_truncated:1};}
        if(cmd==='desktop_api'&&args.path==='apply'){if(JSON.stringify(args.body.ids)!=='["p1"]')throw new Error('Wrong selection');applied=true;return {count:1,errors:[]};}
        if(cmd==='desktop_api'&&args.path==='undo'){if(args.body.batch!=='b1')throw new Error('Wrong batch');applied=false;return {count:1,errors:[]};}
        if(cmd==='desktop_api'&&args.path==='state')return {root:selected?'C:\\\\Users\\\\Sample\\\\Documents':'C:\\\\App',folder:selected?'.':'Downloads',proposals:scanned&&!applied?[{id:'p1',src:'C:\\\\Users\\\\Sample\\\\Documents\\\\Invoices\\\\2026\\\\receipt.txt',dst:'C:\\\\Users\\\\Sample\\\\Documents\\\\Sorted\\\\Finance\\\\receipt.txt',name:'receipt.txt',category:'Finance',why:'Invoice',size:42}]:[],operations:applied?[{id:'o1',batch:'b1',src:'C:/receipt.txt',dst:'C:/Sorted/Finance/receipt.txt',status:'done',created:'2026-01-01T00:00:00Z'}]:[],rules:[]};
        throw new Error('Unexpected '+cmd);
      }}};
    ''')
    errors=[];page.on('pageerror',lambda e:errors.append(str(e)))
    page.goto(url,wait_until='domcontentloaded');page.get_by_role('button',name='Choose folder').click()
    page.get_by_text('1 file ready for review, including subfolders.',exact=False).first.wait_for()
    page.get_by_text('Could not read text in 1 PDF or image file(s)',exact=False).first.wait_for()
    page.get_by_text('1 file(s) were only partly read',exact=False).first.wait_for()
    assert page.get_by_text('Invoices/2026/receipt.txt',exact=False).count()==0
    assert page.get_by_text('1 of 1 file selected').is_visible()
    assert page.get_by_text('Finance: 1',exact=False).is_visible()
    page.get_by_role('button',name='See details or change selection').click()
    page.get_by_text('Invoices/2026/receipt.txt',exact=False).wait_for()
    page.get_by_role('button',name='Hide details').click()
    assert page.evaluate("window.calls.filter(c=>c.path==='preview').length")==1
    assert page.evaluate("window.calls.filter(c=>c.path==='apply').length")==0
    assert page.get_by_role('button',name='Organize 1 file',exact=True).is_enabled()
    page.get_by_role('button',name='Organize 1 file',exact=True).click()
    page.get_by_text('1 file organized.',exact=True).wait_for()
    assert page.evaluate("window.calls.filter(c=>c.path==='apply').length")==1
    page.get_by_role('button',name='Undo last batch').click()
    page.get_by_text('1 file returned.',exact=True).wait_for()
    assert page.evaluate("window.calls.filter(c=>c.path==='undo').length")==1
    assert not errors,errors
    print('PASS: one-click organize, optional details and undo; no moves before explicit approval')
    browser.close()
