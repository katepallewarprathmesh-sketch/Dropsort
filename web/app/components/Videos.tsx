const films=[
  {id:'review',label:'01 / PREVIEW',title:'A home for everything.',description:'Preview a folder and review suggested names and destinations before organizing.'},
  {id:'edit',label:'02 / RENAME',title:'Make it yours.',description:'Edit a suggested name and save it to your review queue.'},
  {id:'undo',label:'03 / UNDO',title:'Always a way back.',description:'Organize the selected files, then undo the batch from your activity.'},
];
export default function Videos(){return <div className="video-grid">{films.map(f=><article className="video-card" key={f.id}><div className="video-frame"><video controls playsInline preload="none" poster={`/videos/${f.id}.png`} aria-label={`${f.title} Recorded DropSort demonstration with sample files`}><source src={`/videos/${f.id}.webm`} type="video/webm"/>Your browser does not support this video.</video></div><div className="video-copy"><span>{f.label}</span><h3>{f.title}</h3><p>{f.description}</p><p className="video-source">Recorded in DropSort · sample files</p></div></article>)}</div>}
