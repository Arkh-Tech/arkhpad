# Development workflow

The authoritative project-specific constraints are in [AGENTS.md](../AGENTS.md). Use the recorded development toolchain (Rust 1.99.1) and keep Cargo.lock committed. Do not add or update dependencies without approval. Consult documentation for the exact version of an API.

## Required checks

```sh
cargo fmt --all -- --check
cargo check --locked --all-targets
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

For local formatting and validation on Linux, `bash scripts/validate.sh --no-run` runs formatting in write mode before checking. CI uses check-only formatting. The GUI must be validated separately with `cargo run --locked`.

At the end of the performance phase, 69 ordinary tests passed on the maintainer's Arch Linux machine before the final diagnostic-only patch. The final release-mode diagnostic run passed all five tests (69 other tests filtered out). Run the full checks again on the final checkout; these records are not a certification of other platforms.

Use [performance-review.md](performance-review.md) for optional ignored diagnostics and synthetic test files. No timing threshold is enforced in CI.

## Workflow

1. Work from the latest formatted source. Keep changes focused.
2. Preserve unsaved-change protection, Unicode behavior, UI identity and platform-specific code.
3. Add regression tests for changed behavior; avoid unrelated reformatting.
4. Run the required checks and manually exercise relevant GUI behavior.
5. Review diffs and lockfile changes before committing. Never commit private logs, personal files, credentials or build outputs.

The historical technical notes are preserved in [development-history.pt-BR.md](development-history.pt-BR.md). The current public-facing README supersedes historical installation instructions that referred to copying source archives.
