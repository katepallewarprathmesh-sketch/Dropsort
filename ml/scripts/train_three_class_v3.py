#!/usr/bin/env python3
"""Broader synthetic negative training, plus different-source insurance test.
Research only; no production inference, user files, paid APIs, or user keys.
"""
import json,sys,hashlib,platform
from collections import Counter
from pathlib import Path
import numpy as np, sklearn
from sklearn.feature_extraction.text import TfidfVectorizer
from sklearn.linear_model import LogisticRegression
from sklearn.pipeline import make_pipeline
ROOT=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(ROOT/'scripts'))
from evaluate_external import MAPPING
from train_three_class import expected, decisions, metrics, CUTOFF, MIN_CHARS

# Test grouping was fixed in advance: only invoice is within supported types.
# Other insurance documentation is designated Unknown by policy, even though
# users might prefer other folders. This is NOT a general-purpose gold standard.
def gratex_label(document_type):return 'Finance' if document_type=='invoice' else 'Unknown'

def predict_json(path,texts):
    w=json.loads(path.read_text(encoding='utf-8'))
    vec=TfidfVectorizer(lowercase=True,strip_accents='unicode',ngram_range=(1,2),
         vocabulary=w['vocabulary'],sublinear_tf=True,dtype=np.float32)
    vec.fit(['placeholder']);vec.idf_=np.array(w['idf'],dtype=np.float32)
    logits=np.asarray(vec.transform(texts) @ np.array(w['coefficients']).T)+np.array(w['intercept'])
    logits-=logits.max(axis=1,keepdims=True);p=np.exp(logits);p/=p.sum(axis=1,keepdims=True)
    classes=np.array(w['classes']);return classes[p.argmax(axis=1)],p.max(axis=1),p

def main():
    sin=json.loads((ROOT/'data/sinabis_text_experiment.json').read_text(encoding='utf-8'))
    company=json.loads((ROOT/'data/independent_companydocs_sample.json').read_text(encoding='utf-8'))
    gtrain=json.loads((ROOT/'data/gretel_train_v3.json').read_text(encoding='utf-8'))
    gdev=json.loads((ROOT/'data/gretel_independent_v2.json').read_text(encoding='utf-8'))
    test=json.loads((ROOT/'data/gratex_independent_v3.json').read_text(encoding='utf-8'))
    assert not ({r['id'] for r in gtrain['records']} & {r['id'] for r in gdev['records']})
    texts=[r['text'] for r in sin['train']]+[r['text'] for r in company['records']]+[r['text'] for r in gtrain['records']]
    labels=[MAPPING[r['theme']] for r in sin['train']]+[r['expected'].capitalize() if r['expected']=='unknown' else r['expected'] for r in company['records']]+[expected(r['document_type']) for r in gtrain['records']]
    assert len(texts)==len(labels) and set(labels)=={'Finance','Documents','Unknown'}
    valid=[(x,y) for x,y in zip(texts,labels) if x and x.strip()]
    texts,labels=map(list,zip(*valid))
    model=make_pipeline(TfidfVectorizer(lowercase=True,strip_accents='unicode',ngram_range=(1,2),max_features=20000,sublinear_tf=True,dtype=np.float32),
         LogisticRegression(C=1,max_iter=1000,class_weight='balanced',random_state=42))
    model.fit(texts,labels);vec,clf=model
    ext=test['records'];x=[r['text'] for r in ext];y=[gratex_label(r['document_type']) for r in ext]
    assert not (set(texts)&set(x)), 'Exact text collision in train and test'
    p=model.predict_proba(x);pred=model.classes_[p.argmax(axis=1)];score=p.max(axis=1);dec=decisions(pred,score,x)
    old,oldscore,_=predict_json(ROOT/'artifacts/text_three_class_research.json',x);olddec=decisions(old,oldscore,x)
    dev=gdev['records'];dx=[r['text'] for r in dev];dy=[expected(r['document_type']) for r in dev]
    dp=model.predict_proba(dx);dclasses=model.classes_[dp.argmax(axis=1)];dscore=dp.max(axis=1)
    ddec=decisions(dclasses,dscore,dx)
    weights={'type':'experimental_three_class_text_tfidf_logreg_v3','classes':clf.classes_.tolist(),
      'lowercase':True,'strip_accents':'unicode','token_pattern':vec.token_pattern,'ngram_range':[1,2],
      'sublinear_tf':True,'norm':'l2','vocabulary':{k:int(v) for k,v in vec.vocabulary_.items()},
      'idf':vec.idf_.tolist(),'coefficients':clf.coef_.tolist(),'intercept':clf.intercept_.tolist(),
      'policy':{'minimum_characters':MIN_CHARS,'uncalibrated_score_threshold':CUTOFF,'unknown_behavior':'abstain'},
      'warning':'Exploratory only. Unknown handling and confidence are not production validated. Do not deploy.'}
    path=ROOT/'artifacts/text_three_class_v3.json';path.write_text(json.dumps(weights,separators=(',',':'))+'\n',encoding='utf-8')
    check_pred,check_score,check_p=predict_json(path,x)
    assert np.all(check_pred==pred) and np.allclose(p,check_p,rtol=1e-6,atol=1e-6)
    report={'description':'Exploratory synthetic-only model and independent-source, narrow-domain test. Not a production validation.',
      'train_count':len(labels),'train_counts':dict(Counter(labels)),'train_sources':['Sinabis','Company Documents v2 previously inspected sample','Gretel training split'],
      'gretel_test_now_development':'Same publisher and generator family now in training; previously inspected and no longer independent.',
      'test_source':test['source'],'test_scenario_count':test['scenario_count'],
      'test_label_policy':{'Finance':['invoice'],'Unknown':'other document types, by conservative experimental scope'},
      'test_sample_sha256':hashlib.sha256((ROOT/'data/gratex_independent_v3.json').read_bytes()).hexdigest(),
      'model_sha256':hashlib.sha256(path.read_bytes()).hexdigest(),'guard':{'min_characters':MIN_CHARS,'uncalibrated_threshold':CUTOFF,'unknown_top_abstains':True},
      'external_v3':metrics(y,pred,dec),'external_previous_model':metrics(y,old,olddec),
      'gretel_same_source_development':metrics(dy,dclasses,ddec),
      'vocabulary_size':len(vec.vocabulary_),'export_max_probability_difference':float(np.max(np.abs(p-check_p))),
      'versions':{'python':platform.python_version(),'sklearn':sklearn.__version__,'numpy':np.__version__},
      'cases':[{'id':r['id'],'scenario_id':r['scenario_id'],'type':r['document_type'],'expected':a,'raw_class':str(b),'score':round(float(s),6),'decision':d}
               for r,a,b,s,d in zip(ext,y,pred,score,dec)]}
    (ROOT/'artifacts/text_three_class_v3_evaluation.json').write_text(json.dumps(report,indent=2)+'\n',encoding='utf-8')
    print('Train',len(labels),dict(Counter(labels)));print('External scenarios:',test['scenario_count'])
    print('External v3:',report['external_v3']);print('External previous:',report['external_previous_model'])
    print('Gretel same-source development:',report['gretel_same_source_development'])
if __name__=='__main__':main()
