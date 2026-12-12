import React from 'react';
import {createRoot} from 'react-dom/client';
import Organizer from './generated/Organizer';
import './generated/style.css';
import './desktop.css';
createRoot(document.getElementById('root')!).render(<React.StrictMode><main className="desktop"><header className="desktop-head"><div className="brand"><span className="desktop-logo">✳</span>dropsort.</div><span>Your workspace, thoughtfully organized.</span></header><Organizer desktopMode/></main></React.StrictMode>);
