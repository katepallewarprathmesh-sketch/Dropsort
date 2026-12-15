#!/usr/bin/env python3
"""Fetch public fictional records for external evaluation; no personal user files.

Downloads only dataset rows through the public viewer API. Only basename, theme,
language and row index are persisted; contents and other fields are discarded.
"""
import json
from pathlib import PurePosixPath, Path
import requests

ROOT = Path(__file__).resolve().parents[1]
URL = 'https://datasets-server.huggingface.co/rows'
DATASET = 'sinabis-group/sinabis-1m-synthetic-pdf'
# Predetermined broad offsets; no tuning against model results.
OFFSETS = [100, 100100, 200100, 300100, 400100, 500100, 600100, 700100, 800100, 900100]

def main():
    records = []
    for offset in OFFSETS:
        response = requests.get(URL, params={'dataset': DATASET, 'config':'default','split':'train','offset':offset,'length':100}, timeout=60)
        response.raise_for_status()
        batch=response.json()['rows']
        if len(batch)!=100: raise ValueError('Unexpected size; abort instead of saving partial sample')
        for entry in batch:
            row=entry['row']
            records.append({'row_index':entry['row_idx'], 'filename':PurePosixPath(row['file']).name,'theme':row['theme'],'language':row['lang']})
    if len(records)!=1000 or len({r['row_index'] for r in records})!=1000: raise ValueError('Unexpected rows')
    obj={'source':'https://huggingface.co/datasets/sinabis-group/sinabis-1m-synthetic-pdf',
         'credit':'Sinabis GmbH (2026), Sinabis Green Energy – Synthetic Document Dataset (1M PDFs), CC BY 4.0',
         'license':'https://creativecommons.org/licenses/by/4.0/',
         'sampling':'100 consecutive viewer rows at each of ten predetermined offsets; not a random or representative sample. Dataset is mutable; exact saved snapshot is authoritative.',
         'note':'Fictional public dataset. Only basenames, document themes, language and indices retained, no content.', 'rows':records}
    out=ROOT/'data'/'external_sinabis_sample.json';out.write_text(json.dumps(obj,ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
    from collections import Counter
    print('Saved',len(records),'rows; themes:',dict(Counter(r['theme'] for r in records)))
if __name__=='__main__': main()
