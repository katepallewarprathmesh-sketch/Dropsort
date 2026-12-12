// Keep the desktop shell and website on the same review UI without a runtime web server.
import {mkdir,readFile,writeFile} from 'node:fs/promises';
await mkdir('src/generated',{recursive:true});
const component=await readFile('../web/app/components/Organizer.tsx','utf8');
const styles=await readFile('../web/app/style.css','utf8');
await writeFile('src/generated/Organizer.tsx',component);
await writeFile('src/generated/style.css',styles.replace(/^@import[^\n]*\n/,''));
