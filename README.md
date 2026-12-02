<div align="center">
  <img src="assets/icon.png" alt="ArkhPad logo" width="104" />
  <h1>ArkhPad</h1>
  <p><strong>A lightweight desktop text editor, built with Rust.</strong></p>
  <p>Focused on everyday editing. Designed by <a href="https://arkhtech.com.br/">Arkh-Tech</a>.</p>
  <p>
    <img alt="Rust edition 2024" src="https://img.shields.io/badge/Rust-edition%202024-181818?logo=rust&amp;logoColor=white" />
    <img alt="egui 0.37.0" src="https://img.shields.io/badge/egui-0.37.0-15803D" />
    <img alt="Development preview" src="https://img.shields.io/badge/status-development%20preview-64748b" />
    <a href="LICENSE"><img alt="License: Apache 2.0" src="https://img.shields.io/badge/license-Apache%202.0-15803D" /></a>
  </p>
  <p><strong>English</strong> · <a href="README.pt-BR.md">Português (Brasil)</a></p>
</div>

<div align="center">
  <img src="docs/screenshots/arkh-dark.png" alt="ArkhPad — Arkh Dark, Rust syntax highlighting and multiple tabs" width="912" />
  <p><sub>Arkh Dark · Actual application screenshot</sub></p>
</div>

## About

ArkhPad is a native desktop editor for notes, configuration files, logs and source code. It aims to keep everyday text editing simple, with independent tabs, a compact interface and useful editing tools rather than IDE-level features.

The current application interface is in Brazilian Portuguese. ArkhPad is in active development; the first official downloadable release is planned for Linux, Windows and macOS together.

## Features

| Editing | Interface and workflow |
| --- | --- |
| UTF-8 text editing, undo and redo | Independent document tabs |
| Find, replace and go to line | Four themes: Arkh Dark/Light and Charm Dark/Light |
| Case-sensitive or case-insensitive search | Adjustable zoom, word wrap and line numbers |
| Lexical syntax highlighting with automatic or manual language selection | Persistent preferences and document statistics |
| Unsaved-change protection | File arguments, drag and drop where supported, single-instance forwarding |

Highlighting covers Rust, PHP, JavaScript, TypeScript, HTML, CSS, JSON, Python, C/C++, C#, Java, Go, Lua, SQL, shell scripts, Markdown and other common configuration and text formats. It is lexical highlighting, not a language server or syntax validator.

## Themes

ArkhPad includes four built-in themes. Arkh Dark is the default; switch themes from the View menu or the status bar. These are real screenshots of the current Brazilian Portuguese interface.

| Arkh Light | Charm Light | Charm Dark |
| :---: | :---: | :---: |
| [![Arkh Light](docs/screenshots/arkh-light.png)](docs/screenshots/arkh-light.png) | [![Charm Light](docs/screenshots/charm-light.png)](docs/screenshots/charm-light.png) | [![Charm Dark](docs/screenshots/charm-dark.png)](docs/screenshots/charm-dark.png) |

Click any image to view it at full size.

## Platform status

| Platform | Status |
| --- | --- |
| Linux | Development and automated validation on Arch Linux; desktop registration available. |
| Windows | Platform-specific code and build instructions available; full platform and installer validation pending. |
| macOS | Not yet qualified; build, native integration and packaging are planned. |

No official installers or prebuilt release downloads are available from this development snapshot.

## Build from source

Use Rust **1.99.1**, the recorded development toolchain, with Cargo, rustfmt and Clippy. The project uses Rust edition 2024 and locks its dependency resolution. See [build instructions](docs/BUILD.md) for system requirements.

From a local checkout:

```sh
cargo build --locked --release
cargo run --locked
```

To open files from the command line:

```sh
cargo run --locked -- notes.txt config.toml
```

On Linux, optional per-user desktop registration:

```sh
bash scripts/register-desktop.sh
```

This installs a locally compiled executable and desktop entry; it is not an official release package. See the build guide before changing default file associations.

## Performance and limitations

File loading, syntax analysis and automatic search in larger documents use background workers. Cached document statistics and sparse visual-row indexes reduce repeated work. Syntax highlighting falls back to plain text beyond its size or span limits; search remains complete.

The editor still lays out the entire document. Very large files can cause pauses and increased memory use. Reading currently requires UTF-8; atomic saving, crash recovery and session restoration are not yet implemented. See the [performance review](docs/performance-review.md) for reproducible diagnostics and known limits.

## Development

```sh
cargo fmt --all -- --check
cargo check --locked --all-targets
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

For the optional performance suite on Linux:

```sh
bash scripts/performance-review.sh --diagnostics
```

| Documentation | Purpose |
| --- | --- |
| [Build guide](docs/BUILD.md) | Platform requirements and local installation |
| [Architecture](docs/ARCHITECTURE.md) | Modules, data flow and design constraints |
| [Development guide](docs/DEVELOPMENT.md) | Workflow and validation |
| [Roadmap](ROADMAP.md) | Planned features and distribution |
| [Changelog](CHANGELOG.md) | Unreleased development changes |
| [Contributing](CONTRIBUTING.md) | Contribution process and current restrictions |
| [Security](SECURITY.md) | Responsible reporting |
| [Third-party review](THIRD_PARTY_LICENSES.md) | Dependency and asset licensing checklist |

## License

Copyright 2026 Arkh-Tech.

ArkhPad is licensed under the [Apache License, Version 2.0](LICENSE) (`Apache-2.0`). See [NOTICE](NOTICE) for attribution. Third-party components retain their respective licenses; see the [third-party review](THIRD_PARTY_LICENSES.md). The license does not grant trademark rights beyond the exceptions in section 6.

<div align="center">
  <sub>Powered by <a href="https://arkhtech.com.br/">Arkh-Tech</a></sub>
</div>
