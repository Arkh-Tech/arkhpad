#!/usr/bin/env bash
# Run optional release diagnostics or generate disposable manual-review fixtures.
set -euo pipefail

cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."

usage() {
    printf 'Uso: bash scripts/performance-review.sh [--diagnostics|--fixtures|--help]\n'
    printf '  --diagnostics  Executa os cinco diagnósticos em release (padrão).\n'
    printf '  --fixtures     Gera arquivos UTF-8 descartáveis fora do projeto.\n'
}

if (( $# > 1 )); then
    usage >&2
    exit 2
fi

case "${1:---diagnostics}" in
    --help|-h)
        usage
        ;;
    --diagnostics)
        command -v cargo >/dev/null 2>&1 || { echo 'Cargo não encontrado.' >&2; exit 1; }
        rustc --version
        cargo --version
        cargo test --locked --release diagnostics -- --ignored --nocapture --test-threads=1
        ;;
    --fixtures)
        # Use a new private directory every time; never overwrite an existing file.
        dir="$(mktemp -d "${TMPDIR:-/tmp}/arkhpad-review.XXXXXXXX")"
        chmod 700 "$dir"
        for count in 1000 12000 32000 160000; do
            LC_ALL=C awk -v n="$count" -v line='let ação = "Olá😊"; // fim' \
                'BEGIN { for (i = 0; i < n; i++) print line }' > "$dir/lines-$count.rs"
        done
        # 256 KiB on one logical line, followed by a marker and a final LF.
        LC_ALL=C awk 'BEGIN { for (i = 0; i < 32768; i++) printf "abcdefgh"; print " FIM" }' \
            > "$dir/long-line.txt"
        printf 'Arquivos descartáveis: %s\n' "$dir"
        wc -l -c "$dir"/*
        printf 'Use cópias de teste; remova esse diretório quando terminar.\n'
        ;;
    *)
        usage >&2
        exit 2
        ;;
esac
