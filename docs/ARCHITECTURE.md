# Architecture

ArkhPad is a native Rust application using eframe/egui for its immediate-mode GUI and rfd for file dialogs. It is not a web application or an IDE.

| Module | Responsibility |
| --- | --- |
| `src/main.rs` | Startup, display preparation, single-instance launch and native window configuration. |
| `src/app.rs` | Application state, actions, modal coordination, file results and tabs. |
| `src/editor/` | Documents, independent tab identities, search and document statistics. |
| `src/services/` | File I/O, asynchronous loading, preferences, IPC and Linux display/cursor compatibility. |
| `src/syntax/` | Language detection, lexical analysis, palette and asynchronous cache. |
| `src/themes/` | Four official theme palettes (Arkh and Charm). |
| `src/ui/` | Menus, tabs, editing commands, text editor, row index, search painting, status bar and dialogs. |
| `assets/` | Official application icon in SVG, PNG, ICO and RGBA forms. |

## Data flow

```mermaid
flowchart TD
    A[Native window and input] --> B[Application state]
    B --> C[Tabs and documents]
    B --> D[File loading service]
    D --> C
    C --> E[Search and syntax workers]
    E --> F[Editor layout and visible search painting]
    C --> F
    C --> G[Cached statistics and dirty state]
    G --> H[Status bar and tab indicators]
    F --> I[egui rendering]
```

Workers operate on snapshots; stale search/syntax results are rejected. File reading is queued and applied by the GUI thread, preserving existing edits. Each document has separate text, editor identity and caches. The saved snapshot is used for exact dirty-state comparison. No session restoration is currently provided.

The egui TextEdit still performs full-document layout. Sparse row checkpoints and character checkpoints reduce repeated queries without virtualizing editing. Changes invalidate relevant caches. Large-file syntax fallback does not limit search results. See [performance review](performance-review.md) for measurement scope.

Preferences are local (`arkhpad/preferences.conf` under the platform configuration directory). Single-instance communication uses local files and an OS lock, not a network port. The code contains platform-specific paths and lock implementations; macOS has not been qualified. File reads are UTF-8 and writes are direct; do not assume crash recovery or atomic saving.
