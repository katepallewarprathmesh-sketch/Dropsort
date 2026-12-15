#!/usr/bin/env python3
"""Snapshot a predetermined sample of Gretel's public synthetic test split.

Requires duckdb, requests; no keys. No user data. SHA pins the original file.
"""
import hashlib,json
from pathlib import Path
import requests, duckdb
ROOT=Path(__file__).resolve().parents[1]
URL='https://huggingface.co/datasets/gretelai/gretel-pii-masking-en-v1/resolve/main/data/test-00000-of-00001.parquet'
SHA='c89a6bffa838edb0f2fc6686bf35da4930944519ac97308b0b6e32298594b5b1'

def main():
    response=requests.get(URL,timeout=90);response.raise_for_status();data=response.content
    if hashlib.sha256(data).hexdigest()!=SHA: raise RuntimeError('Source revision changed; do not silently change held-out data')
    cache=ROOT/'data/.gretel_test_temporary.parquet'
    try:
        cache.write_bytes(data)
        table=duckdb.execute('SELECT uid,domain,document_type,text FROM read_parquet(?)',[str(cache)]).fetchall()
    finally:cache.unlink(missing_ok=True)
    rows=[{'id':uid,'domain':domain,'document_type':kind,'text':text[:2500]} for uid,domain,kind,text in table[::5]]
    assert len(rows)==1000 and len({r['id'] for r in rows})==1000
    snapshot={'source':'https://huggingface.co/datasets/gretelai/gretel-pii-masking-en-v1',
      'attribution':'Gretel AI (2024), GLiNER Models for PII Detection through Fine-Tuning on Gretel-Generated Synthetic Documents.',
      'license':'Apache-2.0','pinned_parquet_sha256':SHA,
      'changes':'Every fifth row of 5000-row public test split; retained uid, domain, document_type and text truncated to 2500 characters.',
      'note':'Synthetic data may resemble real personal information; not collected from DropSort users. English only, nonrandom, not representative.',
      'records':rows}
    out=ROOT/'data/gretel_independent_v2.json';out.write_text(json.dumps(snapshot,ensure_ascii=False,separators=(',',':'))+'\n',encoding='utf-8')
    print('Saved synthetic external test rows:',len(rows))
if __name__=='__main__':main()
