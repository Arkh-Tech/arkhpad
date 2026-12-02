# Third-party license review (pending)

ArkhPad uses [Apache-2.0](LICENSE). This document is an inventory starting point, not a completed third-party license notice bundle. The project [NOTICE](NOTICE) is not a substitute for required third-party notices.

| Component | Locked version | Upstream source |
| --- | --- | --- |
| eframe (direct) | 0.37.0 | [Package](https://docs.rs/crate/eframe/0.37.0) |
| egui (via eframe) | 0.37.0 | [Package](https://docs.rs/crate/egui/0.37.0) |
| rfd (direct) | 0.18.0 | [Package](https://docs.rs/crate/rfd/0.18.0) |

Before public distribution:

- Inspect exact-version package manifests and license files, including transitive and platform-specific dependencies.
- Record SPDX expressions, copyright notices and required license text; review fonts embedded by dependencies, icon provenance and any added assets separately.
- Review compatibility with Apache-2.0. Obtain permission or replace assets if ownership or redistribution rights are unclear.
- Prepare required notices and source-offer obligations, if any, for each target distribution. Do not infer that all dependencies have the same license as eframe.

To export a local dependency inventory (not a complete legal audit):

```sh
cargo metadata --locked --format-version 1 > cargo-metadata.local.json
cargo tree --locked --target all
```

Metadata can contain local paths. Do not commit the raw metadata output. No auditing dependency or new Cargo package is added by this draft.

## Preliminary review (2026-12-02)

The reviewed lockfile contains 424 external package/version records from crates.io
and the ArkhPad package. This includes platform-specific and possibly inactive
packages; it is not the dependency list of any one executable.

| Component | Version | Declared license / review status |
| --- | --- | --- |
| eframe | 0.37.0 | MIT OR Apache-2.0 ([upstream package](https://docs.rs/crate/eframe/0.37.0)) |
| egui | 0.37.0 | MIT OR Apache-2.0 ([upstream package](https://docs.rs/crate/egui/0.37.0)) |
| rfd | 0.18.0 | MIT indicated by [upstream repository](https://github.com/PolyMeilex/rfd); exact published manifest still to be collected |
| epaint_default_fonts | 0.37.0 | (MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0 ([upstream package](https://docs.rs/crate/epaint_default_fonts/0.37.0)); inspect individual font notices |

The source export contains no vendored crate sources or standalone font files.
The bundled icon assets and screenshots still require maintainer confirmation of
redistribution rights. The project LICENSE was checked against the standard
Apache-2.0 text; this does not relicense dependencies or their assets.

### Collect exact local evidence

From the project root, with Cargo and Python 3.11+ available:

```sh
python3 scripts/license-audit.py
```

The collector uses `cargo metadata --locked --format-version 1` without a
platform filter. It records declared license expressions, resolved features,
coverage against Cargo.lock, and candidate notice texts from the downloaded
crate sources. It adds no Rust dependencies and does not update the lockfile.
Cargo may download missing registry packages. The output
`license-audit.local.json` is ignored by Git. It contains candidate third-party
texts (not raw Cargo metadata or manifest paths). Inspect it before sharing.
The collector refuses to overwrite an existing report; archive it outside the
repository before running again.

This is evidence collection, not a license compatibility checker. Missing
metadata or notices require manual investigation. SPDX `OR` alternatives,
`AND` obligations, exceptions, custom terms, source headers and bundled assets
must be reviewed individually. System libraries and the actual dependency set
of each Linux, Windows and macOS distribution must be reviewed before release.
Do not ship the raw report as a final notice bundle.
