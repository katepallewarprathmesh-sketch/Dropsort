import type { Metadata } from 'next';
import './style.css';
export const metadata: Metadata = {title:'DropSort — a little less clutter',description:'A considered home for the files in your day.',icons:{icon:'/brand/dropsort-mark.svg'}};
export default function Layout({children}:{children:React.ReactNode}){return <html lang="en"><body>{children}</body></html>}
