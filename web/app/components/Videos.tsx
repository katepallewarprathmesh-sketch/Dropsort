'use client';

import {useEffect, useRef, useState} from 'react';
import {Pause, Play} from 'lucide-react';

const mediaVersion = '20261214';
const films = [
  {id:'review', label:'01 / PREVIEW', title:'A home for everything.', description:'Preview a folder and review suggested names and destinations before organizing.'},
  {id:'edit', label:'02 / RENAME', title:'Make it yours.', description:'Edit a suggested name and save it to your review queue.'},
  {id:'undo', label:'03 / UNDO', title:'Always a way back.', description:'Organize the selected files, then undo the batch from your activity.'},
];
type Film = typeof films[number];

function VideoCard({film}: {film: Film}) {
  const videoRef = useRef<HTMLVideoElement>(null);
  const visible = useRef(false);
  const userPaused = useRef(false);
  const userStarted = useRef(false);
  const [playing, setPlaying] = useState(false);
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    const video = videoRef.current;
    if (!video) return;
    const motion = window.matchMedia('(prefers-reduced-motion: reduce)');
    const update = () => {
      if (visible.current && !document.hidden && !userPaused.current && (!motion.matches || userStarted.current)) {
        // Muted inline playback is allowed by most browsers. If it is blocked,
        // the play button remains available and the poster stays in place.
        video.play().catch(() => setPlaying(false));
      } else {
        video.pause();
      }
    };
    const observer = 'IntersectionObserver' in window ? new IntersectionObserver(entries => {
      visible.current = entries[0]?.isIntersecting ?? false;
      update();
    }, {threshold: 0.15}) : null;
    if (observer) observer.observe(video);
    else { visible.current = true; update(); }
    document.addEventListener('visibilitychange', update);
    motion.addEventListener('change', update);
    return () => {
      observer?.disconnect();
      document.removeEventListener('visibilitychange', update);
      motion.removeEventListener('change', update);
      video.pause();
    };
  }, []);

  function toggle() {
    const video = videoRef.current;
    if (!video) return;
    if (video.paused) {
      userPaused.current = false;
      userStarted.current = true;
      setFailed(false);
      video.play().catch(() => setPlaying(false));
    } else {
      userPaused.current = true;
      video.pause();
    }
  }

  return <article className="video-card">
    <div className="video-frame">
      <video ref={videoRef} muted loop playsInline disablePictureInPicture disableRemotePlayback preload="none" poster={`/videos/${film.id}.png?v=${mediaVersion}`}
        aria-label={`${film.title} Silent DropSort demonstration using sample files`}
        onPlay={() => setPlaying(true)} onPause={() => setPlaying(false)} onError={() => {setPlaying(false); setFailed(true);}}>
        <source src={`/videos/${film.id}.webm?v=${mediaVersion}`} type="video/webm" />
        Your browser does not support video.
      </video>
      {!failed && <button type="button" className="video-toggle" onClick={toggle}
        aria-label={`${playing ? 'Pause' : 'Play'} ${film.title} demonstration`} title={`${playing ? 'Pause' : 'Play'} demonstration`}>
        {playing ? <Pause size={15} fill="currentColor" aria-hidden="true"/> : <Play size={15} fill="currentColor" aria-hidden="true"/>}
      </button>}
      {failed && <span className="video-unavailable">Video unavailable</span>}
    </div>
    <div className="video-copy"><span>{film.label}</span><h3>{film.title}</h3><p>{film.description}</p><p className="video-source">DropSort walkthrough · sample files</p></div>
  </article>;
}

export default function Videos() {
  return <div className="video-grid">{films.map(film => <VideoCard film={film} key={film.id}/>)}</div>;
}
