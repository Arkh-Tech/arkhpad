#!/usr/bin/env bash
set -euo pipefail

cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."

run_app=true
case "${1:-}" in
    '') ;;
    --no-run) run_app=false ;;
    -h|--help)
        printf 'Uso: bash scripts/validate.sh [--no-run]\n'
        exit 0 ;;
    *)
        printf 'Opção inválida: %s\n' "$1" >&2
        exit 2 ;;
esac
if (( $# > 1 )); then
    printf 'Uso: bash scripts/validate.sh [--no-run]\n' >&2
    exit 2
fi

if ! command -v cargo >/dev/null 2>&1; then
    printf 'Erro: Cargo não encontrado no PATH.\n' >&2
    exit 1
fi

step() {
    printf '\n==> %s\n' "$*"
    "$@"
}

step cargo fmt --all
step cargo check --locked --all-targets
step cargo test --locked
step cargo clippy --locked --all-targets -- -D warnings

printf '\nValidação concluída com sucesso.\n'
if [[ "$run_app" == true ]]; then
    step cargo run --locked
fi
