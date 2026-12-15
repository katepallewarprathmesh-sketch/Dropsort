# DropSort filename classifier — research prototype

This experiment trains a small supervised machine-learning classifier from **130 fictional filenames** into ten existing DropSort categories. It does not use Gemini, a pretrained generative model, personal files, customer data, internet access, or API keys. Training ran on the assistant's sandbox CPU, not on an app user's computer. It is a proof of concept for categorization, **not** the requested no-key generative AI service, and is not integrated into the desktop app or deployed.

## Reproduce

On a machine where Python 3, NumPy, and scikit-learn are already installed:

```sh
OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 python3 ml/train_baseline.py
```

The evaluated versions are recorded in `artifacts/evaluation.json`. `data/synthetic_filenames.json` contains the hand-written, fictional train/test sets. No data is pulled from the network. The generated `artifacts/filename_classifier.json` stores TF-IDF vocabulary, weights, IDF values, and labels as data (not an executable pickle). It is not an application-ready runtime; the script checks its classifier math against scikit-learn's TF-IDF matrix, but no independent inference implementation has been validated.

## Read the evaluation carefully

The test set is just **40 manually authored fictional names** from the same author and patterns as the training set. Its scores are not estimates of real-world accuracy, and comparison is only with a hand-coded approximation of the current rules' **filename-only subset**, not verified by running the actual engine; real DropSort can also inspect supported text and apply user rules. See `evaluation.json` for every prediction and error. A separately listed set of 20 ambiguous fictional filenames has no ground-truth labels and cannot be used to estimate accuracy. The 0.60 threshold is a heuristic, not a calibrated confidence or safety guarantee. The split has no exact filename duplicates, but name patterns and stems are related. Most cases are English and ordinary extensions; ambiguous, multilingual, deceptive and uncommon names are poorly represented.

The model only sees the filename. It cannot read PDFs or images, understand a document, generate a better name, or answer questions. Its scores must not be used to move files automatically. The app's current user-controlled rules and review flow remain the safe fallback.

## Before any release

1. Define the actual AI tasks and labeling policy, including abstaining when an example is ambiguous. Do not silently train on customer files or filenames.
2. Obtain permissioned, representative examples with documentation and independently reviewed labels. Exclude sensitive data; separate training, validation and untouched test data by source/document family, language and time.
3. Compare against the **full** current engine on the same inputs; measure per-category and per-language precision/recall, unknowns, calibration, and potentially harmful moves. Set a target and have a human review results.
4. For naming and understanding content, evaluate a suitably licensed pretrained model or other appropriate technique; the present classifier cannot do that. Free hosted training resources can be interrupted and are not guaranteed. Use only legitimately permitted data and model weights.
5. Investigate a genuine zero-cost hosting option within provider terms, quotas and the owner's ₹0 budget; implement privacy consent, rate limiting and bounded input only after selecting a service. Do not embed provider secrets, ask app users for keys, collect files without consent, or deploy this prototype as a public inference endpoint.
6. Keep inference optional and suggestions reviewable. Verify no overwrites, undo, exclusions, unsupported files and failure handling on Windows, macOS and Linux before shipping.

## December 2026: external dataset and text-model experiment

A separate experiment explores whether text would help where filenames are uninformative. It uses the public **Sinabis Green Energy – Synthetic Document Dataset (1M PDFs)** by **Sinabis GmbH (2026)**, [dataset and attribution](https://huggingface.co/datasets/sinabis-group/sinabis-1m-synthetic-pdf), licensed [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Our snapshots sample, filter and truncate the original records; no user files were collected. The source describes all entities and documents as fictional.

`data/external_sinabis_sample.json` stores only basenames and metadata for 1,000 predetermined viewer rows. For an exploratory filename test, a hand-authored policy maps 662 rows in 12 themes to Finance or Documents; 338 unmapped rows are omitted. Labels are based on document themes, not independently verified user preferences, and filenames often contain only identifiers, so their contents cannot necessarily be inferred. The original filename model matched **436 of 662 (65.9%)**, while labeling every example Finance would match **556 of 662 (84.0%)**. At the original uncalibrated threshold it accepted **0 of 662**. The filename-only rule approximation is not the full engine and receives no document text, so its reported score must not be compared as though it were the actual app. See `artifacts/external_evaluation.json` and rerun:

```sh
OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 python3 ml/scripts/evaluate_external.py
```

`data/sinabis_text_experiment.json` contains truncated **fictional document text** from the same public source (up to 2,500 characters); themes are heuristically mapped to just two categories. `scripts/train_text_experiment.py` trains another small TF-IDF/logistic regression model on CPU, with 942 training and 448 test examples selected from non-overlapping row ranges. The two splits share the **same source, generators and templates**, so this is not an independent-source evaluation. It excludes examples with no extracted text, many unmapped themes and every non-document file type. The task is forced binary classification; it has no reliable way to recognize an out-of-scope file and does **not** perform renaming, OCR, image understanding, document Q&A or text generation.

The text model matched **445 of 448 (99.3%)** mapped labels in this narrow synthetic split (majority-class baseline: 387 of 448, 86.4%). No test text was an exact duplicate of a training excerpt, but template/issuer or near-duplicate leakage has **not** been ruled out. At an arbitrary, uncalibrated 0.80 cutoff, 436 were accepted and all matched these mapped labels. Neither number is evidence of real-world safety or calibrated confidence. The script never sees filenames or themes as input features. The exported JSON model is **not** integrated or deployed. Report: `artifacts/text_evaluation.json`.

Reproduce offline from the saved snapshot, using the versions in the report:

```sh
OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 python3 ml/scripts/train_text_experiment.py
```

Adding `--refresh` fetches public data from the dataset viewer and may change the snapshot if the source changes. The external sample fetcher is `scripts/fetch_external_eval.py`. Both fetchers use `requests` in addition to NumPy and scikit-learn. Data comes from one synthetic source; dataset or model license obligations must accompany redistribution.

**Release gate:** obtain properly permissioned, independently labeled and source-separated evaluation; define more useful categories and an out-of-scope/abstain policy; evaluate multilingual and scanned files; compare the actual engine on identical inputs; and verify privacy and deletion guarantees. Until then, neither model should be used to move, rename, upload or suggest changes to user files.

## Independent-source result: do not deploy

The subsequent frozen-model test on a different fictional document dataset exposed a serious generalization problem: the model predicted Finance for all 245 supported-theme examples, including all 45 employment certificates; 69 of 210 out-of-scope examples passed the old uncalibrated 0.80 score threshold. Read **[INDEPENDENT_TEST.md](INDEPENDENT_TEST.md)** for the test policy, sampling limitations, attribution, reproduction and release decision. The prior same-source 99.3% score must not be used as evidence of real-world performance.

## Three-class follow-ups

An initial research model with an explicit Unknown class selected Unknown for none of 1,000 test examples. See [THREE_CLASS_EXPERIMENT.md](THREE_CLASS_EXPERIMENT.md).

The newer v3 model improved Unknown recognition on the narrow synthetic samples examined, but offers very few invoice suggestions under its fixed guard and is not a filename generator. Its datasets are not a pristine real-world test, and it also fails the release gate. See [V3_RESEARCH_REPORT.md](V3_RESEARCH_REPORT.md) for the results, scope, data attribution and reproduction. Both models remain research only and must not be deployed.
