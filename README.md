# DropSort — Rust engine + Next.js frontend

A local-first development slice with a Rust/Axum engine, SQLite journal, and server-rendered Next.js UI. The engine supports reviewing category and text-invoice naming suggestions, applying a selected batch, and undoing that batch. You can edit suggested names and categories, filter or dismiss proposals, and scan a folder for matching files without modifying them. Optional, user-initiated local-model suggestions are available for text files through a separately installed Ollama service. Three original illustrated motion walkthroughs are generated in the browser.

## Run locally (Windows, macOS, Linux)

Prerequisites: Node.js 20+, npm, and stable Rust. In a terminal at the project root:

```sh
cargo run -p dropsort-engine
```

In a second terminal:

```sh
cd web
npm install
npm run dev
```

Open `http://127.0.0.1:3000`, choose **Add examples**, then **Preview folder**. The engine creates a `workspace/Downloads` directory under its working directory and restricts operations to that workspace. To choose a different location set `DROPSORT_ROOT` to an absolute path before starting the engine. The API defaults to `127.0.0.1:4312`. The Next.js server proxies requests to the local engine.

**Keep both processes bound to localhost on real devices.** They do not implement authentication. Do not expose them to an untrusted network. The live preview uses a separate sandbox workspace.

## Hosted website

The Next.js website can be deployed to Vercel with the project root set to `web`. It displays an illustrated product preview and links to local setup. The website does not access visitors' computers or run the Rust engine in Vercel; the local organizer requires the two processes described above. The hosted API deliberately returns 503 instead of attempting a connection to a local engine on the Vercel server.

## Optional local AI for plain-text files

1. Install [Ollama](https://ollama.com/) on the same computer as the Rust engine, then download a compatible local model, for example `ollama pull qwen2.5:3b`. Model downloads use the internet, require disk space and are subject to the model's own terms. Ollama and the model are not bundled with DropSort.
2. Start Ollama on its default local port. In DropSort, preview a folder, open a text suggestion's edit button, and choose **Analyze text**. The installed model name is editable.
3. Review the generated name, category and model explanation; choose **Save suggestion** only if you want them. No file is moved by analysis. Organizing remains a separate user action.

Only `.txt`, `.md`, `.csv` and `.log` files up to 1 MB are supported; at most 16,000 bytes of the selected file and its filename are sent to `127.0.0.1:11434` (the optional `DROPSORT_OLLAMA_PORT` changes the port, not the loopback address). The app validates the returned name and destination category; model explanations are not verified evidence and suggestions can be inaccurate. The service/model is managed by the user: choose a trusted local model and configuration, since a third-party service or cloud-backed model can have its own data handling. This feature does not by itself guarantee that the model service never forwards data. The live preview cannot access Ollama running on your computer.

## Current functionality

Suggestions group files by extension and filename, and read bounded plain-text invoice details. Edit suggestions before applying them; original extensions are preserved. Rescanning refreshes suggestions for files that have changed. The duplicate finder compares file sizes and BLAKE3 hashes for up to 200 regular files in one selected folder; it only reports matches and never moves or deletes them. Each approved batch is journaled in SQLite. Moves use a hard-link-and-unlink strategy with BLAKE3 verification and no-overwrite creation, so they require source and destination to support hard links on the same filesystem. Undo checks that the destination is unchanged and the original location is free. Pending moves are reconciled on restart.

This is a prototype, not a signed desktop installer. Automatic watching, OCR, PDF text reading, duplicate cleanup, desktop tray, licensing and packaged one-click installers are not yet included. Use disposable test files while hardening the file engine. A GitHub Actions workflow builds the Rust engine on Windows, macOS, and Linux; those artifacts are not full desktop installers and require the Next.js frontend and Node runtime.

## Tests

`cargo test --workspace --locked` runs engine unit tests. After `cargo build`, run `python3 tests/integration.py target/debug/dropsort-engine` (on Windows use `python` and append `.exe`). This exercises a temporary workspace and checks editing, duplicate detection, validation, changed-file refresh, apply, and undo. The integration test uses a mock Ollama-compatible HTTP server to check AI validation and that analysis has no file-operation side effects; it does not measure model quality or require a model download. The CI workflow runs these checks for the Rust engine on Windows, macOS and Linux; workflow results depend on GitHub Actions completing.
