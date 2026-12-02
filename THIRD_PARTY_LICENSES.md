# Third-party license review

ArkhPad is licensed under [Apache-2.0](LICENSE). Third-party components retain
their own licenses. The project [NOTICE](NOTICE) is not a replacement for
third-party notices required when redistributing their code or binaries.

## Source publication review (2026-12-02)

The [locked dependency inventory](docs/dependency-license-inventory.md) records
424 external package/version entries, all from crates.io. The supplied local
report covers every external record in the reviewed Cargo.lock and its SHA-256
matches that file. All entries declare a license expression. Candidate files
were collected for 366 entries; 58 have none. The `r-efi` entry has only an
AUTHORS file, making 59 priority follow-ups. Candidate files are not proof of
complete notices, and the remaining entries also need release-specific review.

The declared expressions have permissive options or are permissive/data/font
licenses; no mandatory GPL/LGPL branch was identified in this inventory. This
is a preliminary expression-level assessment, not legal certification of
individual packages or assets. `OR` allows a choice; `AND` requires compliance
with both terms; `WITH` attaches an exception. Legacy slash-separated license
strings need confirmation against upstream terms. See the [Cargo manifest
reference](https://doc.rust-lang.org/cargo/reference/manifest.html#the-license-and-license-file-fields).

| Component | Version | Declared license / proposed treatment |
| --- | --- | --- |
| eframe (direct) | 0.37.0 | MIT OR Apache-2.0; prefer Apache-2.0, obtain upstream notices |
| egui | 0.37.0 | MIT OR Apache-2.0; prefer Apache-2.0, obtain upstream notices |
| rfd (direct) | 0.18.0 | MIT; exact manifest and two candidate license files collected |
| epaint_default_fonts | 0.37.0 | (MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0; retain font-specific terms |
| self_cell | 1.3.0 | Apache-2.0 OR GPL-2.0-only; prefer Apache-2.0 |
| r-efi | 6.0.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later; prefer a permissive option, verify actual terms |

The font crate report contains `fonts/Hack-Regular.txt`, `fonts/OFL.txt`,
`fonts/UFL.txt`, `fonts/egui-icons.txt` and
`fonts/emoji-icon-font-mit-license.txt`. Review each, including the Bitstream
Vera terms in the Hack notice, attribution and trademark notices, before
shipping embedded fonts. Do not redistribute fonts under the project's Apache
license alone.

The source export has no vendored crate source tree or standalone font files.
Publishing ArkhPad's own source and dependency references is distinct from
redistributing dependency code in an installer. Keep the repository private
until the maintainer has reviewed rights in the files and Git history actually
being published, including icons, screenshots and any copied code. The current
inventory does not establish those rights. No binary distribution is approved
by this document.

## Follow-up results (2026-12-02)

The [priority provenance review](docs/dependency-license-provenance.md) records
all 59 priority entries, cross-checked against the original audit and the same
Cargo.lock hash. It records 23 repository/revision pairs across 13 upstream
repositories. Local references were found for 27 entries; 32 have no references.
Some exact-revision root license files were located, but this is not a complete
notice bundle. AccessKit's Chromium-derived code and the embedded fonts require
separate attention. No new incompatibility was identified at the declared
license-expression level.

For source-only publication, the dependency inventory and follow-up record
are sufficient as a documented preliminary dependency review, provided no
third-party source or binaries requiring additional notices are actually
redistributed. The actual tracked content, ownership/permission for assets and
history must still be checked before making the repository public. Complete
release-specific license and notice verification is deferred to the
multiplatform packaging stage, not waived. No legal certification is implied.

## Follow-up evidence collection

From the project root, with Python 3.11+ and Cargo available:

```sh
python3 scripts/license-evidence-followup.py
```

The script checks the original local report against Cargo.lock, then collects
upstream repository metadata, published crate VCS revision/path information and
candidate licensing references in local source files for the priority entries.
It uses `cargo metadata --locked --offline --format-version 1`. It does not
fetch upstream repositories or change the lockfile. Results go to
`license-evidence.local.json`, which is ignored by Git. Inspect before sharing;
this is a local review aid, not a final notice bundle. If the report already
exists, archive it outside the repository before re-running.

Use the recorded repository and verified source revision (where available) to
retrieve actual upstream notices and confirm they cover the locked crate
version. Do not assume a current repository license applies to an older release.
Missing VCS data, unverified revisions, and any conflicting terms require manual
review. The original collector (`python3 scripts/license-audit.py`) remains
available to regenerate the inventory if Cargo.lock changes.

## Before binary releases (Linux, Windows and macOS)

- Determine the dependency set for each actual target, enabled features and
  linkage, including system libraries or other native components bundled with
  the distribution. `cargo tree --locked --target <target-triple>` is a starting
  point, not proof of what is linked or distributed.
- Verify the chosen licensing alternatives and retain complete applicable
  license texts, copyright and NOTICE statements, font licenses, and any
  required source availability obligations for the actual shipped components.
- Package the required notices with every installer/archive and review the
  final contents. Do not ship the raw JSON reports as notice bundles.
- Repeat the audit when dependencies, assets, build options or targets change.

See [Apache-2.0, section 4](https://www.apache.org/licenses/LICENSE-2.0) for its
redistribution conditions. No Rust dependency or version is changed by this review.
