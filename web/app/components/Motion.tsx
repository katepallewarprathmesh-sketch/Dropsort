'use client';
import {useEffect} from 'react';
export default function Motion(){
  useEffect(()=>{
    if(window.matchMedia('(prefers-reduced-motion: reduce)').matches || !('IntersectionObserver' in window))return;
    const targets=document.querySelectorAll('.steps article, .video-card, .principle-grid > div, .end-card, .feature-strip article');
    const observer=new IntersectionObserver(entries=>entries.forEach(entry=>{if(entry.isIntersecting){entry.target.classList.add('is-visible');observer.unobserve(entry.target);}}),{threshold:0.08});
    targets.forEach((el,i)=>{(el as HTMLElement).style.setProperty('--reveal-delay',`${(i%3)*65}ms`);el.classList.add('reveal');observer.observe(el);});
    return ()=>observer.disconnect();
  },[]);
  return null;
}
