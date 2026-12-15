#!/usr/bin/env python3
"""Train a tiny experimental filename classifier; inputs are fictional only."""
import json
import hashlib
import platform
import sys
from pathlib import Path
import numpy as np
import sklearn
from sklearn.feature_extraction.text import TfidfVectorizer
from sklearn.linear_model import LogisticRegression
from sklearn.metrics import accuracy_score, f1_score, confusion_matrix
from sklearn.pipeline import make_pipeline

HERE = Path(__file__).resolve().parent
DATA = HERE / 'data' / 'synthetic_filenames.json'
OUT = HERE / 'artifacts'
LABELS = ['Finance','Travel','Documents','Screenshots','Images','Archives','Installers','Video','Audio','Other']

def flatten(split):
    rows = [(name, label) for label, names in split.items() for name in names]
    return [name for name, _ in rows], [label for _, label in rows]

def filename_rule(name):
    """Approximation of built-in filename rules; not verified against the engine."""
    n = name.lower()
    ext = n.rsplit('.', 1)[-1] if '.' in n else ''
    if 'screenshot' in n or 'screen shot' in n: return 'Screenshots'
    if ext in {'png','jpg','jpeg','gif','webp','bmp','tif','tiff'}: return 'Images'
    if ext in {'pdf','txt','md','csv','log','doc','docx','rtf','odt','xls','xlsx'}:
        if any(w in n for w in ['invoice','receipt','bill to','amount due','statement']): return 'Finance'
        if any(w in n for w in ['itinerary','boarding pass','flight ticket','hotel booking']): return 'Travel'
        return 'Documents'
    if ext in {'zip','rar','7z','tar','gz'}: return 'Archives'
    if ext in {'exe','msi','dmg','deb','rpm'}: return 'Installers'
    if ext in {'mp4','mov','mkv','avi','webm'}: return 'Video'
    if ext in {'mp3','wav','m4a','ogg','flac'}: return 'Audio'
    return 'Other'

def main():
    data=json.loads(DATA.read_text(encoding='utf-8'))
    x_train,y_train=flatten(data['train']); x_test,y_test=flatten(data['test'])
    assert set(y_train)==set(LABELS)==set(y_test)
    assert not ({x.casefold() for x in x_train} & {x.casefold() for x in x_test}), 'Training and test filenames overlap'
    assert len(x_train)==len(set(x.casefold() for x in x_train))
    vectorizer=TfidfVectorizer(analyzer='char', ngram_range=(2,4), lowercase=True, sublinear_tf=True, dtype=np.float32)
    classifier=LogisticRegression(C=4.0, max_iter=1000, random_state=42)
    model=make_pipeline(vectorizer,classifier);model.fit(x_train,y_train)
    probabilities=model.predict_proba(x_test);best=probabilities.argmax(axis=1)
    predictions=model.classes_[best]; scores=probabilities.max(axis=1)
    baseline=[filename_rule(x) for x in x_test]
    threshold=0.60 # exploratory heuristic, NOT a calibrated probability or validated safety threshold
    accepted=scores>=threshold
    results=[{'filename':name,'actual':actual,'predicted':str(pred),'score':round(float(score),4),'baseline':rule,'accepted':bool(ok)} for name,actual,pred,score,rule,ok in zip(x_test,y_test,predictions,scores,baseline,accepted)]
    # Ambiguous names are deliberately unlabeled: no accuracy can be computed here.
    # This is a stress check, not a real-world validation set.
    ambiguous=['document.pdf','file123.txt','scan001.pdf','image0001.jpg','misc.bin',
        'untitled.png','report.pdf','final-v2.docx','data.csv','download.zip',
        'data-archive.pdf','flight-receipt.pdf','invoice-screenshot.png','random.mp4',
        'कामकाज.pdf','परिवार.jpg','विवरण.txt','resume.jpg','none','file.part']
    ood_probs=model.predict_proba(ambiguous);ood_best=ood_probs.argmax(axis=1)
    ood=[{'filename':name,'predicted':str(model.classes_[idx]),'score':round(float(probs[idx]),4),'accepted':bool(probs[idx]>=threshold)} for name,probs,idx in zip(ambiguous,ood_probs,ood_best)]
    # Verify the numeric JSON representation produces the same probabilities from
    # the exact sklearn TF-IDF matrix. This does not verify a separate runtime.
    features=vectorizer.transform(x_test)
    logits=features @ classifier.coef_.T + classifier.intercept_
    logits-=logits.max(axis=1,keepdims=True)
    exported_probs=np.exp(logits);exported_probs/=exported_probs.sum(axis=1,keepdims=True)
    assert np.allclose(probabilities,exported_probs,rtol=1e-6,atol=1e-6)
    report={'kind':'experimental filename classifier: not a language model, not a production model',
        'data':'fictional, hand-authored filenames; tiny and nonrepresentative; labels not independently reviewed',
        'baseline_note':'Hand-coded approximation of filename-only built-in rules; not verified against engine and excludes contents and user rules.',
        'train_count':len(x_train),'test_count':len(x_test),'labels':LABELS,
        'dataset_sha256':hashlib.sha256(DATA.read_bytes()).hexdigest(),
        'model_accuracy':round(float(accuracy_score(y_test,predictions)),4),
        'model_macro_f1':round(float(f1_score(y_test,predictions,labels=LABELS,average='macro',zero_division=0)),4),
        'filename_rule_accuracy':round(float(accuracy_score(y_test,baseline)),4),
        'threshold_not_calibrated':threshold,'accepted_count':int(accepted.sum()),
        'accepted_accuracy':round(float(accuracy_score(np.array(y_test)[accepted],predictions[accepted])),4) if accepted.any() else None,
        'test_confusion_matrix_rows_actual_columns_predicted':confusion_matrix(y_test,predictions,labels=LABELS).tolist(),
        'ambiguous_unlabeled_count':len(ood),'ambiguous_unlabeled_accepted':sum(item['accepted'] for item in ood),
        'ambiguous_unlabeled_results':ood,
        'versions':{'python':platform.python_version(),'scikit_learn':sklearn.__version__,'numpy':np.__version__},'predictions':results}
    # Export weights as plain JSON, never as executable pickle. No desktop/runtime integration.
    weights={'type':'experimental_tfidf_logistic_regression','classes':classifier.classes_.tolist(),
        'analyzer':'char','ngram_range':[2,4],'lowercase':True,'sublinear_tf':True,'norm':'l2',
        'vocabulary':vectorizer.vocabulary_,'idf':vectorizer.idf_.tolist(),
        'coefficients':classifier.coef_.tolist(),'intercept':classifier.intercept_.tolist(),
        'warning':'Unvalidated research prototype; do not use for automated file operations.'}
    OUT.mkdir(exist_ok=True);(OUT/'evaluation.json').write_text(json.dumps(report,indent=2,ensure_ascii=False)+'\n',encoding='utf-8')
    (OUT/'filename_classifier.json').write_text(json.dumps(weights,separators=(',',':'),ensure_ascii=False)+'\n',encoding='utf-8')
    print('Training examples:',len(x_train),'held-out examples:',len(x_test))
    print('Experimental model accuracy:',report['model_accuracy'],'macro F1:',report['model_macro_f1'])
    print('Approximate filename-rule baseline accuracy:',report['filename_rule_accuracy'])
    print('Accepted at uncalibrated threshold:',report['accepted_count'],'of',len(x_test),'accuracy:',report['accepted_accuracy'])
    print('Ambiguous unlabeled names accepted:',report['ambiguous_unlabeled_accepted'],'of',len(ambiguous),'(not an accuracy metric)')
    print('Artifact:',OUT/'filename_classifier.json')
if __name__=='__main__':main()
