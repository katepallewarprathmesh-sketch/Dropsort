#!/usr/bin/env python3
"""Validate JSON inference against retrained sklearn pipeline on public samples."""
import sys,json
from pathlib import Path
import numpy as np
from sklearn.feature_extraction.text import TfidfVectorizer
from sklearn.linear_model import LogisticRegression
from sklearn.pipeline import make_pipeline
ROOT=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(ROOT/'scripts'))
from evaluate_external import MAPPING
from test_independent_source import load_predictor

def main():
    sample=json.loads((ROOT/'data/sinabis_text_experiment.json').read_text(encoding='utf-8'))
    train=sample['train']; test=sample['test']; independent=json.loads((ROOT/'data/independent_companydocs_sample.json').read_text())['records']
    model=make_pipeline(TfidfVectorizer(lowercase=True,strip_accents='unicode',ngram_range=(1,2),max_features=20000,sublinear_tf=True,dtype=np.float32),
        LogisticRegression(C=1,max_iter=1000,class_weight='balanced',random_state=42))
    model.fit([r['text'] for r in train],[MAPPING[r['theme']] for r in train])
    texts=[r['text'] for r in test]+[r['text'] for r in independent]+['', '   ', 'unknown file', 'देयक और रसीद', 'facture de vente']
    p=model.predict_proba(texts);pred=model.classes_[p.argmax(axis=1)];score=p.max(axis=1)
    pp,ss=load_predictor()(texts)
    assert all(pred==pp), 'Class predictions differ from scikit-learn'
    assert np.allclose(score,ss,atol=1e-6,rtol=1e-6), 'Scores differ from scikit-learn'
    print('PASS:',len(texts),'export/scikit-learn predictions match; max score difference',float(np.max(abs(score-ss))))
if __name__=='__main__':main()
