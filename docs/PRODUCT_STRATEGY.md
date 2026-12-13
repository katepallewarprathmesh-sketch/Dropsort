# DropSort: product strategy and execution gates

## Positioning and first customer

Build a trusted, local-first document organizer for freelancers and small businesses who repeatedly deal with invoices, receipts, client files and tax records on Windows, macOS or Linux. The first purchase decision should be driven by a reliable, reviewable outcome—not a count of AI features. Indian GST/financial-year support can be a later differentiator after a representative test corpus and privacy review exist.

Initial promise to validate: **turn a folder of business documents into understandable names and searchable, reviewable records without automatically uploading originals**. Only advertise supported file formats and workflows that are shipped and tested.

The broader plan—multimodal search, source-cited answers, audio, optional sync and teams—is a portfolio of hypotheses, not a committed feature list or evidence of revenue. Avoid claiming specific model architectures or capabilities for competitors without primary evidence. Nothing in this document guarantees sales.

## Prioritized sequence

1. **Trust and distribution foundation.** Strengthen no-overwrite handling, recoverable cross-volume moves, crash reconciliation, protected paths, authentication/origin protections for local services, automated platform tests, diagnostics and native folder consent. Package the Rust core with a desktop shell and validate real installers before public launch. Build a threat model and fault-injection tests before using valuable files.
2. **Document intelligence.** Isolated, resource-limited worker for PDF text extraction and image OCR, with explicit format support, extractor/model provenance, per-field evidence and uncertainty. Add local model integration as an optional proposal layer, not as a file-operation authority. Evaluate each dependency's license, platform availability, binary size and maintenance. Never claim OCR/PDF support before it exists.
3. **Review-first automation.** Rules, settled-file watching, previewable plans, collision handling and opt-in automatic execution only for explicitly configured policies. All file operations pass a deterministic validator and journal. Duplicates remain reviewable; never silently delete.
4. **Retrieval.** Add incremental local indexing and keyword search first. Test locally hosted embeddings and hybrid search against a labeled query set. Q&A must cite verifiable passages/pages, refuse unsupported answers and respect indexed-folder permissions. Do not label a model-generated explanation as evidence.
5. **Commercial launch.** Ship a reliable onboarding flow, real feature recordings, cross-platform builds, privacy dashboard, purchase and support processes. Supabase from the existing dishrank project is an optional account/billing backend; keep local file operations independent. Before adding any user tables or paid services, design tenant isolation, RLS, account deletion and opt-in data flows.
6. **Expand based on evidence.** Consider financial-year organization, GST invoices, Hindi/Marathi OCR, audio/video and team workflows only after paid users and evaluation sets show demand. Never promise unsupported monetary totals or cross-file factual answers.

## AI boundaries

- The current prototype supports explicitly opted-in Google Gemini cloud suggestions and optional user-triggered Ollama suggestions for bounded extracted text, including supported PDFs and images, plus on-demand semantic retrieval over up to 12 pending proposals. A separately installed model service receives the text. It returns an untrusted draft, not an operation or verified evidence. User review and deterministic validation remain mandatory.
- Use a provider interface as more integrations are introduced; distinguish model access from permissions and filesystem operations. Document network, model licensing, download size, hardware and cost per supported provider.
- A localhost service is not proof of local inference: the user controls the service and model. Cloud-backed models or proxies must be disclosed and explicitly opted into, and original content must not be uploaded by default.
- Do not train on customer documents without explicit permission. Treat files as untrusted prompt-injection input. Enforce bounded extraction, structured outputs and independent path/name validation. Never let models select tools, run commands or write filesystem paths directly.

## Product gates and evidence

| Gate | Evidence required before launch claim |
|---|---|
| Reliable organization | Cross-platform tests, collision and interruption tests, integrity verification and independently reviewed recovery procedure; no known unintended overwrite in the test suite. |
| Document understanding | Consent-cleared representative documents and held-out tests; measure field-level precision/recall, abstention, latency and errors by format/language. Do not imply universal 95% accuracy from a target. |
| Grounded answers | A labeled retrieval/answer set, source-access checks, page/passage citations, and measured unsupported-answer and abstention rates. |
| Local privacy | Data-flow audit including model service, updates and optional cloud; transparent settings and no file content in analytics. |
| Distribution | Installation, update, uninstall and permission testing on supported OS versions; signing/notarization where required. |
| Monetization | Interview target users, test paid demand and support workload; document model/inference and distribution unit costs. Validate pricing before describing it as an offer. |

## Commercial learning loop

Recruit 10–20 freelancers/small businesses, ask for anonymized or synthetic fixtures with informed consent, and measure time to first accepted organization, suggestion acceptance, corrections, undo frequency, retrieval quality and support burden. Interview at least a subset after real use. Compare costs and conversion across a small number of pricing experiments. Track only opt-in aggregate events; never filenames, document text or sensitive entities. Set numerical targets after collecting a baseline.

Prioritize what users repeatedly pay for: dependable invoice/receipt filing, recoverable operations, and fast retrieval. Treat the proposed one-time and business prices as hypotheses; model lifetime inference and update costs before committing to perpetual entitlements. Avoid promising free or unlimited cloud inference without a sustainable cost model.

## Current gaps

The current implementation is a scoped desktop preview with review-first category suggestions, user-ordered folder rules, opt-in one-folder watching while the app is open, and a SQLite move journal. It includes on-demand keyword search of pending filenames and bounded plain text, optional Gemini cloud or Ollama suggestions and ephemeral semantic retrieval, exact duplicate grouping, and bounded PDF/OCR extraction through separately installed tools. Native preview installers exist, but are unsigned (and macOS is not notarized). It has no persistent search index, cited generative Q&A, persistent multi-folder watching, subscription system or validated model-quality benchmark. Broader fault-injection, real-device install/update/uninstall, model-quality and privacy-boundary testing remain necessary. The local HTTP engine is unauthenticated; bind it to localhost and use disposable data while evaluating the preview.
