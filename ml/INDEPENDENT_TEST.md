# DropSort AI: independent-source test

**Decision: do not deploy or integrate either experimental model.** The text classifier from the earlier Sinabis experiment is not reliable enough for real files. A high score on synthetic examples from the same generator did not transfer.

## What was tested

The frozen 2-category text model was tested on **455 fictional document texts** from a different source, [Company Documents v2](https://huggingface.co/datasets/AyoubChLin/Company-document-dataset-v2), by Cherguelaine Ayoub (2026). Its dataset card describes the generated documents as Apache-2.0; source-data licenses and attribution are listed in the [dataset's licenses directory](https://huggingface.co/datasets/AyoubChLin/Company-document-dataset-v2/tree/main/licenses). Our snapshot selects, truncates and categorizes examples; see the snapshot's metadata for attribution and changes.

- **245 supported-theme examples:** 200 invoices, account statements, credit notes and receipts are mapped to Finance; 45 employment certificates are mapped to Documents. These mappings are our test policy, not independently verified user preferences.
- **210 out-of-scope examples:** packing slips, goods received notes, inventory reports, purchase orders and shipping orders were designated out-of-scope because these types were not part of the model's 12 training themes. A user could reasonably choose to sort them into Finance or Documents; the designation is for this stress test, not an objective rule.
- Records are the first rows from selected test configurations, **not a random or representative sample**. This sample is dominated by French (226/245 in the supported group), with only 19 supported English examples; results should not be generalized across languages or file types.
- Input was extracted text supplied by the dataset, not actual PDFs, OCR output, or user files. It is independently sourced from training but still synthetic and template-based. Model input excludes source labels, document IDs and filenames.

## Results

| Measurement | Result |
|---|---:|
| Supported-theme examples where top predicted category matched mapping | 200 / 245 (81.6%) |
| Supported examples assigned Finance | 245 / 245 |
| Employment certificates incorrectly assigned Finance | 45 / 45 |
| Supported examples accepted using the **uncalibrated** 0.80 cutoff | 124 / 245 |
| Incorrect among those accepted | 4 / 124 |
| Out-of-scope examples accepted using the same cutoff | 69 / 210 (32.9%) |

Always guessing Finance would also get 200/245 on the supported group. The scores are **not calibrated probabilities**, and the cutoff does not reliably detect unknown document types. A separate small, hand-authored set of 24 off-topic inputs was entirely rejected at this cutoff (including two empty/whitespace inputs rejected explicitly); that comforting result does not override the 69 accepted out-of-scope company documents. No thresholds were tuned using this test.

The older 99.3% result was measured on a different, same-source synthetic split and is **not** evidence of production accuracy.

## Reproduce

From the project root, using Python, NumPy, scikit-learn and the checked-in data and model JSON:

```sh
OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 python3 ml/scripts/test_independent_source.py
OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 python3 ml/scripts/check_export_parity.py
```

The first script reads the fixed snapshot in `data/independent_companydocs_sample.json`, uses the existing frozen `artifacts/text_classifier.json`, and writes `artifacts/independent_companydocs_evaluation.json` with per-theme and per-example results. `--refresh` re-fetches public data and may change the snapshot if the upstream dataset changes. `data/unknown_text_stress.json` contains the 24 fictional hand-authored cases. The parity check retrains the earlier research pipeline from its original fictional training snapshot and confirms numeric predictions match the JSON inference on 908 test inputs; this validates implementation consistency, **not model quality**.

## Next research steps

1. Freeze this snapshot as a **development test**, not an untouched final benchmark: results have now been inspected. Keep future independent sources and document families untouched until final evaluation.
2. Define category policy and an explicit unknown/abstain target, including ambiguous, short, unsupported, multilingual and image-only inputs. Do not infer confidence or use text without explicit consent.
3. Assemble properly licensed and source-separated training/validation data; measure per-class errors, out-of-scope false accepts and coverage. Test on genuinely independent sources and representative permissioned examples before release.
4. Only after the model passes safety, privacy and quality gates should online hosting and desktop integration be considered. Keep existing user-controlled organization and Undo; no user files move on selection.

No production service, paid plan, API key, user-data collection, model integration or deployment was created during this test.
