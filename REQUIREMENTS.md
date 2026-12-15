# Redboard requirements and implementation status

The numbered IDs match the original request. **Yes** means the behavior is implemented. **Limited** marks a working feature with narrower coverage. The final column describes automated evidence, inspection or a manual check still needed. File names in the implementation column refer to [src](src/).

## Platform and project files

| ID | Subrequirement | Implemented | Implementation details | Verification or remaining work |
| --- | --- | --- | --- | --- |
| P.1 | Rust desktop application | Yes | Cargo binary with eframe, egui and OpenGL. Native file dialogs use rfd. All runtime inference and export code is Rust. | Release builds, formatting and Clippy passed. |
| P.2 | Windows support | Yes | Native x86-64 Windows executable. MSVC with Windows SDK or GNU with MinGW GCC and binutils. | GNU release built, extracted, launched and checked for responsiveness on Windows. MSVC build still needs a separate check. |
| P.3 | Linux support | Yes | X11 and Wayland features enabled. XDG Desktop Portal supplies file dialogs. Linux x86-64 GNU release cross-linked with Zig. | Linux target check and release link passed. ELF inspected. Live X11, Wayland and portal dialogs still need a Linux desktop. |
| P.4 | Track subrequirements and implementation details | Yes | This file maps each requested behavior to code and checks. | Keep IDs stable on subsequent updates. |
| P.5 | Shared model instructions | Yes | [AGENTS.md](AGENTS.md) covers source layout, compatibility, history, data and checks. | Repository root. |
| P.6 | User and developer instructions | Yes | [README.md](README.md) covers running, compiling, shortcuts, storage and platform dependencies. | Includes three animated demos, a still Windows UI capture and links to model notes. |
| P.7 | Display the compiled app version | Yes | `main.rs` embeds [VERSION](VERSION) at compile time. The window title and Redboard menu show the same number, independent of the board format. | The UI test checks the menu against the version file. |
| P.8 | Versioned releases | Yes | `cargo release` runs the Rust helper in `tools/release`. It reads the root VERSION, builds Windows and Linux x86-64 binaries and creates `releases/<version>/` with both executables, VERSION and two archives. | Built from Windows. Verified PE and ELF formats, archive contents and Linux execute permissions. |
| P.9 | Replace an existing version | Yes | Build and package in a temporary directory, then swap only the matching version folder. Restore the previous directory if the swap fails. | Rebuilt 0.1.0 twice. Tests cover replacement, isolation of older versions and missing build outputs. |
| P.10 | Clickable release script | Yes | Double-click `Build Release.cmd` on Windows. Linux has `./build-release.sh`. Both use the same Cargo alias. | Windows launcher exercised from the project root and a different directory. Linux launcher syntax checked, native Linux run pending. |
| P.11 | Keep development files in Git | Yes | Ignore build products, releases, local tools, raw datasets, editor settings and boards. Track Cargo.lock, scripts, docs, source and required embedded model weights. | Check the Git file list and ignore rules before pushing. |
| P.12 | Separate GitHub downloads | Yes | A versioned Windows x86-64 ZIP and Linux x86-64 tar.gz each contain the matching executable and VERSION. Linux also includes the icon and optional installer. | Rebuild test checks both archives. Verified both binaries match the packaged bytes. |
| P.13 | Publish locally built executables | Yes | `Publish Release.cmd` prompts before running `cargo release --publish`. The Rust helper checks a clean branch, GitHub origin, permissions and unused tag, pushes the branch and uses GitHub CLI to publish the two archives at the source commit. | Published [v0.1.0](https://github.com/kggold4/redboard/releases/tag/v0.1.0) and verified both downloads against local checksums. |
| P.14 | Advance the next patch version | Yes | Verify published state, both SHA-256 digests and the tag commit before changing VERSION and the Redboard versions in Cargo.toml and Cargo.lock. Commit and push only those three files. | Tests cover the 0.1.0 to 0.1.1 change, mismatches, missing files, drafts and unchanged dependency versions. |
| P.15 | Windows executable icon | Yes | `src/brand.rs` renders the shared mark. `build.rs` embeds seven Windows icon sizes and file version metadata in the executable. | Inspected resources from 16 to 256 pixels and the shell-extracted icon. Confirmed the packaged file version. |
| P.16 | Linux application icon | Yes | Window icon and app ID match a per-user desktop launcher. The installer copies the binary, 256 px PNG and desktop entry. Standalone ELF icons depend on the file manager. | Tested the packaged installer in Git Bash with a temporary home. Verified PNG matches the Windows resource. Native menu display still needs a Linux desktop. |
| P.17 | Match each release tag to its version | Yes | Tag the source commit as `v<version>`. Keep the plain semantic version in VERSION and the Cargo app package. Leave the development version untagged until publication. | Verified that `v0.1.0:VERSION` contains `0.1.0` and the following commit advances to `0.1.1`. |
| P.18 | Show everyday use, handwriting and the duck in the README | Yes | [Sketch](docs/sketch.gif), [handwriting](docs/handwriting.gif) and [duck](docs/duck.gif) are looping captures of the Windows app renderer with scripted pointer input. | Decoded all frames. The local model read HELLO. The duck clip uses a one-second absence. |

## Drawing and board settings

| ID | Subrequirement | Implemented | Implementation details | Verification or remaining work |
| --- | --- | --- | --- | --- |
| 1.1 | Ten brush presets | Yes | `board.rs` stores a fixed array of ten independent Brush values per board. New elements copy the current value. | Defaults test checks count and independence. |
| 1.2 | Select a preset | Yes | `toolbar.rs` draws swatches with a ring and check mark. Click or use 1–9 and 0. | UI test selects the red preset and draws all four shapes. |
| 2.1 | Change background style | Yes | `panels.rs` Board & grid offers plain, lines and dots. Both renderers use `export::grid`. | Check each style on light and dark backgrounds. |
| 2.2 | White, grey, dark grey and black | Yes | `board::PAPERS` supplies four swatches. Custom RGB uses the background picker. | Default inspected. Check other swatches manually. |
| 2.3 | Toggle grid | Yes | Choose Plain to hide the grid. Lines and Dots re-enable it. Contrast follows the paper brightness. | Shared canvas and export code. |
| 2.4 | Change grid spacing | Yes | Set 8–128 board units. The grid follows world coordinates and skips subdivisions below 12 screen pixels. | Check alignment while panning and zooming. |
| 3.1 | Default clean white brush | Yes | Preset 1 starts at white, 4 units, full opacity and Clean. Pen is selected on launch. | Defaults test and Windows capture. |
| 3.2 | Default dark grey board | Yes | `Board::default` uses RGB 39, 41, 46. | Defaults test and Windows capture. |
| 3.3 | Default thin white grid | Yes | One-unit translucent white lines, spacing 32 at 100% zoom. | Windows capture inspected after contrast adjustment. |
| 4.1 | Erase objects | Yes | `canvas.rs` samples the eraser path. `Board::erase` removes entire touched elements on visible, unlocked layers. | UI draw, erase, undo and layer protection tests. |
| 4.2 | Size the eraser | Yes | Bottom settings adjust diameter from 4 to 180 board units. Cursor follows zoom. | Check the smallest and largest circles manually. |
| 5.1 | Add and edit text boxes | Yes | T places a multiline text element. The selection panel focuses the text field and selects the placeholder. V reopens it for edits. | UI input test types into a new text object. |
| 5.2 | Choose a font | Yes | `Face` provides bundled Ubuntu Light and Hack through Sans and Mono. Size is editable from 8 to 160. | Export test includes multiline Mono. Check font switching visually. |
| 5.3 | Change text color | Yes | Text inherits the preset color, with independent RGB and opacity controls in the selection panel. | Check recoloring and reopening a saved board. |
| 9.1 | Customize preset color | Yes | Right-click a swatch or open Tool settings. RGB changes affect future strokes. | Round-trip test covers custom brush settings. |
| 9.2 | Customize preset style | Yes | Clean, Dashed and Marker use shared geometry and opacity rules. Restore preset resets one slot. | Style independence and persisted dashed preset tested. |
| 19.1 | Change pen width | Yes | Brush slider covers 1–64 units. Selected ink and shapes have separate controls. | Inspect fine and broad lines at multiple zoom levels. |
| 19.2 | Change opacity | Yes | Opacity slider covers 1–100% with byte storage. Marker halves the effective alpha. | Marker alpha test. Compare overlapping strokes visually. |

## Files, exports and tabs

| ID | Subrequirement | Implemented | Implementation details | Verification or remaining work |
| --- | --- | --- | --- | --- |
| 6.1 | Save editable boards | Yes | `storage.rs` encodes version 1 JSON with embedded pictures and writes a sibling temporary file before replacement. Ctrl+S and Save as are supported. | Automated first write, overwrite and round trip. Native dialog interaction remains manual. |
| 6.2 | Load boards | Yes | Open, drop or pass file paths. Validate version, coordinates, settings and images before replacing the initial blank board or adding a tab. Fit visible content. | Round trip, invalid JSON, invalid grid and unsupported version tests. |
| 7.1 | Export JPG | Yes | `export.rs` rasterizes visible content with tiny-skia and encodes RGB JPEG at quality 95. | Test decodes exported JPEG and checks pixels. |
| 7.2 | Export PNG | Yes | Same composition, lossless PNG. Both formats include paper, grid and a 48-unit margin. Longest side is capped at 6,144 pixels. | PNG decode, extent and pixel checks. |
| 7.3 | Export PDF | Yes | A one-page PDF 1.4 contains a JPEG of the board. Text and shapes are rasterized. | Test validates object offsets. A separate strict PDF reader verified the page and JPEG stream. Check print sizing manually. |
| 18.1 | Multiple open files | Yes | `main.rs` keeps one Document per tab with its own path, view, presets, active layer and history. | UI tab test verifies edits leave the other board clean. |
| 18.2 | Top tab navigation | Yes | `toolbar.rs` displays active and dirty states, previous and next overflow controls and Ctrl+Tab cycling. | Minimum-window test opens nine tabs. |
| 18.3 | New, open, close | Yes | Plus creates a blank tab. Ctrl+O opens files. Tab close, Ctrl+W and window close prompt for unsaved changes. | UI test opens a tab and triggers the dirty prompt. Check native Save and Cancel flows. |
| 18.4 | Recent files list | Yes | `storage::remember` deduplicates up to ten paths in user config. The Redboard menu reopens a path or activates its existing tab. | Check across launches on each OS. A missing file reports an error. |

## Recognition and duck mode

| ID | Subrequirement | Implemented | Implementation details | Verification or remaining work |
| --- | --- | --- | --- | --- |
| 8.1 | Activate live handwriting | Yes | Sparkling A or W starts timed ink capture. Pause 1.15 seconds to convert the latest strokes on the active layer. | UI timeout test converts a handwritten digit. |
| 8.2 | Recognize letters and digits | Limited | `recognition.rs` runs a local 196–192–36 network trained on MNIST digits and EMNIST Letters. Mixed, Letters and Digits output modes. | [Evaluation](docs/handwriting.md) covers isolated samples. Supports printed A–Z and 0–9. Cursive, punctuation and case preservation are outside the current classifier. |
| 8.3 | Convert strokes to editable text | Yes | Group rows by vertical overlap and characters by horizontal overlap, then replace ink with text near the original location. | Tests cover multi-stroke HI, isolated 1 and multiple rows. Segmentation can merge touching letters. |
| 10.1 | Enable a roaming duck | Yes | The duck starts with a three-second wander. `duck.rs` varies its activity and timing. Switching tabs disables it. | UI tests exercise activation and restart. |
| 10.2 | Occasionally chase the pointer | Yes | Chases last 2.5–4.5 seconds. The duck lunges, quacks visually and recoils, then always takes a break. Leaving the canvas ends the chase early. | Pointer input tests verify steering and the mandatory break. |
| 10.3 | Move elements interactively | Yes | Each chase can nudge at most one editable object. Turn off Move and erase drawings to prevent edits. | Tests cover harmless mode, nudge limit and undo. |
| 10.4 | Independently seek and erase a drawing | Yes | A separate trip targets one visible, editable item on screen. The duck ignores the pointer, erases on arrival and takes a break. A changed target or disabled editing cancels the trip. | Tests cover steering away from the pointer, off-screen and protected objects, cancellation and undo. |
| 10.5 | Rest between activities | Yes | During a 5–9 second nap the duck closes its eyes and displays Zzz. It ignores the pointer and leaves drawings alone. | Timed input test checks that the duck and board stay put. |
| 10.6 | Run out of view | Yes | When leaving, the duck runs to the nearer left or right edge. The entire sprite crosses the canvas boundary before the timer starts. | Frame-by-frame tests check both directions, partial visibility and continuous motion. |
| 10.7 | Wait and run back in | Yes | Wait a random 1–150 seconds inclusive, then run back in from the same side using the current window size. Travel and absence leave drawings untouched. | Timed input test checks the delay, window resize, return path and intact drawings. |
| 11.1 | Scan existing drawings with one button | Limited | **Read all ink** appears in the file menu and handwriting panel. It reads all freehand strokes on visible, unlocked layers, including off-screen strokes. Shapes, images and typed text are excluded. | Layer review test verifies locked and hidden content stays intact. Scanning image pixels would require a separate segmentation pipeline. |
| 11.2 | Review and parse the full board | Yes | `panels.rs` shows proposed lines for correction. Empty entries preserve their ink. Convert updates source layers in one history step. | Test covers revisions, omitted rows, remaining shapes and undo. |

## Editing and navigation

| ID | Subrequirement | Implemented | Implementation details | Verification or remaining work |
| --- | --- | --- | --- | --- |
| 12.1 | Undo with Ctrl+Z | Yes | `Document::record` stores up to 100 board snapshots sharing unchanged elements. Drag gestures record once. | Keyboard, history, erasing, recognition and duck tests. |
| 12.2 | Redo with Ctrl+Y | Yes | Redo restores the next state. New edits clear the redo branch. Ctrl+Shift+Z is also available. | Keyboard, saved-state and branching tests. |
| 13.1 | Mouse selection tool | Yes | V or pointer icon selects the topmost hit on an editable layer. A coral outline identifies the selected item. | UI selection and layer-order tests. |
| 13.2 | Move elements | Yes | Drag with Select. World-space deltas update ink points, both shape endpoints, text or picture origin. | UI move and undo test. |
| 13.3 | Edit selected elements | Yes | Context panel edits one object at a time. Includes color, style, size, opacity, content, layer assignment or deletion as applicable. | Text input and geometry tests. Multi-selection is outside this version. |
| 14.1 | Attach images | Yes | Import PNG and JPEG by picker or drop. Embed original bytes as base64 and cache a texture while referenced. | Round-trip test deletes the source image before reopening. |
| 14.2 | Position and edit pictures | Yes | Drag to move, use the proportional width slider and opacity control. Export uses the embedded content. | Rendered pixel checked. Check resizing via the slider. |
| 15.1 | Rectangle | Yes | Four corners from a drag diagonal, closed outline. | UI shapes test. |
| 15.2 | Triangle | Yes | The drag bounds define a centered apex and two lower corners. | UI shapes test. |
| 15.3 | Circle | Yes | Drag is constrained to a square. The path samples a full circle. | UI shapes test. |
| 15.4 | Arrow | Yes | Drag creates a directed segment with a head at its end. Head size depends on width and line length. | UI shapes and geometry tests. |
| 15.5 | Edit start head | Yes | Select arrow and toggle Start head. Stored independently of End head. | Geometry test covers all four combinations. |
| 15.6 | Edit end head | Yes | Select arrow and toggle End head. Disabling both produces a plain line. | Geometry test covers all four combinations. |
| 16.1 | Organize objects into layers | Yes | `board::Layer` stores ordered objects, visibility, lock and name. Layers can be created, renamed, raised, lowered and removed while retaining one layer. | Layer order and protection tests. |
| 16.2 | Assign elements to layers | Yes | New content uses the active layer. Selection panel moves an existing item to another unlocked, visible layer. | Check transfer, undo and reopening manually. |
| 17.1 | Endless board | Yes | A world-coordinate camera pans without page boundaries. Wheel zoom is anchored at the pointer. Fit frames visible content. Precision is finite and stored coordinates are validated within ±100 million units. | Camera round-trip and anchor test. |
| 17.2 | Space-drag | Yes | Holding Space outside text entry temporarily routes primary drags to pan. H selects the hand tool. | Keyboard test confirms panning and drawing after release. |
| 17.3 | Middle-button drag | Yes | Middle-drag moves the view regardless of active tool. Camera actions leave history unchanged. | UI test pans while eraser is active. |
| 20.1 | Visual design | Yes | Dark chrome, coral highlights, custom vector icons, floating palette and tool rail, separate upper-right settings and lower-left camera controls. | [Windows preview](docs/redboard.png) inspected at 1320 × 840. Aesthetic preferences remain subjective. |
| 20.2 | Usability and layout | Yes | Hover hints, help panel, dirty indicators, selected colors and active tools, confirmation dialogs and responsive tab overflow. | UI tests cover opening panels and minimum 820 × 610 control separation. Check OS scaling on other displays. |
