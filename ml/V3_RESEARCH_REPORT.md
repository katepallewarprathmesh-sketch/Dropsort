# DropSort AI: v3 training experiment

**Decision: research only; do not integrate or deploy.** The model learned a more useful Unknown class on these synthetic samples, but it is not a general file organizer and cannot generate filenames. Zero observed errors on a narrow sample is not proof of safety. No inference service was deployed and no customer data or paid API was used.

## Training and evaluation design

The model is a CPU TF-IDF/logistic-regression text classifier with three outputs: Finance, Documents and Unknown. It was trained on 6,397 fictional documents: 942 Sinabis training examples, 455 previously inspected Company Documents v2 examples, and 5,000 Gretel training-split examples. Resulting heuristic labels: 1,155 Finance, 225 Documents, 5,017 Unknown. Label mappings define an intentionally narrow experiment, not human-reviewed ground truth. Types and scenario IDs were not passed to the model as features.

The 1,000-example Gretel test-split sample is **development data**, not an independent-source test: Gretel's training split is now in training, and the test sample was previously examined. Record IDs do not overlap across Gretel train and development. The experiment checked exact text overlap between all training texts and the insurance sample, but did not rule out near-duplicates, shared generation patterns or broader pretraining overlap.

The different-source comparison uses 1,340 fictional English insurance documents from 173 Gratex scenarios, with every fifth scenario by ID sampled. The entire Gratex sample was outside training; there was no document-level split of documents from the same scenario between train and test. Documents within each scenario are correlated, so 1,340 is **not** 1,340 independent cases. This is a nonrandom, narrow-domain sample and not representative of customers' files. Mapping policy marks invoice as Finance and all other types as Unknown, regardless of whether a user might reasonably sort those documents elsewhere. Many documents have conspicuous type-specific wording, e.g. invoice headings.

This sample was inspected to design the experiment and its predictions have now been examined and used for further exploration. It is not a pristine final benchmark. Synthetic data and heuristic labels cannot measure real-world safety, privacy, extraction, image handling, multilingual performance, or the user's desired renaming quality.

## Fixed guard results

Before this comparison the existing guard was retained unchanged: at least 80 non-whitespace characters, top score at least 0.80 and top class not Unknown. Scores are **uncalibrated**. Both models used the same guard and Gratex scope policy.

| Different-source insurance sample | Previous model | v3 model |
|---|---:|---:|
| Correct Finance suggestions among 220 invoices | 40 | 13 |
| Incorrect suggestions among 1,120 out-of-scope records | 0 | 0 |
| Raw Unknown predictions among those 1,120 | 0 | 1,120 |
| All documents with no suggestion, out of 1,340 | 1,300 | 1,327 |

The raw v3 model also called 217 of 220 invoices Finance; this is **not** the number that passed the guard. Under the guard it made correct invoice suggestions in only 10 of the 173 scenarios, while the other 163 scenarios had no offered invoice. It offered nothing at all for Documents because this sample has no Documents-labeled cases. The apparent improvement in raw Unknown recognition and the reduction in invoice coverage both apply only to this specific sample and mapping.

On the 1,000-example same-source Gretel development sample, the fixed guard offered 28 correct supported suggestions out of 63 and no suggestions among 937 policy-Unknown examples. This is encouraging but is not independent-source evidence and those labels are heuristic.

## Threshold exploration, not a release threshold

Separately, an exploratory Finance cutoff of approximately **0.6629** was selected from the worst observed Finance false-positive score in Gretel development plus a fixed 0.02 margin; the Documents cutoff remained 0.80. This is not probability calibration and does not establish a future error bound. The cutoff was checked against already-inspected Gratex data, not a new test.

At this cutoff, 153/220 invoices were suggested as Finance and 0/1,120 policy-Unknown documents were suggested; at least one invoice was suggested in 119/173 scenarios. In Gretel development, 36/63 supported examples were correctly suggested, with 0/937 policy-Unknown suggestions. These figures are exploratory, with correlated insurance documents and synthetic policy-derived labels. The trained weights retain the original 0.80 guard; the exploratory cutoff is recorded separately and neither policy is production-ready.

## Reproduction and limitations

With Python, NumPy, scikit-learn, requests and DuckDB installed, from the project root:

```sh
python3 ml/scripts/prepare_gretel_holdout.py
python3 ml/scripts/prepare_v3_data.py
OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 python3 ml/scripts/train_three_class_v3.py
OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 python3 ml/scripts/explore_v3_threshold.py
python3 -m unittest discover -s ml/tests -v
```

The two Gretel snapshots are intentionally not committed: although described by their publisher as synthetic, they include realistic-looking credentials and other sensitive-looking data. The preparation scripts reconstruct them locally from public sources with SHA-256 checks; keep these files out of commits and handle them carefully. `prepare_v3_data.py` also reconstructs the Gratex snapshot. Source attribution, licenses and sample descriptions are embedded in the snapshots: Gretel AI (2024), Apache-2.0; Gratex International a.s. (2026), Apache-2.0; Sinabis GmbH (2026), CC BY 4.0; Company Documents v2, Apache-2.0 with upstream MIT/BSD-2 sources. See `THREE_CLASS_EXPERIMENT.md` for source links and earlier context. Source samples contain only provider-described synthetic data, not DropSort users' files.

- `artifacts/text_three_class_v3.json`: experimental JSON weights; not integrated. The exported numerical outputs were compared against scikit-learn on the insurance sample.
- `artifacts/text_three_class_v3_evaluation.json`: per-document predictions, metrics and version/source hashes for the fixed guard.
- `artifacts/text_v3_threshold_exploration.json`: the separate experimental threshold and metrics.
- Running both experiments twice in the same environment produced byte-identical artifacts. This is not a guarantee of identical results across package versions or platforms.

**Next gate:** collect broader licensed training and development data, add representative labels checked by humans, and reserve a new untouched evaluation set grouped by source/scenario, including real-world consented samples, confusing out-of-scope documents, multiple languages, supported file formats and extraction failures. Define and test filename generation and reversible file operations separately. Release only if predeclared safety, coverage, privacy and free-hosting requirements are met. No model can guarantee perfect organization.
