#!/usr/bin/env python3
"""Evaluate frozen baseline against external fictional document filenames.

The source theme is mapped to our categories by a transparent heuristic, not a
human's opinion about each filename. The model sees basename only, not the theme,
path or document text. This is domain-shift testing, not production validation.
"""
import json, sys
from collections import Counter
from pathlib import Path
import numpy as np
from sklearn.feature_extraction.text import TfidfVectorizer
from sklearn.linear_model import LogisticRegression
from sklearn.metrics import accuracy_score, confusion_matrix
from sklearn.pipeline import make_pipeline

ROOT=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(ROOT))
from train_baseline import flatten, filename_rule

# Fixed before evaluating. These product-policy mappings are approximations;
# themes not listed are excluded rather than treated as known ground truth.
MAPPING={
    'invoice':'Finance','receipt':'Finance','bank_statement':'Finance',
    'workshop_invoice':'Finance','hotel_invoice':'Finance','utility_bill':'Finance',
    'credit_note':'Finance','expense_report':'Finance',
    'certificate':'Documents','maintenance_report':'Documents',
    'insurance_policy':'Documents','timesheet':'Documents',
}

def main():
    sample=json.loads((ROOT/'data/external_sinabis_sample.json').read_text(encoding='utf-8'))
    data=json.loads((ROOT/'data/synthetic_filenames.json').read_text(encoding='utf-8'))
    xtrain,ytrain=flatten(data['train'])
    model=make_pipeline(TfidfVectorizer(analyzer='char',ngram_range=(2,4),lowercase=True,sublinear_tf=True,dtype=np.float32),
        LogisticRegression(C=4.0,max_iter=1000,random_state=42)).fit(xtrain,ytrain)
    rows=[r for r in sample['rows'] if r['theme'] in MAPPING]
    names=[r['filename'] for r in rows]; y=[MAPPING[r['theme']] for r in rows]
    probs=model.predict_proba(names); predictions=model.classes_[probs.argmax(axis=1)]; scores=probs.max(axis=1)
    baseline=[filename_rule(n) for n in names]; threshold=0.60;accepted=scores>=threshold
    by_theme={}
    for theme in sorted(set(r['theme'] for r in rows)):
        indices=[i for i,r in enumerate(rows) if r['theme']==theme]
        by_theme[theme]={'count':len(indices),'model_correct':sum(predictions[i]==y[i] for i in indices),
            'approx_rule_correct':sum(baseline[i]==y[i] for i in indices),
            'accepted':sum(bool(accepted[i]) for i in indices)}
    report={
        'description':'Externally authored synthetic filenames, sampled and mapped by theme; not representative of real user files, and labels not independently human-reviewed.',
        'source':sample['source'],'sample_size':len(sample['rows']),'evaluated_count':len(rows),'excluded_unmapped_count':len(sample['rows'])-len(rows),
        'theme_mapping':MAPPING,'class_counts':dict(Counter(y)),
        'baseline_model_accuracy':round(float(accuracy_score(y,predictions)),4),
        'approximate_filename_rule_accuracy':round(float(accuracy_score(y,baseline)),4),
        'model_predictions':dict(Counter(map(str,predictions))),
        'always_finance_accuracy':round(y.count('Finance')/len(y),4),
        'uncalibrated_threshold':threshold,'accepted':int(accepted.sum()),
        'accepted_correct':int(sum((predictions==y)&accepted)),
        'by_theme':by_theme,
        'rows':[{'row_index':row['row_index'],'filename':row['filename'],'theme':row['theme'],'language':row['language'],
            'mapped_label':label,'prediction':str(pred),'score':round(float(score),4),
            'accepted':bool(ok),'approx_rule':rule} for row,label,pred,score,ok,rule in zip(rows,y,predictions,scores,accepted,baseline)]}
    (ROOT/'artifacts/external_evaluation.json').write_text(json.dumps(report,indent=2,ensure_ascii=False)+'\n',encoding='utf-8')
    print('External sample:',len(sample['rows']),'mapped:',len(rows),'excluded:',len(sample['rows'])-len(rows))
    print('Mapped labels:',report['class_counts'])
    print('Filename classifier accuracy:',report['baseline_model_accuracy'],'approximate rules:',report['approximate_filename_rule_accuracy'])
    print('Accepted at 0.60:',report['accepted'],'correct:',report['accepted_correct'])
    print('Per theme:',by_theme)
if __name__=='__main__':main()
