import { NextRequest } from 'next/server';
export const dynamic = 'force-dynamic';
const allowed = new Set(['health', 'state', 'sample', 'preview', 'keyword-search', 'rule-add', 'rule-delete', 'rule-move', 'apply', 'undo', 'edit', 'dismiss', 'duplicates', 'ai-suggest', 'extract', 'search']);
async function forward(request: NextRequest, { params }: { params: Promise<{ path: string[] }> }) {
  // The Rust engine operates locally, not in a Vercel function.
  if (process.env.VERCEL) return Response.json({error:'Run the DropSort engine locally to organize files.'}, {status:503});
  // Browser mutations must be same-origin JSON. Non-browser local clients can omit Origin.
  if (request.method === 'POST') {
    const type = request.headers.get('content-type')?.split(';', 1)[0].trim().toLowerCase();
    if (type !== 'application/json') return Response.json({error:'JSON required'}, {status:415});
    const origin = request.headers.get('origin');
    const host = request.headers.get('host');
    if (origin) {
      try { if (!host || new URL(origin).host !== host) return Response.json({error:'Origin not allowed'}, {status:403}); }
      catch { return Response.json({error:'Origin not allowed'}, {status:403}); }
    }
  }
  const parts = (await params).path;
  if (parts.length !== 1 || !allowed.has(parts[0])) return Response.json({error:'Not found'}, {status:404});
  const base = process.env.DROPSORT_ENGINE_URL || 'http://127.0.0.1:4312';
  try {
    const response = await fetch(`${base}/api/${parts[0]}`, {method:request.method,headers:{'Content-Type':'application/json'},body:request.method==='POST'?await request.text():undefined,cache:'no-store'});
    return new Response(await response.text(),{status:response.status,headers:{'Content-Type':'application/json','Cache-Control':'no-store'}});
  } catch { return Response.json({error:'Start the DropSort engine to organize files.'},{status:503}); }
}
export const GET=forward;
export const POST=forward;
