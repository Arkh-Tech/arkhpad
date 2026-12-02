#!/usr/bin/env bash
# Exporta a versão local do ArkhPad para as fontes do projeto ChatGPT.
set -euo pipefail

is_project() {
    [[ -f "$1/Cargo.toml" && -f "$1/src/main.rs" ]] &&
        grep -Eq '^[[:space:]]*name[[:space:]]*=[[:space:]]*"arkhpad"[[:space:]]*$' "$1/Cargo.toml"
}

script_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)"
if is_project "$script_dir/.."; then
    root="$(cd -- "$script_dir/.." && pwd -P)"
elif is_project "$script_dir"; then
    root="$script_dir"
elif is_project "$PWD"; then
    root="$(pwd -P)"
else
    echo 'Erro: execute na raiz do ArkhPad ou salve o script em scripts/.' >&2
    exit 1
fi

for cmd in zip unzip; do
    if ! command -v "$cmd" >/dev/null 2>&1; then
        echo "Erro: $cmd não encontrado. No Arch: sudo pacman -S zip unzip" >&2
        exit 1
    fi
done

if [[ ! -f "$root/Cargo.lock" ]]; then
    echo 'Erro: Cargo.lock ausente. Preserve o lockfile antes de exportar.' >&2
    exit 1
fi

# Gerar fora do projeto; substituir o ZIP anterior somente após validar.
parent="$(dirname -- "$root")"
output="$parent/arkhpad-source.zip"
tmp="$(mktemp -d -- "$parent/.arkhpad-export.XXXXXXXX")"
trap 'rm -rf -- "$tmp"' EXIT
archive="$tmp/arkhpad-source.zip"

(
    cd -- "$root"
    zip -qry "$archive" . -x \
        'target/' 'target/*' '*/target/' '*/target/*' \
        '.git' '.git/' '.git/*' '*/.git' '*/.git/' '*/.git/*' \
        '.idea/' '.idea/*' '.openidea/' '.openidea/*' \
        '.vscode/' '.vscode/*' \
        '*.zip' '*.swp' '*.tmp' '*~' \
        'validate*.txt' '*.local.json' 'arkhpad-*.patch' \
        '__pycache__/' '__pycache__/*' '*/__pycache__/' '*/__pycache__/*' \
        '.venv/' '.venv/*' 'dist/' 'dist/*' 'artifacts/' 'artifacts/*' \
        '*.log' '*.bak' '*.orig' '*.rej' '*.pyc' '*.pyo' \
        '.env' '.env.*' '*/.env' '*/.env.*' \
        '*.pem' '*.key' '*.p12' '*.pfx'
)

unzip -tq "$archive" >/dev/null
for required in Cargo.toml Cargo.lock src/main.rs; do
    if ! unzip -p "$archive" "$required" >/dev/null; then
        echo "Erro: arquivo obrigatório ausente no ZIP: $required" >&2
        exit 1
    fi
done
mv -f -- "$archive" "$output"
printf '\nExportação concluída!\nArquivo: %s\nTamanho: %s\n' "$output" "$(du -h -- "$output" | cut -f1)"
printf 'Envie esse ZIP atualizado às fontes do projeto.\n'
