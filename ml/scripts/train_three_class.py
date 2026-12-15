#!/usr/bin/env python3
"""Research-only three-class classifier. No personal data, API keys, or network.

Uses earlier Sinabis train and previously inspected CompanyDocs development
sample as training. Gretel is a different-source test, NEVER used for training,
feature selection, hyperparameter choice, or guard selection.
"""
import json, sys, hashlib, platform
from pathlib import Path
from collections import Counter
import numpy as np
import sklearn
from sklearn.feature_extraction.text import TfidfVectorizer
from sklearn.linear_model import LogisticRegression
from sklearn.metrics import confusion_matrix
from sklearn.pipeline import make_pipeline
ROOT=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(ROOT/'scripts'))
from evaluate_external import MAPPING
from test_independent_source import load_predictor as load_old_predictor

# Fixed before model evaluation. Unknown is a deliberately conservative scope
# policy, not a claim that these documents cannot belong in a user's folders.
GRETEL_FINANCE={'Invoice','SalesInvoice','Freight Invoice','TuitionInvoice','Receipt','Payment Receipt',
 'PaymentReceipt','PurchaseReceipt','Donation Receipt','Tax Payment Receipt','MoneyTransferReceipt',
 'Bank Statement','BankStatement','CreditCardStatement','InvestmentAccountStatement','Utility Bill','TaxBill','Property Tax Statement'}
GRETEL_DOCUMENTS={'Birth Certificate','Certificate of Birth','Death Certificate','Marriage Certificate',
 'Divorce Certificate','DiplomaCertificate'}
CUTOFF=.80 # fixed heuristic from earlier prototype, not tuned or calibrated
MIN_CHARS=80 # fixed before examining new test predictions; not validated

def expected(kind):
    if kind in GRETEL_FINANCE:return 'Finance'
    if kind in GRETEL_DOCUMENTS:return 'Documents'
    return 'Unknown'

def decisions(pred,score,texts,has_unknown=True):
    return [str(p) if (t.strip() and len(t.strip())>=MIN_CHARS and score>=CUTOFF and (not has_unknown or p!='Unknown')) else 'Unknown'
        for p,score,t in zip(pred,score,texts)]

def metrics(y,p,dec):
    labels=['Documents','Finance','Unknown'];n=len(y)
    supported=[i for i,a in enumerate(y) if a!='Unknown'];unknown=[i for i,a in enumerate(y) if a=='Unknown']
    offered=[i for i,x in enumerate(dec) if x!='Unknown']
    offered_supported=[i for i in offered if y[i]!='Unknown']
    return {'count':n,'expected_counts':dict(Counter(y)),'raw_predictions':dict(Counter(map(str,p))),
      'raw_confusion_rows_actual_columns_predicted':confusion_matrix(y,p,labels=labels).tolist(),
      'decision_labels':labels,'decision_confusion_rows_actual_columns_predicted':confusion_matrix(y,dec,labels=labels).tolist(),
      'supported_count':len(supported),'supported_correct_offered':sum(dec[i]==y[i] for i in supported),
      'supported_offered':len(offered_supported),'supported_offered_incorrect':sum(dec[i]!=y[i] for i in offered_supported),
      'unknown_count':len(unknown),'unknown_incorrectly_offered':sum(dec[i]!='Unknown' for i in unknown),
      'total_offered':len(offered),'abstained_or_unknown':n-len(offered)}

def main():
    sins=json.loads((ROOT/'data/sinabis_text_experiment.json').read_text(encoding='utf-8'))
    company=json.loads((ROOT/'data/independent_companydocs_sample.json').read_text(encoding='utf-8'))
    external=json.loads((ROOT/'data/gretel_independent_v2.json').read_text(encoding='utf-8'))
    train_text=[r['text'] for r in sins['train']]+[r['text'] for r in company['records']]
    train_y=[MAPPING[r['theme']] for r in sins['train']]+[r['expected'].capitalize() if r['expected']=='unknown' else r['expected'] for r in company['records']]
    assert set(train_y)=={'Finance','Documents','Unknown'} and all(t.strip() for t in train_text)
    model=make_pipeline(TfidfVectorizer(lowercase=True,strip_accents='unicode',ngram_range=(1,2),max_features=20000,sublinear_tf=True,dtype=np.float32),
        LogisticRegression(C=1,max_iter=1000,class_weight='balanced',random_state=42))
    model.fit(train_text,train_y)
    # Additional same-source Sinabis test, previously inspected; development only.
    val=sins['test']; vx=[r['text'] for r in val];vy=[MAPPING[r['theme']] for r in val]
    vp=model.predict_proba(vx);vpred=model.classes_[vp.argmax(axis=1)];vs=vp.max(axis=1)
    vdec=decisions(vpred,vs,vx)
    # Independent-source Gretel test: labels come only from its type metadata.
    ext=external['records']; x=[r['text'] for r in ext];y=[expected(r['document_type']) for r in ext]
    exact_train_overlap=sum(t in set(train_text) for t in x)
    assert exact_train_overlap==0, 'Exact train/external text overlap detected'
    p=model.predict_proba(x);pred=model.classes_[p.argmax(axis=1)];score=p.max(axis=1);dec=decisions(pred,score,x)
    # Frozen original binary model, same min-length and cutoff for comparison.
    oldp,olds=load_old_predictor()(x);olddec=decisions(oldp,olds,x,has_unknown=False)
    by_label={lab:metrics([y[i] for i in range(len(y)) if y[i]==lab],
                          [pred[i] for i in range(len(y)) if y[i]==lab],
                          [dec[i] for i in range(len(y)) if y[i]==lab]) for lab in ('Documents','Finance','Unknown')}
    vec,clf=model
    # Verify JSON-export math in sklearn's feature space (not a separate runtime).
    logits=np.asarray(vec.transform(x) @ clf.coef_.T)+clf.intercept_
    logits-=logits.max(axis=1,keepdims=True); ex=np.exp(logits);ex/=ex.sum(axis=1,keepdims=True)
    assert np.allclose(p,ex,rtol=1e-6,atol=1e-6)
    weights={'type':'experimental_three_class_text_tfidf_logreg','classes':clf.classes_.tolist(),
      'lowercase':True,'strip_accents':'unicode','token_pattern':vec.token_pattern,'ngram_range':[1,2],
      'sublinear_tf':True,'norm':'l2','vocabulary':{k:int(v) for k,v in vec.vocabulary_.items()},'idf':vec.idf_.tolist(),
      'coefficients':clf.coef_.tolist(),'intercept':clf.intercept_.tolist(),
      'policy':{'minimum_characters':MIN_CHARS,'uncalibrated_score_threshold':CUTOFF,'unknown_behavior':'abstain'},
      'warning':'Research only. Threshold not calibrated; unknown not guaranteed. Do not deploy or integrate.'}
    weights_path=ROOT/'artifacts/text_three_class_research.json'
    weights_path.write_text(json.dumps(weights,separators=(',',':'))+'\n',encoding='utf-8')
    # Exercise persisted data, not only in-memory coefficients.
    w=json.loads(weights_path.read_text(encoding='utf-8'))
    exported_vec=TfidfVectorizer(lowercase=True,strip_accents='unicode',ngram_range=(1,2),
        vocabulary=w['vocabulary'],sublinear_tf=True,dtype=np.float32)
    exported_vec.fit(['placeholder']);exported_vec.idf_=np.array(w['idf'],dtype=np.float32)
    z=np.asarray(exported_vec.transform(x) @ np.array(w['coefficients']).T)+np.array(w['intercept'])
    z-=z.max(axis=1,keepdims=True); z=np.exp(z); z/=z.sum(axis=1,keepdims=True)
    assert np.allclose(p,z,rtol=1e-6,atol=1e-6), 'Export runtime parity mismatch'
    results={'description':'Experimental synthetic-only development and different-source stress test, never production validation. Policy-based labels are not independently reviewed.',
      'train_count':len(train_y),'train_counts':dict(Counter(train_y)),
      'training_provenance':['Sinabis existing training snapshot, CC BY 4.0','Company Documents v2 previously inspected sample, Apache 2.0'],
      'prior_company_test_reused_as_training':'Yes. Its previous score is no longer an independent test.',
      'guard':{'minimum_characters':MIN_CHARS,'uncalibrated_score_threshold':CUTOFF,'unknown_top_class_abstains':True},
      'feature_count':len(vec.vocabulary_),'validation_sinabis_previously_inspected':metrics(vy,vpred,vdec),
      'external_source':external['source'],'exact_external_text_overlap_with_training':exact_train_overlap,
      'export_max_absolute_probability_error':float(np.max(np.abs(p-z))),
      'external_sample_sha256':hashlib.sha256((ROOT/'data/gretel_independent_v2.json').read_bytes()).hexdigest(),
      'external_mapping':{'Finance':sorted(GRETEL_FINANCE),'Documents':sorted(GRETEL_DOCUMENTS),'Unknown':'all other types by conservative policy'},
      'external_three_class':metrics(y,pred,dec),'external_old_binary_same_guard':metrics(y,oldp,olddec),
      'external_by_label':by_label,'model_sha256':hashlib.sha256(weights_path.read_bytes()).hexdigest(),
      'versions':{'python':platform.python_version(),'scikit_learn':sklearn.__version__,'numpy':np.__version__},
      'cases':[{'id':r['id'],'type':r['document_type'],'expected':a,'prediction':str(b),'score':round(float(c),6),'decision':d}
          for r,a,b,c,d in zip(ext,y,pred,score,dec)]}
    (ROOT/'artifacts/text_three_class_evaluation.json').write_text(json.dumps(results,indent=2)+'\n',encoding='utf-8')
    print('Training:',len(train_y),dict(Counter(train_y)))
    print('External three-class:',results['external_three_class'])
    print('External old binary with same guards:',results['external_old_binary_same_guard'])
    print('Same-source previously inspected validation:',results['validation_sinabis_previously_inspected'])
if __name__=='__main__':main()
