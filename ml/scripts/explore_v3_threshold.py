#!/usr/bin/env python3
"""Explore class-specific cutoff selected only on same-source development data.
Not calibrated or safe for production. Gratex was previously evaluated and is
therefore an already-inspected exploratory comparison, not an untouched test.
"""
import json,sys,hashlib
from pathlib import Path
import numpy as np
ROOT=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(ROOT/'scripts'))
from train_three_class_v3 import predict_json,gratex_label
from train_three_class import expected,metrics,MIN_CHARS

def main():
    model=ROOT/'artifacts/text_three_class_v3.json'
    dev=json.loads((ROOT/'data/gretel_independent_v2.json').read_text())['records']
    x=[r['text'] for r in dev];y=[expected(r['document_type']) for r in dev]
    pred,score,_=predict_json(model,x)
    false=[float(s) for p,s,t,actual in zip(pred,score,x,y) if p=='Finance' and actual!='Finance' and len(t.strip())>=MIN_CHARS]
    if not false: raise ValueError('No development false positives: insufficient information to choose threshold')
    # Add a small fixed margin over the worst finance false positive seen in
    # development. This is NOT calibrated; future false positives can be higher.
    threshold=min(.99,max(.5,max(false)+.02))
    def decide(p,s,t):
        if len(t.strip())<MIN_CHARS or p=='Unknown':return 'Unknown'
        limit=threshold if p=='Finance' else .8
        return str(p) if s>=limit else 'Unknown'
    dc=[decide(p,s,t) for p,s,t in zip(pred,score,x)]
    data=json.loads((ROOT/'data/gratex_independent_v3.json').read_text())
    test=data['records'];tx=[r['text'] for r in test];ty=[gratex_label(r['document_type']) for r in test]
    tp,ts,_=predict_json(model,tx);td=[decide(p,s,t) for p,s,t in zip(tp,ts,tx)]
    report={'note':'Exploratory only. Cutoff selected on source-related development and checked on already inspected Gratex data. Not calibration or untouched testing.',
       'finance_threshold':float(threshold),'documents_threshold':.8,'minimum_characters':MIN_CHARS,
       'dev_finance_false_positives_before_cutoff':len(false),'dev_worst_false_score':max(false),
       'development':metrics(y,pred,dc),'already_inspected_gratex':metrics(ty,tp,td),
       'model_sha256':hashlib.sha256(model.read_bytes()).hexdigest()}
    (ROOT/'artifacts/text_v3_threshold_exploration.json').write_text(json.dumps(report,indent=2)+'\n')
    print('Finance threshold (uncalibrated):',round(threshold,4))
    print('Development:',report['development']);print('Inspected Gratex:',report['already_inspected_gratex'])
if __name__=='__main__':main()
