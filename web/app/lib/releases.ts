/** Published desktop installers only. Source archives and engine binaries are not installers. */
export type Platform = 'windows' | 'macos' | 'linux';
export type Installer = { platform: Platform; name: string; url: string; size: number };
export type Downloads = { status: 'available' | 'empty' | 'unknown'; version?: string; installers: Installer[] };
const repository = '/katepallewarprathmesh-sketch/Dropsort/releases/download/';

export function parseRelease(value: unknown): Downloads {
  if (!value || typeof value !== 'object') return {status:'empty',installers:[]};
  const data = value as {draft?:boolean;prerelease?:boolean;tag_name?:unknown;assets?:unknown};
  if (data.draft || data.prerelease || !Array.isArray(data.assets)) return {status:'empty',installers:[]};
  const installers: Installer[] = [];
  for (const candidate of data.assets) {
    if (!candidate || typeof candidate !== 'object') continue;
    const asset = candidate as {name?:unknown;browser_download_url?:unknown;state?:unknown;size?:unknown};
    if (typeof asset.name !== 'string' || typeof asset.browser_download_url !== 'string' || asset.state !== 'uploaded') continue;
    const name = asset.name;
    if (!/dropsort/i.test(name)) continue;
    let url:URL;
    try { url = new URL(asset.browser_download_url); } catch { continue; }
    if (url.protocol !== 'https:' || url.hostname !== 'github.com' || url.port || url.username || url.password || url.search || url.hash || !url.pathname.startsWith(repository)) continue;
    try { if (decodeURIComponent(url.pathname.split('/').pop() || '') !== name) continue; } catch { continue; }
    const platform:Platform|null = /\.msi$/i.test(name) || (/(?:setup|installer|install)/i.test(name) && /\.exe$/i.test(name)) ? 'windows'
      : /\.(?:dmg|pkg)$/i.test(name) ? 'macos'
      : /\.(?:appimage|deb|rpm)$/i.test(name) ? 'linux' : null;
    if (!platform) continue;
    installers.push({platform, name, url:url.toString(), size:typeof asset.size === 'number' && Number.isFinite(asset.size) && asset.size > 0 ? asset.size : 0});
  }
  installers.sort((a,b)=>a.name.localeCompare(b.name));
  return {status:installers.length ? 'available' : 'empty',version:typeof data.tag_name === 'string' ? data.tag_name : undefined,installers};
}

export async function getDownloads():Promise<Downloads> {
  try {
    const response = await fetch('https://api.github.com/repos/katepallewarprathmesh-sketch/Dropsort/releases/latest', {
      headers: {'Accept':'application/vnd.github+json', 'User-Agent':'DropSort-website'},
      next:{revalidate:300}, signal:AbortSignal.timeout(5000),
    });
    if (response.status === 404) return {status:'empty',installers:[]};
    if (!response.ok) return {status:'unknown',installers:[]};
    return parseRelease(await response.json());
  } catch { return {status:'unknown',installers:[]}; }
}
