import { ArrowRight, Check, FileText, Folder, History, Inbox, LockKeyhole, Sparkles } from 'lucide-react';

/** A truthful hosted preview: Vercel cannot operate the Rust engine on a visitor's device. */
export default function HostedWorkspace(){
  return <div className="app-shell hosted-shell">
    <div className="window-bar"><span className="lights"><i/><i/><i/></span><span>DropSort &nbsp; / &nbsp; Your workspace</span><span className="window-local"><span/>LOCAL-FIRST</span></div>
    <div className="hosted-content"><div className="hosted-copy"><div className="eyebrow">MEET YOUR WORKSPACE</div><h3>A little more room<br/><em>to think.</em></h3><p>Review suggestions, organize selected files, and undo a batch from your own local DropSort workspace.</p><div className="hosted-steps"><span><Check size={14}/> Review before organizing</span><span><Check size={14}/> Local Rust engine</span><span><Check size={14}/> Activity and undo</span></div><a className="pill-button dark" href="#download">Explore desktop downloads <ArrowRight size={14}/></a><small>Windows · macOS · Linux</small></div>
    <div className="hosted-demo" aria-label="Illustration of the DropSort review queue"><div className="hosted-demo-head"><span><Sparkles size={14}/> dropsort.</span><span>ILLUSTRATION</span></div><div className="hosted-demo-body"><div className="hosted-demo-nav"><Inbox size={16}/><History size={16}/><LockKeyhole size={16}/></div><div className="hosted-demo-list"><div className="eyebrow">REVIEW QUEUE</div><h4>Everything in its place.</h4><p>An example of a review before sorting.</p>{[['Invoice.txt','Finance'],['Project notes.txt','Documents'],['Travel plans.txt','Travel']].map(([name,category])=><div className="hosted-demo-row" key={name}><span className="file-icon"><FileText size={15}/></span><strong>{name}</strong><span className="folder-pill"><Folder size={12}/> {category}</span></div>)}</div></div></div></div>
  </div>;
}
