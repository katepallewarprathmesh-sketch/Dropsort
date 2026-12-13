<div align="center">
  <img src="web/public/brand/dropsort-mark.svg" alt="DropSort draft mark" width="96" />
  <h1>DropSort</h1>
  <p>A local-first file organizer, built with Rust and Tauri.</p>
  <p><a href="https://drop-sort.vercel.app/"><strong>Visit DropSort</strong></a> · <a href="https://github.com/katepallewarprathmesh-sketch/Dropsort/releases/latest">Desktop downloads</a></p>
</div>

## Current status

DropSort is an early desktop preview for Windows, macOS and Linux. Download the latest available build from the [website](https://drop-sort.vercel.app/#download) or [GitHub Releases](https://github.com/katepallewarprathmesh-sketch/Dropsort/releases/latest). Windows builds are currently unsigned, and macOS builds are unsigned and not notarized. Microsoft Store packaging has been tested, but a Store listing requires a verified developer account and Microsoft approval. Linux offers x64 AppImage and DEB; macOS offers Apple silicon and Intel; Windows is x64.

The website includes recordings of the shared DropSort interface connected to the real Rust engine with sample files. The hosted website itself cannot access or organize your local files. The native desktop application does not need a web server to operate.

## What works

- Choose a folder, preview suggestions, edit names and categories, select files to organize, and undo supported batches.
- **Folder rules:** match name text, extension, or both; send matching suggestions to a selected category. Rules are stored per folder and evaluated in the order shown; use the arrows to change priority. Suggestions always require review; creating a rule does not move files or change existing suggestions. Dismiss and preview again to apply changed rules to pending files.
- **Folder watching:** opt in to watch one selected folder while the app is open. Settled new or changed files are queued for review, not moved automatically. Watching is nonrecursive and stops on restart. Details: [folder watching](docs/folder-watching.md).
- **Duplicate finder:** identify exact matches by size and BLAKE3 hash, without moving or deleting them; currently scans up to 200 files.
- **Document text:** read supported plain text, PDFs and images, with size and execution limits. PDF/OCR support requires separately installed Poppler and Tesseract commands. PDF text covers up to 10 pages; OCR of scanned PDFs covers the first page; OCR is currently English.
- **Keyword search:** search pending filenames and the first 32 KB of supported plain-text files (up to 20 MB). Exact-phrase matching is case-insensitive, scans at most 200 pending files and returns at most 50 hits. It is on demand, not an index; it does not search PDF or image contents. No model or network connection is required.
- **Optional AI:** use Google Gemini (online preview) or a user-installed local Ollama service to propose a filename/category or rank up to 12 pending files by meaning. Results require review. Gemini requires an API key, an internet connection and explicit consent for each request; it does not require a locally installed model. Model-backed inference has not yet been verified end to end with a real account or model in our test environment.

## Rules

Choose a folder, open **Rules**, and create a name, a name-contains condition and/or a file extension, and one of the available destinations. If both conditions are supplied, both must match. Matching is case-insensitive. The first matching rule wins; use the up/down buttons to change priority. Rules apply to new previews and watched files for that folder; the default built-in categorization still applies when no rule matches. The destination is a category under that folder's `Sorted` directory. Changing or deleting a rule does not change files or existing pending suggestions.

## AI setup

### Google Gemini (online preview)

1. Open [Google AI Studio](https://aistudio.google.com/api-keys), create a Gemini API key for your Google project, and review the current [pricing](https://ai.google.dev/gemini-api/docs/pricing), quota and [terms](https://ai.google.dev/gemini-api/terms). Free access is not guaranteed; paid-project usage may be billed.
2. In the **desktop app**, preview a folder, edit one suggestion, and choose **Google Gemini**. Enter your API key in the app—do not share it in chat. DropSort keeps the key in session memory and does not save it; re-enter it after restarting.
3. Read the data-sharing notice and opt in before each request. Naming sends the selected filename and up to 12,000 characters of locally extracted text. AI similarity search sends your query and up to 4,000 characters of text from each of up to 12 pending files. Nothing is sent until the requested action is confirmed. Files remain in place unless you approve organization.

Google may use free-tier submissions and responses to improve its products, and human reviewers may process them. **Do not send sensitive, confidential or personal information on Google's unpaid services.** Paid data terms differ; review Google's current terms for your project and region. Cloud AI results are untrusted suggestions, not verified facts. Only the local desktop app exposes the cloud option; the hosted website cannot access your files or API key. Default model names are editable because Google availability changes. The Gemini request and UI paths have automated mock coverage, but have not yet been tested with a real Gemini account.

### Ollama (optional local alternative)

Install [Ollama](https://ollama.com/) and compatible models on your computer, then enter their installed model names in DropSort. Example model names are `qwen2.5:3b` for naming and `nomic-embed-text` for search. Model downloads need internet and disk space and are subject to their own licenses. Extracted content is sent to the configured Ollama service only when you request an AI feature. A locally accessible service may still use a remote model or proxy; use a genuinely local model if you want local inference. Search returns excerpts and similarity scores, not verified answers.

## File safety

File operations are selected by the user, validated by the Rust engine and recorded in a local SQLite journal. Existing destination names are not intentionally overwritten; undo checks the moved file and original path. Moves currently rely on hard links and require the same filesystem. Crash recovery exists but requires broader fault-injection testing. Use copies or disposable files while evaluating this preview. External extractors are separate processes but are not OS-sandboxed. The standalone local HTTP engine has no authentication and must not be exposed to untrusted networks; the desktop app uses an embedded engine instead.

## Development

Prerequisites: Rust stable, Node.js 20+, npm, and OS-specific Tauri build dependencies. To run the local web interface with an engine:

```sh
cargo run -p dropsort-engine
# In another terminal:
cd web
npm ci
npm run dev
```

To build the desktop frontend: `cd desktop && npm ci && npm run build`. Tauri native builds require the platform's prerequisites; see [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).

Tests:

```sh
cargo test --workspace --locked
npm --prefix web run test:downloads
node --test desktop/store/manifest.test.mjs
```

Native release builds run in the four-platform GitHub Actions matrix. The Microsoft Store packaging check is separate and uses a disposable CI test certificate; unsigned Store artifacts are not end-user installers. See [Store preparation](desktop/store/README.md).

## Product roadmap

Still to do: real-machine install/update/uninstall testing; broader file-safety and interruption testing; customizable folder destinations; multiple persistent watched folders and tray controls; easier model/extractor setup; indexed search and grounded answers; and verified distribution/signing where available. Supabase is not required by the local organizer. Any future cloud features require explicit opt-in.

License: [Apache 2.0](LICENSE).
