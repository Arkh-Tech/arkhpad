# Maintainer publication checklist

Keep the repository private until all publication blockers are resolved. Do not create a public release or installer yet.

## Before the first push

- [ ] Confirm repository ownership/name (`Arkh-Tech/arkhpad` is proposed).
- [x] Select Apache-2.0; add full LICENSE text, NOTICE, Cargo.toml SPDX expression and both README license sections.
- [ ] Confirm the copyright holder (currently recorded as Arkh-Tech), contributor rights and any brand/asset policy separately.
- [x] Record the locked dependency inventory and priority provenance review (see `THIRD_PARTY_LICENSES.md`).
- [ ] Confirm rights to the official icon and all other tracked assets and copied code; include any notices required for the content actually published.
- [ ] Before binary distribution, complete target-specific third-party notice and license review; this remains a release blocker, not a requirement to publish dependency references alone.
- [ ] Remove local validation logs from the index while retaining local files as needed: `git rm --cached --ignore-unmatch -- validate.txt`. Inspect other tracked paths and stage reviewed files only. Ignore rules alone do not remove tracked files.
- [ ] Inspect the entire actual Git history for credentials, personal paths, private documents and unapproved third-party assets. The source export has no .git history. If sensitive data was committed, rotate exposed credentials and remediate history before pushing; do not publish the old history by accident.
- [x] Add the four maintainer-provided theme screenshots to both READMEs. See `docs/screenshots/README.md`.
- [ ] Confirm the final screenshots are approved for public distribution.
- [ ] Run full checks on the final formatted checkout; record the manual GUI review.

Useful local review commands:

```sh
git status --short
git ls-files -ci --exclude-standard
git diff --cached --stat
git diff --cached --check
git log --all --oneline
```

See [Git publication audit](GIT-PUBLICATION-AUDIT.md) for the local heuristic collector and manual review checklist. These commands alone are not a secret scanner. The maintainer must inspect actual history and files. Avoid blindly staging everything or force-pushing.

## Private repository staging

- [ ] Create an empty private repository if one does not already exist; do not initialize it with a competing README or license.
- [ ] Inspect the existing remote (`git remote -v`) and branch (`git branch --show-current`). Configure the intended private remote, then push the reviewed branch without force.
- [x] Run the CI workflow and resolve Linux and Windows runner issues (CI #2, commit `d53eb00`, both jobs passed). The workflow pins the previously recorded Rust 1.99.1 for CI only and uses read-only permissions. It does not publish artifacts or releases. macOS is deliberately excluded until qualification.
- [ ] Review branch protection / required checks, security settings and repository description. Do not advertise CI success before the first passing run.

## Public source publication

- [ ] Confirm the license, documentation and rights audit are complete; approve public visibility explicitly.
- [ ] Enable private vulnerability reporting and review contribution terms before inviting external code contributions.
- [ ] Confirm all public-facing docs reflect actual support status. Suggested description: `A lightweight native desktop text editor built with Rust and egui.` Suggested topics: `rust`, `egui`, `text-editor`, `desktop-app`, `linux`, `windows`.
- [ ] Publish source only; do not create tags, binary downloads or release automation until the multiplatform distribution phase is approved.
