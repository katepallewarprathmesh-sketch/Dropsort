import { ArrowRight, Check, Folder, Sparkles } from 'lucide-react';

/** Concept only: the public site cannot operate the Rust engine on a visitor's device. */
export default function HostedWorkspace(){
  return <div className="app-shell hosted-shell">
    <div className="window-bar"><span className="lights"><i/><i/><i/></span><span>DropSort &nbsp; / &nbsp; A simpler workspace</span><span className="window-local"><span/>DESKTOP APP</span></div>
    <div className="hosted-content"><div className="hosted-copy"><div className="eyebrow">A SIMPLER WAY IS COMING</div><h3>Choose a folder.<br/><em>Then just organize.</em></h3><p>We’re working on a shorter path: choose a folder, see a simple summary and organize with one click. Details remain there when you want them.</p><div className="hosted-steps"><span><Check size={14}/> See where files will go</span><span><Check size={14}/> Move only when you choose</span><span><Check size={14}/> Undo recorded batches when possible</span></div><a className="pill-button dark" href="#download">Explore desktop downloads <ArrowRight size={14}/></a><small>This is a preview of work in progress. The current download uses the existing review screen.</small></div>
    <div className="hosted-demo concept-demo" aria-label="Illustration of the planned simpler organizing screen"><div className="hosted-demo-head"><span><Sparkles size={20}/> dropsort.</span><span>COMING SOON · ILLUSTRATION</span></div><div className="concept-body"><div className="eyebrow">YOUR FOLDER</div><h4>Ready when you are.</h4><p>3 files ready to organize</p><div className="concept-folder"><Folder size={17}/><span>Move into <strong>Sorted</strong></span></div><div className="concept-categories"><span>Finance · 1</span><span>Documents · 1</span><span>Travel · 1</span></div><div className="concept-action" aria-hidden="true">Organize 3 files <ArrowRight size={16}/></div><small>Nothing moves until you choose.</small></div></div></div>
  </div>;
}
