# Folder watching

DropSort's desktop app can watch one folder chosen by the user. Watching is opt-in, is off when the app starts, and runs only while the app remains open. Choosing a different folder stops the previous watch. Existing files form a baseline; use **Preview folder** to review them.

New or changed top-level regular files are detected with native filesystem notifications. Events are coalesced, and files must have an unchanged size and modification time for at least three seconds and be readable before a suggestion is created. Download fragments, hidden files, symlinks, directories, and DropSort's journal are ignored. Monitoring is non-recursive and doesn't follow links. A directory reconciliation every minute checks for missed events. The watcher stops if the folder is no longer available or is replaced by a symlink. Native notifications and timestamp-based settling are best effort; network drives and unusual filesystems may not report every event reliably.

Saved folder rules are evaluated in creation order for newly watched files; the first match sets a suggested category. The watcher only creates review suggestions. It never moves, renames, or deletes files. Watched suggestions are not automatically selected. The existing explicit approval, destination validation, collision handling, journal, and undo path remain in force. A previously dismissed or undone file is not re-suggested unless it changes; a user can always run a manual preview.

For bounded resource use, watching supports at most 50,000 eligible top-level files, coalesces up to 5,000 pending changes and limits the review queue to 200. If the review queue is full, the watcher waits and retries; reviewing or dismissing items lets it continue. Watch status and errors are visible in the desktop app. Watching is not persistent across restarts, and it is not an automatic rules engine or a tray service.

Tests: `cargo test --workspace --locked`; the cross-platform `watching` integration test uses real temporary folders. `desktop/tests/watch_ui.py` exercises the frontend against a local Vite preview with a mocked Tauri bridge.
