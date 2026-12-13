const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const Module = require('node:module');
const ts = require('typescript');
const file = path.join(__dirname, '../app/lib/releases.ts');
const js = ts.transpileModule(fs.readFileSync(file, 'utf8'), {compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022}}).outputText;
const mod = new Module(file, module); mod.filename = file; mod.paths = module.paths; mod._compile(js, file);
const {parseRelease, getDownloads} = mod.exports;
const base = 'https://github.com/katepallewarprathmesh-sketch/Dropsort/releases/download/v1.0/';
const asset = (name,url=base+name,state='uploaded') => ({name,browser_download_url:url,state,size:1234567});
test('finds published installer assets only, without confusing source and engine binaries',()=>{
 const result=parseRelease({tag_name:'v1.0',assets:[
   asset('DropSort_1.0_x64-setup.exe'),asset('DropSort_1.0_aarch64.dmg'),asset('DropSort_1.0_amd64.deb'),
   asset('dropsort-engine.exe'),asset('DropSort-source.zip'),asset('DropSort_1.0_x64-setup.exe.sig'),
   asset('DropSort_1.0_x64-setup.exe','https://github.com.evil.test/katepallewarprathmesh-sketch/Dropsort/releases/download/v1.0/DropSort_1.0_x64-setup.exe'),
   asset('DropSort.exe','https://example.com/DropSort.exe'),asset('DropSort_1.0_x64-setup.exe',base+'other.exe'),asset('DropSort_1.0_x64-setup.exe',base+'DropSort_1.0_x64-setup.exe','new'),
 ]});
 assert.equal(result.status,'available');assert.deepEqual(result.installers.map(x=>x.platform).sort(),['linux','macos','windows']);
 assert.ok(result.installers.every(x=>x.url.startsWith(base)));assert.equal(result.version,'v1.0');
});
test('rejects drafts, prereleases, missing or malformed assets',()=>{
 for (const r of [{draft:true,assets:[asset('DropSort.pkg')]},{prerelease:true,assets:[asset('DropSort.pkg')]},{assets:null},null]) assert.equal(parseRelease(r).status,'empty');
});
test('reports no release and network failures honestly',async()=>{
 const prior=global.fetch;
 try {global.fetch=async()=>({status:404,ok:false}); assert.equal((await getDownloads()).status,'empty');
 global.fetch=async()=>{throw Error('offline')};assert.equal((await getDownloads()).status,'unknown');}
 finally {global.fetch=prior;}
});

test('download cards render a direct installer link, not a repository page',()=>{
 const file=path.join(__dirname,'../app/components/Downloads.tsx');
 const js=ts.transpileModule(fs.readFileSync(file,'utf8'),{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022,jsx:ts.JsxEmit.ReactJSX,esModuleInterop:true}}).outputText;
 const component=new Module(file,module);component.filename=file;component.paths=module.paths;component._compile(js,file);
 const React=require('react');const {renderToStaticMarkup}=require('react-dom/server');
 const downloads=parseRelease({tag_name:'v1.0',assets:[asset('DropSort_1.0_x64-setup.exe')]});
 const html=renderToStaticMarkup(React.createElement(component.exports.default,{downloads}));
 assert.match(html,/href="https:\/\/github\.com\/katepallewarprathmesh-sketch\/Dropsort\/releases\/download\/v1\.0\/DropSort_1\.0_x64-setup\.exe"/);
 assert.match(html,/Windows/);assert.match(html,/macOS/);assert.match(html,/Linux/);assert.equal((html.match(/In preparation/g)||[]).length,2);
});

test('installer labels explain architecture and format without exposing raw filenames as button text',()=>{
 const file=path.join(__dirname,'../app/components/Downloads.tsx');
 const js=ts.transpileModule(fs.readFileSync(file,'utf8'),{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022,jsx:ts.JsxEmit.ReactJSX,esModuleInterop:true}}).outputText;
 const component=new Module(file,module);component.filename=file;component.paths=module.paths;component._compile(js,file);
 const React=require('react');const {renderToStaticMarkup}=require('react-dom/server');
 const downloads=parseRelease({tag_name:'v1.0',assets:[asset('DropSort_1.0_x64-setup.exe'),asset('DropSort_1.0_aarch64.dmg'),asset('DropSort_1.0_x64.dmg'),asset('DropSort_1.0_amd64.AppImage'),asset('DropSort_1.0_amd64.deb')]});
 const html=renderToStaticMarkup(React.createElement(component.exports.default,{downloads}));
 for(const label of ['Apple silicon · DMG','Intel · DMG','64-bit · AppImage','64-bit · DEB','64-bit · Installer'])assert.ok(html.includes(label),label);
 assert.equal((html.match(/class="download-link"/g)||[]).length,5);
 assert.doesNotMatch(html,/>DropSort_1\.0/);
});
