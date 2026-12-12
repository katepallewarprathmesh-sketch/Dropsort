import { Apple, ArrowDown, Laptop, Monitor } from 'lucide-react';
import type { Downloads, Platform } from '../lib/releases';

const platforms = [
  {id:'windows', name:'Windows', icon:Monitor, description:'For your Windows PC'},
  {id:'macos', name:'macOS', icon:Apple, description:'For your Mac'},
  {id:'linux', name:'Linux', icon:Laptop, description:'For your Linux desktop'},
] as const;
function sizeText(size:number){return size ? ` · ${(size / 1024 / 1024).toFixed(1)} MB` : '';}
export default function DownloadSection({downloads}:{downloads:Downloads}){
  return <section className="download-section wrap" id="download" aria-labelledby="download-title">
    <div className="download-header"><div><div className="eyebrow">DROPSORT, ON YOUR DESKTOP</div><h2 id="download-title">A little more room.<br/><em>On your computer.</em></h2></div><p>Choose the installer made for your computer. Downloads will appear here as desktop releases become available.</p></div>
    <div className="download-grid">{platforms.map(({id,name,icon:Icon,description})=>{
      const installers=downloads.installers.filter(item=>item.platform===(id as Platform));
      return <article className="download-card" key={id}><div className="download-icon"><Icon size={24}/></div><h3>{name}</h3><p>{description}</p><div className="download-options">{installers.length ? installers.map(item=><a className="btn primary download-link" key={item.url} href={item.url} download><ArrowDown size={17}/><span>Download <small>{item.name}{sizeText(item.size)}</small></span></a>) : <span className="download-pending">{downloads.status==='unknown'?'Check again soon':'In preparation'}</span>}</div></article>;
    })}</div>
    {downloads.status==='available'&&downloads.version&&<p className="release-note">Latest release: {downloads.version}</p>}
  </section>;
}
