# FileBox

A fast, keyboard-friendly desktop file manager written in Rust with [egui](https://github.com/emilk/egui) / eframe.

![FileBox in dark theme with the details panel and text preview](docs/screenshots/main-dark.png)

<details>
<summary>Light theme</summary>

![FileBox in light theme](docs/screenshots/main-light.png)

</details>

## Download

Download the latest Windows build (`FileBox-vX.Y.Z-windows-x64.exe`) from the
[Releases page](https://github.com/1xcoding/filebox/releases/latest). Each release
also includes a `.sha256` checksum file.

## Build and run

Requires a recent stable Rust toolchain (1.85 or newer).

    cargo run --release
    cargo test

On Linux, eframe needs a few system libraries, for example on Debian/Ubuntu:

    sudo apt-get install libxkbcommon-dev libwayland-dev libx11-dev libxcursor-dev \
        libxrandr-dev libxi-dev libgl1-mesa-dev libfontconfig1-dev

To build the Windows executable on Windows, run `cargo build --release`; the
file is written to `target\release\filebox.exe`.

## Features

**Navigation**
- Folder navigation with back/forward history, parent folder, breadcrumbs and an editable address bar
- Quick access to Home, Desktop, Documents, Downloads, Pictures, Music and Videos, including OneDrive redirects
- Bookmarks for frequently used folders, persisted between runs
- Windows drive list with free and total capacity

**Files**
- Sortable table with name, type, size, modification time and location columns
- Multiple selection with Ctrl/Shift, select all and clear selection
- Create folders and files, rename, and permanently delete with confirmation
- Copy, cut and paste with recursive folder operations
- Conflict handling when pasting: keep both (rename), replace or skip, optionally for all items
- Folders are merged on paste; the conflict choice applies to each file inside them
- Open files with the associated application, open folders in Explorer or in a terminal
- Copy full paths and names to the system clipboard

**Search and details**
- Name filter, with optional recursive search through subfolders
- Hidden file toggle
- Details panel with timestamps, attributes and on-demand folder size calculation
- Text preview of the selected file (first 16 KB, UTF-8)

**Interface**
- Context menu and menu bar for all common actions
- Light and dark themes
- Drawn icons for locations, bookmarks, drives, folders and common file types
- Settings are remembered between runs
- No console window when running the Windows release build

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| F5 | Refresh |
| F2 | Rename |
| Delete | Delete selection |
| Enter | Open selection |
| Backspace, Alt+Left | Go back |
| Alt+Right | Go forward |
| Alt+Up | Parent folder |
| Ctrl+A | Select all |
| Ctrl+C | Copy |
| Ctrl+X | Cut |
| Ctrl+V | Paste |
| Ctrl+Shift+N | New folder |
| Escape | Clear selection, or leave an input field |

## Project layout

Each function lives in its own source file:

- `src/app/` - application state, UI panels, commands and dialogs
- `src/fsops/` - filesystem operations, formatting and Windows helpers
- `src/icons/` - icon definitions and drawing code
- `src/model/` - data structures and command definitions
- `src/main.rs` - module declarations and entry point
- `scripts/capture-screenshots.sh` - renders the README screenshots on a virtual display
- `.github/workflows/` - CI, Windows release build and screenshot workflows

## Data location

Settings and bookmarks are stored in the `FileBox` folder inside `%APPDATA%` on Windows, or inside `$XDG_CONFIG_HOME` / `~/.config` on other systems.

## Notes

- Deletion is permanent and asks for confirmation.
- Copy and cut use FileBox's internal clipboard. "Copy full path" and "Copy name" write text to the system clipboard.
- The screenshots were captured on Linux, so fonts may look slightly different on Windows.

## Releases

See [CHANGELOG.md](CHANGELOG.md) for what changed in each version.
