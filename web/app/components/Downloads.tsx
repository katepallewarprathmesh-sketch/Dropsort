import { Apple, ArrowDown, Laptop, Monitor } from 'lucide-react';
import type { Downloads, Platform, Installer } from '../lib/releases';

const platforms = [
  {id:'windows', name:'Windows', icon:Monitor, description:'For your Windows PC'},
  {id:'macos', name:'macOS', icon:Apple, description:'For your Mac'},
  {id:'linux', name:'Linux', icon:Laptop, description:'For your Linux desktop'},
] as const;
function installerLabel(item:Installer){
  const n=item.name.toLowerCase();
  const arch=/aarch64|arm64/.test(n)?'Apple silicon':/x64|amd64|x86_64/.test(n)?(item.platform==='macos'?'Intel':'64-bit'):'';
  const format=n.endsWith('.appimage')?'AppImage':n.endsWith('.deb')?'DEB':n.endsWith('.rpm')?'RPM':n.endsWith('.msi')?'MSI':n.endsWith('.pkg')?'PKG':n.endsWith('.dmg')?'DMG':'Installer';
  return [arch, format].filter(Boolean).join(' · ');
}
function sizeText(size:number){return size ? `${(size / 1024 / 1024).toFixed(1)} MB` : '';}
export default function DownloadSection({downloads}:{downloads:Downloads}){
  return <section className="download-section wrap" id="download" aria-labelledby="download-title">
    <div className="download-header"><div><div className="eyebrow">DROPSORT, ON YOUR DESKTOP</div><h2 id="download-title">A little more room.<br/><em>On your computer.</em></h2></div><p>Choose the installer made for your computer and make a little more room for what matters.</p></div>
    <div className="download-grid">{platforms.map(({id,name,icon:Icon,description})=>{
      const installers=downloads.installers.filter(item=>item.platform===(id as Platform));
      return <article className="download-card" key={id}><div className="download-card-head"><div className="download-icon"><Icon size={23}/></div><div><h3>{name}</h3><p>{description}</p></div></div><div className="download-options">{installers.length ? installers.map(item=><a className="download-link" key={item.url} href={item.url} aria-label={`Download DropSort for ${name}, ${installerLabel(item)}${item.size?`, ${sizeText(item.size)}`:''}`}><span className="download-link-icon"><ArrowDown size={18}/></span><span className="download-link-copy"><strong>Download for {name}</strong><small>{installerLabel(item)}{item.size?` · ${sizeText(item.size)}`:''}</small></span><span className="download-arrow" aria-hidden="true">↗</span></a>) : <span className="download-pending">{downloads.status==='unknown'?'Check again soon':'In preparation'}</span>}</div></article>;
    })}</div>
    {downloads.status==='available'&&downloads.version&&<p className="release-note">Latest release: {downloads.version}. Preview installers are unsigned; macOS is not notarized. Use copies or backups when evaluating. PDF and image text extraction may require separately installed Poppler and Tesseract.</p>}
  </section>;
}
