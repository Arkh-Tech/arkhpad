# Git publication audit (07.6.7)

Keep the repository private until the maintainer resolves the findings and
explicitly approves public visibility. This is a source-only review; binary
attributions and macOS qualification remain release blockers.

## Local audit

From the real checkout, with Python 3.11+ and Git:

```sh
python3 scripts/git-publication-audit.py
```

The read-only collector inspects locally reachable commits (all refs and HEAD),
historical paths, unique text blobs up to 5 MiB, commit messages, tracked ignored
files and email-domain categories. It reports suspicious patterns without
copying matched text or raw author emails. It inventories binary blobs and
special entries for manual inspection. It does not fetch or rewrite Git history.
The ignored `git-publication-audit.local.json` report is not a public document.
Review its filenames and commit identifiers before sharing. Move the previous
report aside before running again, or use a new ignored output filename such as
`git-publication-audit-final.local.json`.

A successful run is not a clean bill of health. False positives and false
negatives are possible. Binary files, oversized blobs, unreachable objects,
reflogs, remote-only refs and uncommitted file contents are not scanned for
secrets. A shallow checkout is not sufficient for the history review. Review
actual remote branches/tags and any prior uploads; do not assume they match the
local refs. Use a dedicated secret scanner and manual inspection where appropriate.

## Maintainer checks (before public visibility)

- [ ] Verify all intended branches and tags, and inspect historical files flagged
  by the collector. Check author/committer emails locally with
  `git log --all --format='%h %an <%ae> / %cn <%ce>'` and decide whether their
  publication is acceptable. Do not share raw email output if unnecessary.
- [ ] Review all text findings locally; resolve actual secrets, credentials,
  personal documents and private paths. A deleted file may remain in history.
  If credentials were committed, revoke/rotate them first, then plan history
  remediation. Do not force-push or rewrite history without approval.
- [ ] Inspect every historical binary, large blob, symlink or submodule. Verify
  that no dependencies, executables, local reports or private data are published.
- [ ] Confirm rights to the icon (SVG, PNG, ICO and RGBA variants), four theme
  screenshots, all original code and any copied snippets or third-party assets;
  retain applicable original license and attribution notices. Confirm that
  Arkh-Tech is the correct copyright holder in NOTICE. Visual inspection alone
  does not establish ownership or permission.
- [ ] Review staged and untracked files before committing, then repeat the audit
  on the final committed checkout. Check `git ls-files -ci --exclude-standard`
  and `git status --short` (no unexpected files).
- [ ] Verify the remote repository, final CI on Linux and Windows and settings
  for access, Actions permissions, branch rules and vulnerability reporting.
- [ ] Confirm public-facing documentation matches actual platform support.
- [ ] Obtain explicit maintainer approval for public source publication only.

Keep the report local. Record decisions and resolved issues without publishing
secrets, private paths or personal details. Do not create release tags or
installers during this stage.
