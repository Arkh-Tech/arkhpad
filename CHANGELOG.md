# Changelog

## Unreleased

Current development version in Cargo.toml: 0.1.0. This is not an official release or tag.

### Added
- Native tabbed UTF-8 editing with unsaved-change protection and editing commands.
- Four Arkh/Charm themes, zoom, line numbers, word wrap and persistent preferences.
- Lexical syntax highlighting, manual language selection, find/replace and go-to-line.
- Linux desktop registration, file arguments, drag and drop where supported and local single-instance forwarding.
- Background file loading, search preview and syntax analysis.
- Sparse row indexes, cached document statistics and dirty-state checks, specialized layout construction and five optional performance diagnostics.
- Repository documentation, development guidelines and proposed CI configuration.
- Apache-2.0 project licensing and real screenshots of the four official themes.

### Known limitations
- Full-document layout; very large files can cause UI pauses and higher memory use.
- UTF-8 input only; no automatic recovery, atomic file saving or session restoration.
- macOS is not qualified, and official multiplatform packages are pending.
- Public publication and third-party rights review are pending maintainer approval.
