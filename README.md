# Redboard

Redboard is an offline desktop whiteboard written in Rust for Windows and Linux. Open it and start drawing with a white pen on a dark grey grid. Each tab has its own canvas, layers, brush presets and undo history.

![Sketching a hiking route with colored pens and the circle tool on Redboard’s dotted canvas](docs/sketch.gif)

| [Live handwriting](#handwriting) | [Duck mode](#duck-mode) |
| :---: | :---: |
| ![Handwritten block letters spelling HELLO turn into editable text after a short pause](docs/handwriting.gif) | ![The pointer wakes a sleeping duck. It gives chase, runs off, then returns to drag a star away.](docs/duck.gif) |

[View a still image of the default board](docs/redboard.png).

## Run a built copy

Choose your platform under **Assets** on the [latest GitHub release](https://github.com/kggold4/redboard/releases/latest).

| Platform | Download | How to run |
| --- | --- | --- |
| Windows x86-64 | `Redboard-<version>-windows-x86_64.zip` | Extract the ZIP and open `redboard.exe`. The executable includes the Redboard icon and version information. |
| Linux x86-64 | `Redboard-<version>-linux-x86_64.tar.gz` | Extract the archive, open the extracted folder and run `./redboard` from an X11 or Wayland session. |

On Linux, run `./install.sh` in the extracted folder to add Redboard with its icon to the applications menu. Run as your regular user. It installs or replaces `~/.local/bin/redboard`, `applications/redboard.desktop` and `icons/hicolor/256x256/apps/redboard.png`. The last two paths are relative to `$XDG_DATA_HOME`, which defaults to `~/.local/share`. Remove those three files to uninstall. The desktop launcher supplies the menu icon. A file manager may show a generic icon for a standalone Linux executable.

You can pass one or more board paths at launch, for example `./redboard sketch.redboard notes.redboard`.

The application bundles its fonts and handwriting model. No account, Python installation, model download or network connection is needed to draw or recognize ink.

## Draw your first board

1. Pick a swatch at the bottom and drag on the canvas. Right-click a swatch to customize the preset. **Clean** draws a continuous stroke, **Dashed** draws separated strokes and **Marker** triples the width and halves the opacity.
2. Open the grid icon at the upper right to change the background or switch between plain, lines and dots. Choose a contrasting pen when switching to a light background.
3. Press **T**, click a position and type in the selection panel. Choose Sans or Mono, size, text color and opacity. Press **Esc** to finish.
4. Use the shapes menu or arrow tool, then drag from start to end. Press **V** and click the object to change it. Arrows have separate **Start head** and **End head** switches. Drag the object itself to move it.
5. Open **Layers** to add, name, hide, lock or reorder layers. The top row is the front layer. Select an object and use its Layer dropdown to transfer it to another editable layer.
6. Click **Redboard** in the top left for file actions and recent boards. Use **Save** to keep editing later or **Export** to share the visible result.

**Images** can be added with the image button or by dropping a PNG or JPEG onto the board. Select a picture to resize it proportionally or adjust its opacity. Pictures are embedded in the saved board. The decoder limits dimensions to 8,192 pixels per axis and requests a 128 MiB allocation limit.

**Eraser** removes entire objects touched by its circular cursor across visible, unlocked layers. Use the bottom settings to adjust its diameter. One drag is one undo step.

## Duck mode

Click the duck icon, select **Release the duck** and adjust **Activity**. The slider starts at 0%, which keeps the original pace. Slide right for more frequent attacks, shorter naps and more pranks.

| Activity | Time off screen | Chase length | Drawings dragged or erased in a row |
| --- | --- | --- | --- |
| 0% | 1–150 seconds | 2.5–4.5 seconds | Up to 1 |
| 50% | 1–90 seconds | 6.25–11.25 seconds | Up to 2 |
| 100% | 1–30 seconds | Until you click the duck or leave the canvas | Up to 3 |

- **Fight back.** Click the duck during a chase to send it running off the nearest side. If you simply dodge it, it may come back for a rematch.
- **Wake it up.** Hover over a sleeping duck. It stamps its feet, yells “HEY!” and either bolts or charges. Click it while it’s protesting to guarantee a chase.
- **Catch a thief.** With **Move and erase drawings** enabled, the duck can bump an object during a chase or set off to drag or erase drawings. Hover over the duck while it says “Mine!” to rescue a drawing. **Ctrl+Z** undoes one completed prank at a time.

Lock important layers or turn off **Move and erase drawings** to keep your work safe at any activity level. Switching tabs turns the duck off. The slider keeps its setting until you quit Redboard.

## Handwriting

- **Live conversion** — Click the sparkling A tool. Choose Mixed, Letters or Digits. Print characters separately, then pause for about 1.15 seconds. The new strokes become editable text. Undo restores the ink.
- **Existing drawings** — Choose **Redboard → Read all ink** or use the handwriting panel. Review each proposed line before clicking **Convert to text**. Edit wrong guesses or clear a line to preserve its strokes. Changing the alphabet recalculates suggestions.
- **Scope** — Recognition reads freehand strokes on visible, unlocked layers. It skips image pixels, geometric shapes and existing text. Lock layers containing sketches before running a scan. A sketch drawn with the pen can be mistaken for a letter.
- **Best results** — Leave a small gap between characters, a larger gap between words and clear space between rows. The recognizer outputs A–Z and 0–9. Joined cursive, punctuation, case and similar shapes such as O/0 or I/1 remain limitations. See [model and evaluation notes](docs/handwriting.md).

## Shortcuts

| Action | Input |
| --- | --- |
| Select and move, pan tool | V, H |
| Pan temporarily | Hold Space and left-drag, or middle-drag |
| Zoom at pointer, fit visible content, reset zoom | Wheel, F, click the zoom percentage |
| Pen, eraser, text, attach picture | P, E, T, I |
| Rectangle, circle, arrow | R, C, A |
| Handwriting, grid settings, layers | W, G, L |
| Select presets 1 through 10 | 1 through 9, then 0 for preset 10 |
| Delete selection, dismiss panel | Delete or Backspace, Esc |
| Undo, redo | Ctrl+Z, Ctrl+Y or Ctrl+Shift+Z |
| New, open, switch, close tab | Ctrl+N, Ctrl+O, Ctrl+Tab, Ctrl+W |
| Save, Save as, export | Ctrl+S, Ctrl+Shift+S, Ctrl+E |

The triangle is in the shapes menu. Hover over icons for tooltips. Text fields handle their own editing keys while focused.

## Files and export

A dot on a tab means there are unsaved changes. Redboard prompts before closing a modified board. Save explicitly during long sessions. Recent paths are stored in the user configuration directory in `recent.json`. The list holds up to ten entries.

The editable `.redboard` format is versioned JSON with layer order, elements, embedded image bytes, background, grid and all ten presets. View position, undo history and the duck are session state. Opening fits the visible drawing. Changes are written to a temporary file in the destination directory and renamed into place.

Exports contain all visible content, including off-screen and locked elements, plus the background and grid. The bounds include 48 board units of padding and the longest edge is capped at 6,144 pixels. An empty board exports at 1280 × 720. PNG is lossless, JPEG uses quality 95, and PDF embeds a JPEG on a single page. Keep the board file for editable text, layers and strokes.

## Build from source

Use a current stable [Rust toolchain](https://rustup.rs/) with Cargo. Run these commands from the repository root. The first build downloads dependencies pinned by `Cargo.lock`.

The window title and **Redboard** menu show the version embedded from [VERSION](VERSION) at compile time. The executable runs without the file. Publishing advances the patch version automatically. For a manual version change such as `0.2.0-rc.1`, update both `VERSION` and the root package version in `Cargo.toml`, run `cargo check` to refresh `Cargo.lock`, then commit all three files.

### Create a versioned release

Double-click **[Build Release.cmd](Build%20Release.cmd)** on Windows or run `./build-release.sh` on Linux. Both launchers call `cargo release`, the project's command for compiling and packaging the two x86-64 targets. You can also run that command directly at the repository root with the tools on your PATH. For unattended Windows builds, use `"Build Release.cmd" --no-pause` from Command Prompt.

With `0.1.0` in `VERSION`, the result is

```text
releases/0.1.0/
  redboard.exe
  redboard
  VERSION
  Redboard-0.1.0-windows-x86_64.zip
  Redboard-0.1.0-linux-x86_64.tar.gz
```

Both archives include `VERSION`. **Rebuilding the same version replaces its entire folder**, so save boards elsewhere. The previous folder stays in place until both builds and archives succeed. Other versions are preserved. Ordinary builds stay local and leave the version unchanged.

For a fresh checkout, install the native prerequisites below and the following cross-compilation tools once.

- **Windows host** — Install [Zig](https://ziglang.org/download/) on PATH, then run `rustup target add x86_64-unknown-linux-gnu` and `cargo install --locked cargo-zigbuild`. The tested versions are Zig 0.13.0 and cargo-zigbuild 0.25.0. The Windows launcher also recognizes the optional project-local Rust, MinGW and Zig installations under `.tools/`.
- **Linux host** — Install MinGW-w64 (on Debian or Ubuntu, `sudo apt install gcc-mingw-w64-x86-64`) and run `rustup target add x86_64-pc-windows-gnu`. The Linux executable uses the host's native GNU linker.

For a single native build during development, `cargo build --release --locked` writes only to Cargo's `target/` directory. Use the release launcher to produce the versioned folder and both downloads.

### Publish a GitHub release

1. Install [GitHub CLI](https://cli.github.com/) and run `gh auth login` for `github.com` with a repository account that can publish releases. The Windows launcher also recognizes a local CLI at `.tools\gh\bin\gh.exe`. For that installation, sign in once with `.\.tools\gh\bin\gh.exe auth login`. Git must also be able to push to `origin`.
2. Review `git remote -v`, the current branch and `VERSION`. Commit the changes you want to release. Run the checks below and make sure `git status` is clean.
3. Double-click **[Publish Release.cmd](Publish%20Release.cmd)** on Windows and confirm, or run `./build-release.sh --publish` on Linux. With the tools on PATH, `cargo release --publish` runs the same operation directly without a prompt.

The publisher builds both platforms locally, pushes the current branch to its matching branch on `origin` and uses [GitHub CLI](https://cli.github.com/manual/gh_release_create) to release that exact commit as `v<version>`. Only the Windows ZIP and Linux tarball are uploaded. GitHub supplies its own source archives. Prerelease versions are marked as such.

The publisher checks the tag commit, published state and both [asset SHA-256 digests](https://docs.github.com/en/rest/releases/assets). Once they match, it increments the patch number, commits only `VERSION`, `Cargo.toml` and `Cargo.lock`, then pushes the new commit. For example, the commit tagged `v0.1.0` contains `0.1.0` in `VERSION`. The branch then moves to `0.1.1` and stays untagged until the next release. The board file format is independent of this version.

Existing tags are never overwritten. If a publish is interrupted, check the Releases page for a draft or a published release and inspect `git status` and `git log -1` before retrying. If the release already exists, verify its downloads and finish any missing version commit or push separately.

### Windows

Install Rust for x64 MSVC and the **Desktop development with C++** workload from Visual Studio Build Tools, including a Windows SDK. The GNU Rust target also works with MinGW-w64 GCC and binutils on PATH. The icon build uses `windres` and the GCC preprocessor on GNU, or the Windows SDK resource compiler on MSVC.

```powershell
cargo run --locked
cargo build --release --locked
.\target\release\redboard.exe
```

### Linux

Use a desktop with OpenGL and Wayland or X11. The file picker uses XDG Desktop Portal with a backend for the desktop environment. On Debian or Ubuntu, a typical setup is

```sh
sudo apt install build-essential pkg-config libgl1-mesa-dev libegl1-mesa-dev \
  libx11-dev libxi-dev libxcursor-dev libxrandr-dev libxinerama-dev \
  libxkbcommon-dev libwayland-dev xdg-desktop-portal xdg-desktop-portal-gtk
cargo run --locked
cargo build --release --locked
./target/release/redboard
```

### Developer checks

```sh
rustup component add rustfmt clippy
cargo fmt --all --check
cargo clippy --workspace --locked --all-targets -- -D warnings
cargo test --workspace --locked
cargo run --locked -- path/to/existing.redboard
```

The tests run without a display. To retain a sample board and its three exports, set REDBOARD_TEST_OUTPUT to a scratch directory before running the tests. The test replaces files named fixture.redboard, fixture.png, fixture.jpg and fixture.pdf there. They drive egui pointer and text events, check geometry and history, round-trip a board with an embedded image, exercise recognition and inspect the exported image and PDF bytes. On a Windows development machine, `rustup target add x86_64-unknown-linux-gnu` followed by `cargo check --locked --target x86_64-unknown-linux-gnu` checks Linux code without a Linux linker.

See [AGENTS.md](AGENTS.md) for the source map and contribution guidance, and [REQUIREMENTS.md](REQUIREMENTS.md) for the feature checklist and verification gaps.
