import React from 'react';
import {createRoot} from 'react-dom/client';
import Organizer from './generated/Organizer';
import './generated/style.css';
import './desktop.css';
createRoot(document.getElementById('root')!).render(<React.StrictMode><main className="desktop"><header className="desktop-head"><div className="brand"><span className="desktop-logo"><svg viewBox="0 0 256 256" xmlns="http://www.w3.org/2000/svg" aria-hidden="true" width="24" height="24"><rect width="256" height="256" rx="72" fill="#6546bb"/><path d="M128 38C106 65 68 100 68 139c0 33 27 59 60 59s60-26 60-59c0-39-38-74-60-101Z" fill="#fff"/><path d="M128 38v42c0 10 8 18 18 18h30c-13-24-33-46-48-60Z" fill="#d7c7ff"/><path d="M88 132h80M96 149h64M107 166h42" fill="none" stroke="#6546bb" strokeWidth="10" strokeLinecap="round"/><circle cx="184" cy="69" r="7" fill="#d7c7ff"/></svg></span>dropsort.</div><span>Your workspace, thoughtfully organized.</span></header><Organizer desktopMode/></main></React.StrictMode>);
