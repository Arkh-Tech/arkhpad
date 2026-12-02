# Building ArkhPad

## Toolchain

The recorded Arch Linux validation used rustc and Cargo 1.99.1. Use this toolchain for reproducibility; the minimum supported compiler has not been established. Rust edition 2024 is a language edition, not a compiler version.

Install Rust using [rustup](https://rustup.rs/) and, if needed, run:

```sh
rustup toolchain install 1.99.1 --profile minimal --component rustfmt --component clippy
cargo +1.99.1 build --locked --release
```

The application pins eframe 0.37.0 and rfd 0.18.0. egui 0.37.0 is resolved through eframe in Cargo.lock. Do not run `cargo update` to fix a build without reviewing the resolution.

## Linux

Use a desktop session with graphics drivers and working X11/XWayland or Wayland. Native build dependencies vary by distribution. Suggested starting point for Ubuntu 24.04 (also used by the proposed CI):

```sh
sudo apt-get update
sudo apt-get install build-essential pkg-config libclang-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev libssl-dev libwayland-dev libgl1-mesa-dev libgtk-3-dev
```

On Arch Linux, ensure a C toolchain (`base-devel`), pkg-config, graphics libraries and desktop runtime are installed. A clean-install package list has not yet been qualified. See [eframe 0.37.0](https://docs.rs/crate/eframe/0.37.0) and [rfd 0.18.0](https://docs.rs/crate/rfd/0.18.0) for upstream requirements.

```sh
cargo build --locked --release
./target/release/arkhpad
```

For per-user integration, `bash scripts/register-desktop.sh` builds and installs in `~/.local/bin` and registers icons and a desktop entry. `--set-defaults` explicitly changes supported text/code file associations: review the script first. Existing instances should be closed before rebuilding or measuring startup. The integration script does not create a distributable package.

For drag and drop issues in native Wayland, the existing compatibility setting can select X11/XWayland; a restart is necessary. See [historical integration notes](development-history.pt-BR.md#compatibilidade-gráfica-linux). A working graphical session is required for manual validation.

## Windows

Use the Rust MSVC toolchain and Visual Studio Build Tools with Desktop development with C++ and a Windows SDK. In PowerShell:

```powershell
cargo +1.99.1 build --locked --release
.\target\release\arkhpad.exe
```

This is a proposed build procedure, not an installer. Validate file dialogs, drag and drop, IPC, icon behavior and shortcuts on an actual Windows desktop. The release installer and executable icon integration are pending.

## macOS

No supported build or package is claimed yet. A future qualification will cover Xcode Command Line Tools, Apple Silicon and Intel build targets, native file dialogs, Command shortcuts, Finder, .app and .dmg packaging, signing and notarization as applicable. Do not infer macOS support from the upstream GUI library alone.

## Validation

Use the four commands in [DEVELOPMENT.md](DEVELOPMENT.md), then launch the application in a real desktop session. See [performance-review.md](performance-review.md) for the optional benchmark and manual test checklist. Build instructions and CI still need verification on clean runners.
