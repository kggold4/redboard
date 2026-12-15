# Redboard contributor instructions

These instructions apply to every model or coding agent working anywhere in this repository.

## Start here

- Read [README.md](README.md) for setup and [REQUIREMENTS.md](REQUIREMENTS.md) for the numbered product requirements, current behavior, gaps and checks.
- Inspect the working tree before editing. Preserve unrelated changes. Keep commits, pushes and publishing under the user's control.
- Keep the desktop app in Rust. Maintain Windows and Linux support, including X11 and Wayland. Use portable paths and native file dialogs. Preserve offline use at runtime.
- Track new or changed behavior in the matching requirement rows. Distinguish implemented functionality, tested functionality and known limitations.

## Code map and conventions

- `src/main.rs` owns the app, tab transitions, file actions and shortcuts. `toolbar.rs`, `icons.rs` and `panels.rs` draw the UI. Keep panels clear of canvas input and keep keyboard shortcuts out of text entry.
- `board.rs` owns the versioned document, geometry, camera and history. Keep canvas coordinates in world units. Use `View` transforms for screen interactions. Update selection indices when changing layer or element order.
- Keep all edits reversible. Capture the initial board and record once per gesture or logical command. Respect visibility and locking in selection, erasing, recognition and duck actions. Keep pan and zoom out of document history.
- `canvas.rs` handles pointer events and rendering. `export.rs` renders visible content independently of the viewport. Share paths, grid and font choices across both renderers. Exclude toolbars, handles and the duck from exports.
- `duck.rs` handles the duck's activity timers, motion and reversible edits. Keep naps and absences free of board edits. Check that a target still refers to the same editable element on arrival.
- `storage.rs` validates boards, embeds pictures and writes via a temporary file. For persisted changes, plan compatibility with existing version 1 files, update validation and add round-trip tests.
- `recognition.rs` reads the local `handwriting.bin` weights. Keep their layout and label order in sync. Document sources, evaluation and conversion if replacing them. Keep datasets and build caches out of Git.
- Keep Cargo.lock for this application. Avoid absolute machine-specific paths in tracked files.
- `tools/release` packages both targets with `cargo release`. Keep VERSION, the app package version and Cargo.lock in sync. Exclude `releases/`, `target/` and local toolchains from Git. `src/brand.rs` supplies the window, Windows executable and Linux launcher icons.
- Only run `cargo release --publish` with explicit authorization to publish. It pushes the branch, creates a GitHub release and tag, verifies the assets and pushes a patch version commit. Use ordinary `cargo release` for local checks.
- When the user instructs you to **deploy** Redboard, that is explicit authorization to commit the relevant changes and publish a new release. Check the branch, origin and version, refresh `tools/release/release-notes.md`, run the checks below and use `cargo release --publish`. Verify the tag, both downloads and the next patch commit on the remote. If interrupted, check GitHub before resuming so an existing release is never duplicated.

## Checks before handoff

Run the applicable checks from the repository root with stable Rust.

```sh
cargo fmt --all --check
cargo clippy --workspace --locked --all-targets -- -D warnings
cargo test --workspace --locked
cargo build --release --locked
```

When editing controls, exercise the affected paths in the native UI or the egui input harness in `src/tests.rs`. For file changes, save, reopen and export a populated board. For platform changes, check both platforms and report separately which targets compiled and which actually ran. Record any checks you could not run and their specific blockers.
