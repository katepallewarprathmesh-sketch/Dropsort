"""Run against a local Vite preview: python3 desktop/tests/watch_ui.py [URL]."""
from playwright.sync_api import sync_playwright
import sys
url=sys.argv[1] if len(sys.argv)>1 else 'http://127.0.0.1:3002/'
with sync_playwright() as p:
    browser=p.chromium.launch(executable_path='/opt/playwright/browsers/chromium-1247/chrome-linux64/chrome',args=['--no-sandbox'])
    page=browser.new_page(viewport={'width':1200,'height':800});page.set_default_timeout(10000)
    page.add_init_script('''
      let selected=false, watching=false, proposals=[];
      window.calls=[];window.__TAURI__={core:{invoke:async(command,args)=>{
        window.calls.push(command+':'+(args?.path||''));
        if(command==='choose_folder'){selected=true;watching=false;return '/safe/chosen';}
        if(command==='watch_start'){watching=true;return {running:true,queued:0,error:null};}
        if(command==='watch_stop'){watching=false;return null;}
        if(command==='watch_status')return watching?{running:true,queued:proposals.length,error:null}:null;
        if(command==='desktop_api' && args.path==='preview')return {count:0,scanned:0,skipped:0,limited:false,errors:[]};
        if(command==='desktop_api' && args.path==='state')return {root:selected?'/safe/chosen':'/app/workspace',folder:selected?'.':'Downloads',proposals,operations:[]};
        throw new Error('Unexpected '+command);
      }}};
      window.addWatchedFile=()=>{proposals=[{id:'new-file',src:'/safe/chosen/invoice.txt',dst:'/safe/chosen/Sorted/Finance/invoice.txt',name:'invoice.txt',category:'Finance',why:'Invoice',size:42}];};
    ''')
    errors=[];page.on('pageerror',lambda e:errors.append(str(e)))
    page.goto(url,wait_until='domcontentloaded')
    page.get_by_text('More options',exact=True).click()
    assert page.get_by_role('button',name='Watch folder').is_disabled()
    page.get_by_role('button',name='Choose folder').click()
    page.get_by_role('button',name='Watch folder').click()
    assert page.get_by_role('button',name='Pause watching').is_visible()
    assert page.get_by_text('Watching this folder (not subfolders)',exact=False).is_visible()
    page.evaluate('window.addWatchedFile()')
    page.get_by_text('0 of 1 file selected',exact=True).wait_for(timeout=8000)
    page.get_by_role('button',name='See details or change selection').click()
    page.get_by_text('invoice.txt',exact=True).first.wait_for(timeout=8000)
    assert not page.get_by_role('checkbox',name='Select invoice.txt').is_checked(), 'new watched files must not be preselected'
    assert page.get_by_role('button',name='Organize 0 files').is_disabled()
    page.get_by_role('button',name='Pause watching').click()
    assert page.get_by_role('button',name='Watch folder').is_visible()
    assert not errors,errors
    print('PASS: opt-in watching, review-only updates, safe selection and pause')
    print('Commands:',page.evaluate('window.calls'))
    browser.close()
