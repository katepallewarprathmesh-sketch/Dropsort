# DropSort AI: three-class research experiment

**Status: not ready for use; do not deploy.** An explicit Unknown class was added, but the new model did not learn to recognize unknown document types reliably on an independently sourced synthetic test.

## Training

The previous model distinguished only Finance and Documents. This experiment retrained a CPU-only TF-IDF/logistic regression classifier with **Finance, Documents and Unknown**. Training used 1,397 examples: 942 from the existing Sinabis synthetic training snapshot and 455 from the Company Documents v2 sample. The latter had already been used for the previous independent test: **it is now training data, not a valid independent test for this model.** The classes are imbalanced: 1,020 Finance, 167 Documents and 210 Unknown. The author-defined categories are coarse heuristics, not user-verified labels.

An attempt to retrieve a broader Company Documents training sample hit the provider's rate limit; the experiment used the existing 455-record snapshot instead. No private files or customer data were accessed. The model is still not a language model, cannot generate names or answer questions, and sees extracted text rather than images.

## Different-source test

A new test uses 1,000 synthetic English passages from [Gretel's synthetic domain-specific documents](https://huggingface.co/datasets/gretelai/gretel-pii-masking-en-v1) (Gretel AI, 2024, Apache-2.0). They were not used for training or choosing the guard. The test takes every fifth row from its 5,000-row test split, so it is not a random or representative sample. Synthetic PII-like text is retained in the snapshot and is described by the dataset as generated data, not DropSort user data.

For this **test policy**, 45 clearly named invoice/receipt/banking types are mapped to Finance, 18 named certificate types to Documents, and the other 937 document types to Unknown. This conservative mapping reflects the narrow scope of the experiment, not the only reasonable way a person might organize those files. Types were mapped using their metadata; metadata was not fed to the classifier. The sample is heavily skewed toward Unknown and synthetic text; accuracy or false-accept rates here do not represent real customers.

The research-only guard abstains when text has fewer than 80 non-whitespace characters, the highest score is below 0.80, or the top class is Unknown. The 0.80 threshold is **uncalibrated**; both thresholds were fixed before inspecting this test's predictions.

| Result under that policy | Three-class model | Previous binary model, same length/score guard |
|---|---:|---:|
| Correct Finance/Documents suggestions among 63 supported examples | 39 | 40 |
| Out-of-scope examples suggested as Finance/Documents, out of 937 | 82 | 99 |
| Total suggestions made, out of 1,000 | 121 | 139 |

All 18 certificate examples were assigned Finance by the raw classifier and then abstained by the guard. Across all 1,000 examples, the raw three-class model **never selected Unknown as its top class**; the abstentions came from the length/score guard, not successful learned unknown recognition. On this particular sample, 82 of the 121 offered suggestions were outside the defined scope. This is not adequate for real file organization. The comparison is descriptive, not proof of a general improvement. No exact test text duplicates were found in training, but near-duplicate or generator overlap was not audited.

## Reproduction and files

From the project root, with NumPy and scikit-learn installed:

```sh
OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 python3 ml/scripts/train_three_class.py
OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 python3 -m unittest discover -s ml/tests -v
```

- `artifacts/text_three_class_research.json`: experimental weights, with no executable pickle.
- `artifacts/text_three_class_evaluation.json`: mapping, source hashes, metrics, and per-example predictions.
- `data/gretel_independent_v2.json`: fixed test snapshot. `scripts/prepare_gretel_holdout.py` can reconstruct it from a SHA-256-pinned public Parquet file; it additionally requires `duckdb` and `requests`.
- `data/sinabis_text_experiment.json`: Sinabis GmbH (2026), [Sinabis Synthetic Document Dataset](https://huggingface.co/datasets/sinabis-group/sinabis-1m-synthetic-pdf), CC BY 4.0; sample and truncation described in its metadata.
- `data/independent_companydocs_sample.json`: Cherguelaine Ayoub (2026), [Company Documents v2](https://huggingface.co/datasets/AyoubChLin/Company-document-dataset-v2), Apache-2.0; upstream underlying datasets carry MIT/BSD-2 licenses, documented by the source.

The training script checks that persisted JSON weights reproduce scikit-learn output for the external test. Tests cover guard behavior and metadata label mapping; they do not establish model safety. Results and weights reproduced byte-for-byte in this environment.

## Next gate

A useful next experiment needs more independently sourced and human-reviewed Unknown examples, better defined organization policy, evaluation by source and language, and a **new** untouched test set: the Gretel results have now been inspected. Reassess whether a more suitable small pretrained model can run within the owner's verified free-hosting constraints. Do not add this model to the app, send user text, launch an inference endpoint, or move files based on these results.
