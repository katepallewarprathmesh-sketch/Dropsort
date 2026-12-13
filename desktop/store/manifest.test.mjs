import test from 'node:test';
import assert from 'node:assert/strict';
import {createManifest,packageVersion} from './manifest.mjs';
const base={identityName:'DropSort.CITest',publisher:'CN=DropSort CI Test',publisherDisplayName:'DropSort CI Test',version:'0.3.1'};
test('maps release versions to four-part Store versions',()=>{assert.equal(packageVersion('0.3.1'),'0.3.1.0');assert.equal(packageVersion('01.2.3'),'1.2.3.0');for(const v of ['1.2','1.2.3.4','1.2.3-beta','65536.0.0'])assert.throws(()=>packageVersion(v));});
test('requires identity and escapes XML',()=>{for(const k of ['identityName','publisher','publisherDisplayName'])assert.throws(()=>createManifest({...base,[k]:''}));const xml=createManifest({...base,publisherDisplayName:'A & B "Studio"'});assert.match(xml,/A &amp; B &quot;Studio&quot;/);assert.match(xml,/runFullTrust/);assert.match(xml,/Windows.FullTrustApplication/);assert.doesNotMatch(xml,/broadFileSystemAccess/);assert.match(xml,/Version="0.3.1.0"/);});
test('rejects unsafe identity values',()=>{for(const name of ['../escape','Test" Name','a','a/b'])assert.throws(()=>createManifest({...base,identityName:name}));assert.throws(()=>createManifest({...base,publisher:'bad publisher'}));});
