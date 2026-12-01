#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
app_id=br.com.arkhtech.arkhpad
data_dir=${XDG_DATA_HOME:-"$HOME/.local/share"}
bin_dir="$HOME/.local/bin"
cargo build --release
install -Dm755 target/release/arkhpad "$bin_dir/arkhpad"
install -Dm644 assets/icon.png "$data_dir/icons/hicolor/128x128/apps/$app_id.png"
install -Dm644 assets/icon.svg "$data_dir/icons/hicolor/scalable/apps/$app_id.svg"
mkdir -p "$data_dir/applications"
cat > "$data_dir/applications/$app_id.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=ArkhPad
Comment=Editor de texto da Arkh-Tech
Exec="$bin_dir/arkhpad"
Icon=$app_id
Terminal=false
Categories=Utility;TextEditor;
StartupWMClass=$app_id
DESKTOP
if command -v update-desktop-database >/dev/null; then update-desktop-database "$data_dir/applications"; fi
printf 'ArkhPad registrado: %s\n' "$data_dir/applications/$app_id.desktop"
