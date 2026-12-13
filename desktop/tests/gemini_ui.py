"""Browser test using a mocked desktop bridge, never real data or credentials."""
from playwright.sync_api import sync_playwright
import sys
url=sys.argv[1] if len(sys.argv)>1 else 'http://127.0.0.1:3005/'
with sync_playwright() as p:
 browser=p.chromium.launch(executable_path='/opt/playwright/browsers/chromium-1247/chrome-linux64/chrome',args=['--no-sandbox'])
 page=browser.new_page(viewport={'width':1200,'height':850});page.set_default_timeout(12000)
 page.add_init_script('''
 window.calls=[];let selected=false;window.__TAURI__={core:{invoke:async(command,args)=>{
  if(command==='watch_status')return null;if(command==='choose_folder'){selected=true;return '/test';}
  if(command==='desktop_api'){
   let p=args.path;if(p!=='state')window.calls.push({path:p,body:args.body});
   if(p==='state')return {root:selected?'/test':'/app',folder:selected?'.':'Downloads',proposals:[{id:'p1',src:'/test/sample.txt',dst:'/test/Sorted/Documents/sample.txt',name:'sample.txt',category:'Documents',why:'Text',size:20}],operations:[],rules:[]};
   if(p==='ai-suggest')return {name:'Sample.txt',category:'Finance',reason:'Invoice',model:'mock'};
   if(p==='search')return {hits:[{source:'/test/sample.txt',excerpt:'example text',method:'Plain text',similarity:0.7}],scanned:1,skipped:0};
  }throw new Error('Unexpected command: '+command);
 }}};
 ''')
 errors=[];page.on('pageerror',lambda e:errors.append(str(e)))
 page.goto(url,wait_until='domcontentloaded');page.get_by_role('button',name='Choose folder').click()
 page.get_by_role('button',name='Edit sample.txt').click();assert page.get_by_text('Google data sharing and costs').is_visible()
 assert page.get_by_role('button',name='Analyze text').is_disabled();page.get_by_label('Gemini API key').fill('example-test-key');assert page.get_by_role('button',name='Analyze text').is_disabled()
 page.get_by_label('I agree to send this file',exact=False).check();page.get_by_role('button',name='Analyze text').click();page.get_by_text('Model explanation:',exact=False).wait_for()
 assert page.evaluate("window.calls.filter(x=>x.path==='ai-suggest').length") == 1
 request=page.evaluate("window.calls.find(x=>x.path==='ai-suggest').body");assert request['provider']=='gemini' and request['cloud_consent'] and request['api_key']=='example-test-key'
 assert not page.get_by_label('I agree to send this file',exact=False).is_checked();assert page.evaluate('localStorage.length')==0 and page.evaluate('sessionStorage.length')==0
 page.get_by_role('button',name='Close editor').click();page.get_by_role('button',name='Search',exact=True).click();page.get_by_role('button',name='AI similarity').click();page.get_by_label('What are you looking for?').fill('invoice')
 assert page.get_by_role('button',name='Search files').is_disabled();page.get_by_label('I agree to send the query',exact=False).check();page.get_by_role('button',name='Search files').click();page.get_by_text('example text').wait_for()
 request=page.evaluate("window.calls.find(x=>x.path==='search').body");assert request['provider']=='gemini' and request['cloud_consent'] and request['model']=='gemini-embedding-001'
 assert not page.get_by_label('I agree to send the query',exact=False).is_checked();assert not errors,errors
 print('PASS: consent required per cloud operation; Gemini mock requests; session-only key; local storage untouched')
 browser.close()
