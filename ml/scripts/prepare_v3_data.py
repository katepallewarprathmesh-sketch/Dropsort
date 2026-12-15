#!/usr/bin/env python3
"""Snapshot third-party synthetic training and independent test documents.
Requires duckdb and requests. No user files, paid services, or API keys.
"""
import hashlib,json,tempfile
from pathlib import Path
import requests,duckdb
ROOT=Path(__file__).resolve().parents[1]
SOURCES={
'gretel':('https://huggingface.co/datasets/gretelai/gretel-pii-masking-en-v1/resolve/main/data/train-00000-of-00001.parquet','93169003eaa23d0499dbbe26794514216af22bc1bbee71b7b1e1f23edca5ce79'),
'gratex':('https://huggingface.co/datasets/gratex/GNOTHEIA-synthetic-insurance-dataset/resolve/main/data.parquet','fd33ddc244b633fd1965fd3b06e45f8d729326da053c060dcdb5c739035c5502')}

def download(key):
    url,sha=SOURCES[key];r=requests.get(url,timeout=120);r.raise_for_status();data=r.content
    if hashlib.sha256(data).hexdigest()!=sha:raise ValueError('Source changed; cannot silently modify frozen test')
    f=tempfile.NamedTemporaryFile(suffix='.parquet',delete=False,dir=ROOT/'data');f.write(data);f.close();return Path(f.name)

def main():
    paths=[]
    try:
        gp=download('gretel');paths.append(gp)
        rows=duckdb.execute('select uid,domain,document_type,text from read_parquet(?)',[str(gp)]).fetchall()[::10]
        out={'source':'https://huggingface.co/datasets/gretelai/gretel-pii-masking-en-v1','license':'Apache-2.0',
          'credit':'Gretel AI (2024), GLiNER Models for PII Detection through Fine-Tuning on Gretel-Generated Synthetic Documents.',
          'changes':'Sampled every tenth row of training split; retained id, document type, domain and up to 2500 text characters.',
          'source_sha256':SOURCES['gretel'][1], 'note':'Fictional synthetic data, not DropSort user data.',
          'records':[{'id':uid,'domain':domain,'document_type':t,'text':text[:2500]} for uid,domain,t,text in rows]}
        assert len(out['records'])==5000
        (ROOT/'data/gretel_train_v3.json').write_text(json.dumps(out,separators=(',',':'),ensure_ascii=False)+'\n',encoding='utf-8')
        bp=download('gratex');paths.append(bp)
        cases=duckdb.execute('select id,data from read_parquet(?) order by id',[str(bp)]).fetchall()[::5]
        docs=[]
        for caseid,row in cases:
            for d in row['contextDocuments'] or []:
                if d.get('extractedDocumentContent'):
                    docs.append({'scenario_id':caseid,'id':d['extractedDocumentId'],'document_type':d['documentType'],
                        'text':d['extractedDocumentContent'][:2500]})
        assert len({r['id'] for r in docs})==len(docs)
        out={'source':'https://huggingface.co/datasets/gratex/GNOTHEIA-synthetic-insurance-dataset',
          'license':'Apache-2.0','credit':'Gratex International a.s. (2026), GNOTHEIA Synthetic Insurance Dataset, InnovAIte.',
          'changes':'Every fifth scenario by ID; retained scenario ID, document ID, document type and up to 2500 text characters.',
          'source_sha256':SOURCES['gratex'][1], 'note':'Fictional insurance texts, nonrandom sample, documents within scenarios are correlated.',
          'scenario_count':len(cases),'records':docs}
        (ROOT/'data/gratex_independent_v3.json').write_text(json.dumps(out,separators=(',',':'),ensure_ascii=False)+'\n',encoding='utf-8')
        from collections import Counter
        print('Gretel train:',len(rows),'Gratex scenarios:',len(cases),'documents:',len(docs),'types:',dict(Counter(d['document_type'] for d in docs)))
    finally:
        for p in paths:p.unlink(missing_ok=True)
if __name__=='__main__':main()
