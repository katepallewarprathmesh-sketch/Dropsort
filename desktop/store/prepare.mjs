import {readFile,writeFile,mkdir,rm,copyFile} from 'node:fs/promises';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
import {createManifest} from './manifest.mjs';

// Run from any directory. No production identity is guessed or committed.
const desktop=path.resolve(path.dirname(fileURLToPath(import.meta.url)),'..');
const args=process.argv.slice(2);
if (args.length!==1 || !['--ci-test','--store'].includes(args[0])) throw new Error('Choose exactly --ci-test or --store');
const test=args[0]==='--ci-test';
const identityName=test?'DropSort.CITest':process.env.MSIX_IDENTITY_NAME;
const publisher=test?'CN=DropSort CI Test':process.env.MSIX_PUBLISHER;
const publisherDisplayName=test?'DropSort CI Test':process.env.MSIX_PUBLISHER_DISPLAY_NAME;
if (!test && [identityName,publisher,publisherDisplayName].some(v=>!v||/placeholder|ci.?test/i.test(v))) throw new Error('Supply all three real Partner Center identity values for a Store package');
const config=JSON.parse(await readFile(path.join(desktop,'src-tauri','tauri.conf.json'),'utf8'));
const manifest=createManifest({identityName,publisher,publisherDisplayName,version:config.version});
const layout=path.join(desktop,'store','work','layout');
await rm(layout,{recursive:true,force:true});await mkdir(path.join(layout,'Assets'),{recursive:true});
await copyFile(path.join(desktop,'src-tauri','target','x86_64-pc-windows-msvc','release','dropsort-desktop.exe'),path.join(layout,'dropsort-desktop.exe'));
for (const name of ['StoreLogo.png','Square150x150Logo.png','Square44x44Logo.png']) await copyFile(path.join(desktop,'src-tauri','icons',name),path.join(layout,'Assets',name));
await writeFile(path.join(layout,'AppxManifest.xml'),manifest);
console.log(`${test?'CI TEST ONLY':'Store identity'} layout prepared at ${layout}`);
