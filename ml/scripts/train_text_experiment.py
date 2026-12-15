#!/usr/bin/env python3
"""Train and evaluate a small CPU-only content classifier on fictional texts.

Public synthetic CC-BY-4.0 source. Separate predetermined train/test index
ranges; same source/templates, so not independent-source or real-world proof.
The script never reads any personal files or calls a model API.
"""
import json, sys, hashlib, platform
import sklearn
from pathlib import Path
from collections import Counter
import requests
import numpy as np
from sklearn.feature_extraction.text import TfidfVectorizer
from sklearn.linear_model import LogisticRegression
from sklearn.metrics import accuracy_score, classification_report, confusion_matrix
from sklearn.pipeline import make_pipeline

ROOT=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(ROOT/'scripts'))
from evaluate_external import MAPPING

URL='https://datasets-server.huggingface.co/rows'
DATASET='sinabis-group/sinabis-1m-synthetic-pdf'
TRAIN_OFFSETS=[10000+i*50000 for i in range(20)]
TEST_OFFSETS=[100+i*100000 for i in range(10)]
LIMIT=2500

def download(offsets):
    result=[]
    for offset in offsets:
        r=requests.get(URL,params={'dataset':DATASET,'config':'default','split':'train','offset':offset,'length':100},timeout=60)
        r.raise_for_status(); batch=r.json()['rows']
        if len(batch)!=100: raise ValueError('Unexpected batch length; no partial result saved')
        for item in batch:
            row=item['row'];text=row.get('text') or '';theme=row['theme']
            if theme in MAPPING and text.strip():
                result.append({'row_index':item['row_idx'],'theme':theme,'text':text[:LIMIT]})
    return result

def main():
    # No earlier filename predictions are used in training. Note: external data
    # has already been inspected in this project, so this is exploratory.
    cached=ROOT/'data/sinabis_text_experiment.json'
    if cached.exists() and '--refresh' not in sys.argv:
        existing=json.loads(cached.read_text(encoding='utf-8'));train,test=existing['train'],existing['test']
    else:
        train=download(TRAIN_OFFSETS);test=download(TEST_OFFSETS)
    assert not set(r['row_index'] for r in train)&set(r['row_index'] for r in test)
    snapshot={'source':'https://huggingface.co/datasets/sinabis-group/sinabis-1m-synthetic-pdf',
      'attribution':'Sinabis GmbH (2026), Sinabis Green Energy – Synthetic Document Dataset (1M PDFs), CC BY 4.0',
      'license':'https://creativecommons.org/licenses/by/4.0/',
      'modifications':'Sampled, filtered to selected themes and non-empty text, truncated text to 2500 characters, added split.',
      'warning':'Fictional text; same generated source and templates in both splits. Exploratory, not representative.',
      'train_offsets':TRAIN_OFFSETS,'test_offsets':TEST_OFFSETS,'train':train,'test':test}
    dataset=ROOT/'data/sinabis_text_experiment.json'
    dataset.write_text(json.dumps(snapshot,ensure_ascii=False,separators=(',',':'))+'\n',encoding='utf-8')
    xtrain=[r['text'] for r in train]; ytrain=[MAPPING[r['theme']] for r in train]
    xtest=[r['text'] for r in test]; ytest=[MAPPING[r['theme']] for r in test]
    assert set(ytrain)=={'Finance','Documents'} and set(ytest)=={'Finance','Documents'}
    model=make_pipeline(TfidfVectorizer(lowercase=True,strip_accents='unicode',ngram_range=(1,2),max_features=20000,sublinear_tf=True,dtype=np.float32),
         LogisticRegression(C=1.0,max_iter=1000,class_weight='balanced',random_state=42))
    model.fit(xtrain,ytrain);pred=model.predict(xtest); probs=model.predict_proba(xtest);score=probs.max(axis=1)
    threshold=.8; accepted=score>=threshold
    # Export sanity: binary logistic output is sigmoid of the one stored logit.
    logits=np.asarray(model[0].transform(xtest) @ model[1].coef_.T).ravel()+model[1].intercept_[0]
    exported_positive=1/(1+np.exp(-logits))
    assert np.allclose(probs[:,1],exported_positive,rtol=1e-6,atol=1e-6)
    train_texts=set(xtrain)
    by_theme={theme:{'count':sum(r['theme']==theme for r in test),
        'correct':sum(r['theme']==theme and p==actual for r,p,actual in zip(test,pred,ytest))}
        for theme in sorted(set(r['theme'] for r in test))}
    report={'note':'EXPLORATORY only: synthetic text; index-disjoint but same source and templates. Not a generative model or production-ready.',
      'source':snapshot['source'],'dataset_sha256':hashlib.sha256(dataset.read_bytes()).hexdigest(),
      'theme_mapping':MAPPING,'train_count':len(train),'test_count':len(test),'train_labels':dict(Counter(ytrain)),'test_labels':dict(Counter(ytest)),
      'accuracy':float(accuracy_score(ytest,pred)), 'majority_class_baseline':max(Counter(ytest).values())/len(ytest),
      'classification_report':classification_report(ytest,pred,output_dict=True,zero_division=0),
      'confusion_labels':['Documents','Finance'],'confusion_matrix':confusion_matrix(ytest,pred,labels=['Documents','Finance']).tolist(),
      'uncalibrated_threshold':threshold,'accepted_count':int(accepted.sum()),'accepted_correct':int(sum((pred==ytest)&accepted)),
      'text_limit_characters':LIMIT,'vocabulary_size':len(model[0].vocabulary_),
      'exact_test_text_in_training':sum(text in train_texts for text in xtest),
      'by_theme':by_theme, 'versions':{'python':platform.python_version(),'sklearn':sklearn.__version__,'numpy':np.__version__}}
    vec,clf=model
    weights={'type':'experimental_word_tfidf_logistic_regression_binary', 'classes':clf.classes_.tolist(),
      'lowercase':True,'strip_accents':'unicode','token_pattern':vec.token_pattern,'ngram_range':[1,2],
      'sublinear_tf':True,'norm':'l2','vocabulary':{key:int(value) for key,value in vec.vocabulary_.items()},'idf':vec.idf_.tolist(),
      'coefficients':clf.coef_.tolist(),'intercept':clf.intercept_.tolist(),
      'warning':'Exploratory only. Not calibrated, not production-ready; do not use for automated file operations.'}
    (ROOT/'artifacts/text_evaluation.json').write_text(json.dumps(report,indent=2)+'\n',encoding='utf-8')
    (ROOT/'artifacts/text_classifier.json').write_text(json.dumps(weights,separators=(',',':'))+'\n',encoding='utf-8')
    print('Train/test:',len(train),len(test),'labels:',dict(Counter(ytest)))
    print('Text model accuracy:',round(report['accuracy'],4),'majority:',round(report['majority_class_baseline'],4))
    print('Confusion matrix Documents, Finance:',report['confusion_matrix'])
    print('Accepted at 0.8:',report['accepted_count'],'correct:',report['accepted_correct'])
if __name__=='__main__':main()
