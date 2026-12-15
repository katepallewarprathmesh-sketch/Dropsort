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

- Choose a folder to scan automatically, including files up to eight subfolder levels deep. Click **Organize** once to move selected files into `Sorted` under the chosen folder; opening a folder never moves files. Names and original paths can be reviewed or changed first, but review is optional. Scans are bounded and skip hidden, protected project, system and output folders, links and unsupported types; the interface reports skips and limits. Undo supported batches.
- **Folder rules:** match name text, extension, or both; send matching suggestions to a selected category. Rules are stored per folder and evaluated in the order shown; use the arrows to change priority. Creating a rule does not move files or change existing suggestions. Dismiss and scan again to apply changed rules to pending files.
- **Folder watching:** opt in to watch one selected folder while the app is open. Settled new or changed files are queued for review, not moved automatically. Watching is nonrecursive and stops on restart.
- **Duplicate finder:** identify exact matches by size and BLAKE3 hash, without moving or deleting them; currently scans up to 200 files.
- **Document text:** read supported plain text, PDFs and images, with size and execution limits. During folder scanning, a narrow local rule can use extracted PDF or image text to identify and rename invoices with explicit vendor and date or invoice-number fields. This is not generative AI and does not understand every invoice. PDF/OCR support requires separately installed Poppler and Tesseract commands; they are not bundled. PDF extraction covers up to 10 pages, using English OCR for pages without a text layer; text and images on the same page may not both be read. The PDF page limit is reported as truncation; overly large extraction output may instead be rejected. Scanning reports when it cannot read some PDF or image text, but falls back to filename/file-type suggestions.
- **Keyword search:** search pending filenames and the first 32 KB of supported plain-text files (up to 20 MB). Exact-phrase matching is case-insensitive, scans at most 200 pending files and returns at most 50 hits. It is on demand, not an index; it does not search PDF or image contents. No model or network connection is required.
- **Local suggestions:** filenames and categories use built-in file and text rules without a model, account, API key or internet. These are not generative AI. A no-setup AI service is not yet available in the desktop interface.

## Rules

Choose a folder, open **Rules**, and create a name, a name-contains condition and/or a file extension, and one of the available destinations. If both conditions are supplied, both must match. Matching is case-insensitive. The first matching rule wins; use the up/down buttons to change priority. Rules apply to new previews and watched files for that folder; the default built-in categorization still applies when no rule matches. The destination is a category under that folder's `Sorted` directory. Changing or deleting a rule does not change files or existing pending suggestions.

## AI setup

### AI availability

The desktop interface currently uses local rules and keyword search. No-setup cloud AI is not available yet; no API key is requested from users. Do not treat rule-based suggestions as generative AI. Custom-model experiments and their limitations are documented in [the AI research report](ml/V3_RESEARCH_REPORT.md); the experimental model is not used by the app.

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
