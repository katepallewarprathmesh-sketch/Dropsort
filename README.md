<div align="center">
  <img src="web/public/brand/dropsort-mark.svg" alt="DropSort logo" width="112" />
  <h1>DropSort</h1>
  <p><strong>Your files. Understood. Organized. Searchable.</strong></p>
  <p>A local-first file organizer, built with Rust and Next.js.</p>
  <p>
    <a href="https://drop-sort.vercel.app/"><strong>Explore the website</strong></a> ·
    <a href="#installation">Get started</a> ·
    <a href="#development-setup">Development</a> ·
    <a href="docs/PRODUCT_STRATEGY.md">Product strategy</a>
  </p>
</div>

---

## Introduction

DropSort helps you review, name and organize files in a workspace you control. Preview a folder, inspect proposed destinations, edit suggestions, and move only the files you approve. An activity journal gives you a way to undo supported batches.

The project combines a **Rust/Axum engine**, a **Next.js interface**, and a **SQLite journal**. The organizer runs locally; the hosted website is a product introduction and illustrated preview.

> **Project status:** Early prototype. Use disposable files while the file engine is being hardened. The project is not yet a packaged desktop application.

## Screenshots and demo

- **Website and illustrated preview:** [drop-sort.vercel.app](https://drop-sort.vercel.app/)
- **Interactive local organizer:** run the project below, add example files, and select **Preview folder**.
- The website's motion walkthroughs and workspace preview are **illustrations**, not recordings of real operations. The hosted website cannot access or organize files on your computer.

## Key features

| Feature | Available now |
| --- | --- |
| Review queue | Preview, filter, select, edit and dismiss suggested moves. |
| Categorization | Suggest categories from filenames, extensions and bounded text-invoice details. |
| Document reading | Extract PDF text and perform English OCR on supported images or the first page of a scanned PDF using separately installed tools. |
| AI suggestions | Ask a locally configured Ollama-compatible service to propose a name and category for extracted content. |
| Semantic retrieval | Rank up to 12 pending files against a query using a local embedding service; show source paths and excerpts. |
| Exact duplicates | Compare up to 200 files by size and BLAKE3 hash without moving or deleting them. |
| Activity and undo | Journal approved moves in SQLite and undo supported batches. |

PDF/OCR, local-model suggestions and semantic retrieval are **opt-in and require additional software**. Automatic folder watching, full-document indexing, cited generative answers, cross-volume moves, native installers and production-grade security remain work in progress.

## AI capabilities

DropSort's optional AI workflow is **review-first**: the model proposes; it does not execute file operations. In the review queue, open a file's edit control to extract its text or request a suggested name and category. The **AI Search** view ranks readable pending files and displays excerpts and source paths; it is not a generative question-answering system.

To try the model features, install [Ollama](https://ollama.com/) on the same computer as the Rust engine and download compatible models, for example:

```sh
ollama pull qwen2.5:3b
ollama pull nomic-embed-text
```

Start Ollama, then choose the model names in the interface. Model downloads use the internet, require disk space and have their own license terms. DropSort sends extracted text to the locally configured service **only when you request a model feature**. The service and model are controlled by you; a cloud-backed model or proxy may forward data elsewhere. AI explanations and similarity scores can be wrong and are not verified evidence.

## Architecture

```mermaid
flowchart LR
    User["You"] --> UI["Next.js + TypeScript UI"]
    UI -->|"local HTTP"| API["Rust / Axum engine"]
    API --> Planner["Review and file operations"]
    Planner --> Files["Workspace files"]
    Planner --> Journal[("SQLite journal")]
    API -->|"on request"| Tools["Poppler / Tesseract"]
    API -->|"on request"| AI["Ollama-compatible model service"]
    Website["Hosted website"] -. "setup instructions" .-> User
```

The Rust engine is the authority for file operations. The web UI forwards local API calls to it. Hosted Vercel functions do not run the engine or connect to a visitor's computer.

## Supabase integration

A Supabase project was used for an earlier DropSort waitlist. **This repository's organizer does not currently implement Supabase authentication, synchronization, billing or storage.** Local file operations do not depend on Supabase. Any future cloud features should be explicit opt-ins and keep original files local by default.

## Privacy and security

- Review and approve proposed file moves; analysis does not move files.
- The Rust engine confines operations to its configured workspace, checks file signatures, avoids overwriting destinations, and records operations in SQLite.
- Exact duplicate detection is read-only. AI output is treated as an untrusted suggestion and validated before it can be saved.
- Extraction tools run as separate processes, with output and time limits, but **are not OS-sandboxed**. Install trusted versions and avoid untrusted documents until further hardening.
- The local API does not provide authentication and is not a hardened security boundary. **Keep both services bound to localhost**, never expose them to untrusted networks, and test with disposable files.
- Moves currently rely on hard links and therefore require compatible source and destination paths on the same filesystem. Undo also checks that the destination is unchanged and the original location is free.

## Installation

There are no one-click installers yet. When desktop installers are published as GitHub release assets, the website’s download cards will link directly to the available files. To run the prototype from source on Windows, macOS or Linux, install **Node.js 20+**, npm and a stable [Rust toolchain](https://rustup.rs/), then clone the repository:

```sh
git clone https://github.com/katepallewarprathmesh-sketch/Dropsort.git
cd Dropsort
```

For PDF extraction, install Poppler's `pdftotext` and `pdftoppm`; for image/scanned-PDF OCR, install [Tesseract](https://github.com/tesseract-ocr/tesseract) with English language data. Make these commands available in your `PATH`. These tools are not bundled; installation steps vary by operating system.

The extractor accepts text files, PDFs, PNG, JPEG, TIFF and BMP files up to 20 MB. PDF text extraction checks up to the first 10 pages; if no text is found, OCR processes the first page. Image OCR currently uses English. Outputs and runtime are bounded, and long output may be rejected.

## Development setup

From the repository root, start the engine:

```sh
cargo run -p dropsort-engine
```

In a second terminal, start the frontend:

```sh
cd web
npm ci
npm run dev
```

Open **http://127.0.0.1:3000**, select **Add examples**, and then **Preview folder**. The engine creates a `workspace/Downloads` folder beneath its working directory. Set `DROPSORT_ROOT` to an absolute workspace path before starting the engine to use another location. The default engine address is `127.0.0.1:4312`.

### Tests

```sh
cargo test --workspace --locked
cargo build --workspace --locked
python3 tests/integration.py target/debug/dropsort-engine
python3 tests/document_extraction.py target/debug/dropsort-engine
cd web && npm run test:downloads && npm run build
```

On Windows, use `python` and append `.exe` to the engine binary path. The integration test uses a mock model service; it does not measure model quality. The extraction test uses synthetic fixtures and skips if Poppler or Tesseract is unavailable. GitHub Actions defines Rust engine builds for Windows, macOS and Linux; release artifacts are not full desktop installers.

### Hosted development

For Vercel, set the project root to `web`. The hosted site deliberately displays an illustration and local setup link instead of attempting to access a visitor's files.

## Contributing

Issues and pull requests are welcome. Please describe the problem, keep changes focused, and add tests for behavior changes. For file-operation or extraction changes, include safety, recovery and platform considerations. Do not include real personal documents, secrets or model credentials in the repository; use synthetic fixtures instead.

Before opening a pull request, run the engine tests and frontend build above. See [the product strategy](docs/PRODUCT_STRATEGY.md) for priorities and current gaps.

## License

Licensed under the [Apache License 2.0](LICENSE). Third-party tools and models have their own licenses and distribution terms.
