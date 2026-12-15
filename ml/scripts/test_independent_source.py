#!/usr/bin/env python3
"""Exploratory cross-source and unknown-type test. No user files or keys.

The model is loaded from its existing frozen JSON export; this script does not
train or adjust model weights/threshold. The fixed sample is source-authored
synthetic PDF text, not OCR or real-world files. It is not a release benchmark.
"""
import hashlib, json, sys
from pathlib import Path
from collections import Counter, defaultdict
import requests
import numpy as np
from sklearn.feature_extraction.text import TfidfVectorizer

ROOT=Path(__file__).resolve().parents[1]
DS='AyoubChLin/Company-document-dataset-v2'
URL='https://datasets-server.huggingface.co/rows'
# Fixed test plan: in-scope categories map four finance themes and one document
# theme; other themes were not trained and are an unknown-type stress test.
# 'unknown' here reflects model scope, not a claim about a user's folder preference.
CONFIGS={'invoice':('Finance',50),'credit_note':('Finance',50),
 'account_statement':('Finance',50),'receipt':('Finance',50),
 'employment_certificate':('Documents',45),
 'goods_received_note':('unknown',50),'inventory_report':('unknown',10),
 'packing_slip':('unknown',50),'purchase_order':('unknown',50),
 'shipping_order':('unknown',50)}

def fetch():
    rows=[]
    for config,(label,count) in CONFIGS.items():
        response=requests.get(URL,params={'dataset':DS,'config':config,'split':'test','offset':0,'length':count},timeout=90)
        response.raise_for_status();batch=response.json()['rows']
        if len(batch)!=count: raise ValueError(f'{config}: expected {count}, got {len(batch)}')
        for item in batch:
            r=item['row'];assert r['document_type']==config and r['split']=='test'
            text=r['file_content'][:2500]
            rows.append({'id':r['doc_id'],'theme':config,'locale':r['locale'],
                         'expected':label,'text':text})
    data={'source':'https://huggingface.co/datasets/'+DS,
       'citation':'Cherguelaine, Ayoub. Company Documents v2: Synthetic Business Documents (2026). https://github.com/AyoubCherguelaine/Company-document-dataset-v2',
       'license':'Apache-2.0; underlying Northwind, AdventureWorks, Chinook MIT, and Sakila BSD-2. See source dataset licenses directory.',
       'license_url':'https://huggingface.co/datasets/AyoubChLin/Company-document-dataset-v2/tree/main/licenses',
       'changes':'Selected initial test split rows for 10 selected document types; retained ID, locale, type and first 2500 characters of PDF-extracted text; added our heuristic expected label.',
       'sampling_note':'First records from each config, not a random or representative sample. No actual PDF or OCR used; same source templates across this sample.',
       'records':rows}
    path=ROOT/'data/independent_companydocs_sample.json'
    path.write_text(json.dumps(data,ensure_ascii=False,separators=(',',':'))+'\n',encoding='utf-8')
    return data

def load_predictor():
    weights=json.loads((ROOT/'artifacts/text_classifier.json').read_text(encoding='utf-8'))
    assert weights['classes']==['Documents','Finance'] and weights['ngram_range']==[1,2]
    vec=TfidfVectorizer(lowercase=True,strip_accents='unicode',ngram_range=(1,2),
        vocabulary=weights['vocabulary'],sublinear_tf=True,dtype=np.float32)
    vec.fit(['placeholder']) # initializes transform internals; fixed vocabulary retained
    vec.idf_=np.array(weights['idf'],dtype=np.float32)
    coef=np.array(weights['coefficients'][0],dtype=np.float64);intercept=float(weights['intercept'][0])
    def predict(texts):
        logits=np.asarray(vec.transform([text[:2500] for text in texts]) @ coef).ravel()+intercept
        proba=1/(1+np.exp(-np.clip(logits,-500,500)))
        return np.where(proba>=.5,'Finance','Documents'), np.maximum(proba,1-proba)
    return predict

def main():
    path=ROOT/'data/independent_companydocs_sample.json'
    data=fetch() if not path.exists() or '--refresh' in sys.argv else json.loads(path.read_text(encoding='utf-8'))
    rows=data['records'];assert len({r['id'] for r in rows})==len(rows)
    predict=load_predictor()
    preds,scores=predict([r['text'] for r in rows]); threshold=.8
    # Empty inputs always abstain. A score cutoff is only a demonstrative guard,
    # not verified confidence or an effective unknown-class detector.
    accept=np.array([bool(r['text'].strip()) and score>=threshold for r,score in zip(rows,scores)])
    supported=[i for i,r in enumerate(rows) if r['expected']!='unknown']
    unknown=[i for i,r in enumerate(rows) if r['expected']=='unknown']
    def group(idxs):
        correct=sum(preds[i]==rows[i]['expected'] for i in idxs if rows[i]['expected']!='unknown')
        active=[i for i in idxs if accept[i]]
        return {'count':len(idxs),'accepted':len(active),'abstained':len(idxs)-len(active),
          'supported_correct':int(correct) if all(rows[i]['expected']!='unknown' for i in idxs) else None,
          'supported_accepted_correct':sum(bool(preds[i]==rows[i]['expected']) for i in active) if all(rows[i]['expected']!='unknown' for i in idxs) else None,
          'predictions':dict(Counter(map(str,preds[idxs])))}
    by_theme={theme:group([i for i,r in enumerate(rows) if r['theme']==theme]) for theme in sorted(CONFIGS)}
    by_language={loc:group([i for i,r in enumerate(rows) if r['locale']==loc and r['expected']!='unknown'])
                 for loc in sorted({r['locale'] for r in rows})}
    authored=json.loads((ROOT/'data/unknown_text_stress.json').read_text(encoding='utf-8'))
    ap,asc=predict([e['text'] for e in authored['examples']])
    aok=[bool(e['text'].strip()) and value>=threshold for e,value in zip(authored['examples'],asc)]
    authored_result={'count':len(ap),'accepted':int(sum(aok)),'abstained':int(len(ap)-sum(aok)),
      'cases':[{'id':e['id'],'prediction':str(p),'max_score':round(float(sc),6),'accepted':bool(ok)}
          for e,p,sc,ok in zip(authored['examples'],ap,asc,aok)]}
    out={'description':'External-source, synthetic-only, nonrandom stress test. Expected classes use a coarse manual mapping; unknown is a test policy, not an objective label or a detector.',
         'source':data['source'],'sample_sha256':hashlib.sha256(path.read_bytes()).hexdigest(),
         'model_sha256':hashlib.sha256((ROOT/'artifacts/text_classifier.json').read_bytes()).hexdigest(),
         'scoring':'frozen binary classifier; empty text abstained; uncalibrated max probability >= 0.80 otherwise abstain',
         'count':len(rows),'supported':group(supported),'out_of_scope':group(unknown),
         'supported_by_language':by_language,'by_theme':by_theme,'hand_authored_unknown_stress':authored_result,
         'cases':[{'id':r['id'],'theme':r['theme'],'locale':r['locale'],'expected':r['expected'],
                   'prediction':str(pred),'max_score':round(float(score),6),'accepted':bool(ok)}
                   for r,pred,score,ok in zip(rows,preds,scores,accept)]}
    (ROOT/'artifacts/independent_companydocs_evaluation.json').write_text(json.dumps(out,indent=2)+'\n',encoding='utf-8')
    print('Supported:',out['supported']);print('Out of scope:',out['out_of_scope']);print('Languages:',by_language)
    print('Hand-authored unknown stress:',authored_result['accepted'],'accepted of',authored_result['count'])
    print('By theme:',by_theme)
if __name__=='__main__':main()
