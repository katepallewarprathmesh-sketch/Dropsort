import { NextRequest } from 'next/server';
export const dynamic = 'force-dynamic';
const allowed = new Set(['health', 'state', 'sample', 'preview', 'apply', 'undo', 'edit', 'dismiss', 'duplicates']);
async function forward(request: NextRequest, { params }: { params: Promise<{ path: string[] }> }) {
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
