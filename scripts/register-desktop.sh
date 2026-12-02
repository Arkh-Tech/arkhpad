#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
app_id=br.com.arkhtech.arkhpad
data_dir=${XDG_DATA_HOME:-"$HOME/.local/share"}
bin_dir="$HOME/.local/bin"
set_defaults=false
case "${1:-}" in
    '') ;;
    --set-defaults) set_defaults=true ;;
    --help|-h)
        printf 'Uso: bash scripts/register-desktop.sh [--set-defaults]\n'
        exit 0 ;;
    *) printf 'Argumento desconhecido: %s\n' "$1" >&2; exit 2 ;;
esac
if (( $# > 1 )); then
    printf 'Informe no máximo uma opção.\n' >&2
    exit 2
fi
if $set_defaults && ! command -v xdg-mime >/dev/null; then
    printf 'Instale xdg-utils para definir as associações padrão.\n' >&2
    exit 1
fi
# Explicit allowlist; never associate video/mp2t (ambiguous .ts extension),
# browsers, images, XML or generic binary formats as defaults.
default_mimes=(
    text/plain text/markdown text/x-log application/json
    text/rust application/x-php text/javascript text/css text/x-scss
    text/x-python text/x-python3 text/x-csrc text/x-chdr
    text/x-c++src text/x-c++hdr text/x-csharp text/x-java text/x-go text/x-lua
    application/sql application/x-shellscript application/x-powershell application/x-bat
    application/toml application/yaml text/x-makefile text/x-dockerfile
)
# These types are advertised for Open With, not selected as default.
edit_only_mimes=(text/html application/xhtml+xml application/xml image/svg+xml application/typescript text/x-typescript)
mime_types=$(printf '%s;' "${default_mimes[@]}" "${edit_only_mimes[@]}")
cargo build --release --locked
install -Dm755 target/release/arkhpad "$bin_dir/arkhpad"
install -Dm644 assets/icon.png "$data_dir/icons/hicolor/128x128/apps/$app_id.png"
install -Dm644 assets/icon.svg "$data_dir/icons/hicolor/scalable/apps/$app_id.svg"
mkdir -p "$data_dir/applications"
cat > "$data_dir/applications/$app_id.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=ArkhPad
Comment=Editor de texto da Arkh-Tech
Exec="$bin_dir/arkhpad" %F
Icon=$app_id
Terminal=false
Categories=Utility;TextEditor;
MimeType=$mime_types
StartupWMClass=$app_id
DESKTOP
if command -v update-desktop-database >/dev/null; then update-desktop-database "$data_dir/applications"; fi
printf 'ArkhPad registrado: %s\n' "$data_dir/applications/$app_id.desktop"
if $set_defaults; then
    failed=false
    for mime in "${default_mimes[@]}"; do
        if ! xdg-mime default "$app_id.desktop" "$mime"; then
            printf 'Não foi possível definir a associação: %s\n' "$mime" >&2
            failed=true
        fi
    done
    if command -v kbuildsycoca6 >/dev/null; then
        kbuildsycoca6 --noincremental || printf 'Aviso: cache do KDE não atualizado.\n' >&2
    fi
    for mime in "${default_mimes[@]}"; do
        if [[ $(xdg-mime query default "$mime") != "$app_id.desktop" ]]; then
            printf 'Associação não confirmada: %s\n' "$mime" >&2
            failed=true
        fi
    done
    if $failed; then
        printf 'ArkhPad instalado, mas nem todas as associações foram confirmadas.\n' >&2
        exit 1
    fi
    printf 'Associações de texto e código configuradas.\n'
fi
