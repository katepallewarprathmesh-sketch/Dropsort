"""Desktop UI smoke test: local search works and users are not asked for keys."""
from playwright.sync_api import sync_playwright
import os,sys
url=sys.argv[1] if len(sys.argv)>1 else 'http://127.0.0.1:3005/'
with sync_playwright() as p:
    options={'headless':True,'args':['--no-sandbox']}
    if os.environ.get('DROPSORT_CHROMIUM_PATH'):options['executable_path']=os.environ['DROPSORT_CHROMIUM_PATH']
    browser=p.chromium.launch(**options);page=browser.new_page(viewport={'width':1200,'height':850});page.set_default_timeout(12000)
    page.add_init_script('''
      window.calls=[];let selected=false;window.__TAURI__={core:{invoke:async(cmd,args)=>{
        if(cmd==='watch_status')return null;if(cmd==='choose_folder'){selected=true;return '/test';}
        if(cmd==='desktop_api'){
          window.calls.push(args.path);
          if(args.path==='state')return {root:selected?'/test':'/app',folder:selected?'.':'Downloads',proposals:[{id:'p1',src:'/test/sub/sample.txt',dst:'/test/Sorted/Documents/sample.txt',name:'sample.txt',category:'Documents',why:'Text',size:20}],operations:[],rules:[]};
          if(args.path==='preview')return {count:1,scanned:1,skipped:0,limited:false,errors:[]};
          if(args.path==='keyword-search')return {hits:[{source:'/test/sub/sample.txt',excerpt:'example text',method:'Plain text'}],scanned:1,skipped:0,limited:false};
        }throw new Error('Unexpected command: '+cmd);
      }}};
    ''')
    page.goto(url,wait_until='domcontentloaded');page.get_by_role('button',name='Choose folder').click()
    page.get_by_text('1 file ready for review',exact=False).first.wait_for()
    page.get_by_role('button',name='See details or change selection').click();page.get_by_role('button',name='Edit sample.txt').click()
    assert page.locator('input[type=password]').count()==0
    page.get_by_role('button',name='Close editor').click();page.get_by_role('button',name='Search',exact=True).click()
    page.get_by_label('What are you looking for?').fill('invoice');page.get_by_role('button',name='Search files').click();page.get_by_text('example text').wait_for()
    assert page.evaluate("window.calls.includes('keyword-search')")
    assert page.locator('input[type=password]').count()==0
    assert page.evaluate('localStorage.length')==0 and page.evaluate('sessionStorage.length')==0
    print('PASS: no API key prompt; local keyword search works')
    browser.close()
