# Changelog

## 1.0.0

First public release.

### Fixes
- Cut and paste no longer reports false errors: the source was deleted twice after a move.
- Pasting a folder onto an existing folder now merges the two, as the conflict dialog describes. Previously "Replace" deleted the whole destination folder and "Keep both" created a copy of the whole folder.
- Replacing a file overwrites it in place, so a failed copy no longer leaves the destination deleted.
- The text preview no longer fails for files whose 16 KB cut falls inside a multi-byte UTF-8 character.

### Improvements
- The sidebar's locations and drive capacities are cached and refreshed on demand (F5 / Refresh) instead of being queried every frame.
- `Alt+Up` goes to the parent folder.
- The Windows release build no longer opens a console window.
- The About dialog shows the version from `Cargo.toml`.
- Release builds are stripped to reduce the executable size.

### Project
- Added unit tests for folder merging and preview decoding.
- Added GitHub Actions: tests on Linux, Windows build, Windows executable attached to each release, and screenshot capture.
