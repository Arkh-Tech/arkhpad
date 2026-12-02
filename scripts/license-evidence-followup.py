#!/usr/bin/env python3
"""Collect provenance clues for priority license records; not a legal checker."""
import hashlib
import json
import re
import subprocess
import tomllib
from pathlib import Path


REGISTRY = 'registry+https://github.com/rust-lang/crates.io-index'
REFERENCE = re.compile(r'SPDX-License-Identifier|copyright|licen[sc]e[d]? (under|terms|at)|'
                       r'MIT license|Apache[- ]2\.0|see (?:the )?(?:LICENSE|COPYING)', re.I)


def identity(record):
    return record['name'], record['version'], record['source']


def priority(record):
    return not record['evidence'] or all(
        Path(e['file']).name.lower().startswith(('authors', 'notice', 'copyright'))
        for e in record['evidence']
    )


def clues(base):
    """Bounded excerpts from crate readmes and source headers, relative paths only."""
    records = []
    candidates = sorted(p for p in base.rglob('*') if p.is_file() and (
        p.suffix.lower() in {'.rs', '.c', '.h', '.cpp', '.m', '.mm'}
        or p.name.lower().startswith(('readme', 'license', 'licence', 'copying', 'notice'))))
    truncated = False
    for path in candidates:
        if not path.resolve().is_relative_to(base):
            continue
        # Bound reads and output. A missing match does not imply no license.
        with path.open('rb') as f:
            raw = f.read(16384)
        if b'\x00' in raw:
            continue
        lines = raw.decode('utf-8', errors='replace').splitlines()
        matches = [{'line': i, 'text': line[:500]} for i, line in enumerate(lines, 1)
                   if REFERENCE.search(line)]
        if matches:
            records.append({'file': path.relative_to(base).as_posix(), 'matches': matches[:8]})
            if len(records) >= 16:
                truncated = True
                break
    return records, truncated


def collect(package):
    base = Path(package['manifest_path']).parent.resolve()
    vcs_file = base / '.cargo_vcs_info.json'
    vcs = {}
    if vcs_file.is_file() and vcs_file.resolve().is_relative_to(base):
        try:
            raw = json.loads(vcs_file.read_text(encoding='utf-8'))
            git = raw.get('git', {})
            sha = git.get('sha1')
            if isinstance(sha, str) and re.fullmatch(r'[0-9a-fA-F]{40}', sha):
                vcs['git_sha1'] = sha
            vcs['dirty'] = git.get('dirty', False)
            path = raw.get('path_in_vcs', '')
            if isinstance(path, str) and not Path(path).is_absolute() and '..' not in Path(path).parts:
                vcs['path_in_vcs'] = path
        except (ValueError, OSError, AttributeError):
            vcs = {'error': 'Could not parse crate VCS metadata'}
    references, truncated = clues(base)
    return {'repository': package.get('repository'), 'vcs': vcs,
            'declared_license': package.get('license'), 'references': references,
            'reference_limit_reached': truncated}


def main():
    root = Path(__file__).resolve().parent.parent
    output = root / 'license-evidence.local.json'
    if output.exists():
        raise SystemExit('Output exists; archive it outside the repository before re-running.')
    lock = (root / 'Cargo.lock').read_bytes()
    digest = hashlib.sha256(lock).hexdigest()
    expected = {identity(p) for p in tomllib.loads(lock.decode())['package'] if p.get('source')}
    if any(key[2] != REGISTRY for key in expected):
        raise SystemExit('Unexpected dependency source; manual review required.')
    original = json.loads((root / 'license-audit.local.json').read_text(encoding='utf-8'))
    rows = original['packages']
    if (original['lock_sha256'] != digest or len(rows) != len(expected)
            or {identity(p) for p in rows} != expected
            or any(p['status'] != 'collected' for p in rows)):
        raise SystemExit('Original audit does not match Cargo.lock; regenerate it first.')
    raw = subprocess.check_output(['cargo', 'metadata', '--locked', '--offline',
                                   '--format-version', '1'], cwd=root)
    packages = {identity(p): p for p in json.loads(raw)['packages'] if p.get('source')}
    if (root / 'Cargo.lock').read_bytes() != lock:
        raise SystemExit('Cargo.lock changed unexpectedly.')
    results = []
    for row in sorted(rows, key=identity):
        if not priority(row):
            continue
        key = identity(row)
        package = packages.get(key)
        if package is None or package.get('license') != row['license']:
            raise SystemExit(f'Missing or changed metadata for {key[0]} {key[1]}.')
        results.append({'name': key[0], 'version': key[1], 'source': key[2],
                        **collect(package)})
    with output.open('x', encoding='utf-8') as f:
        json.dump({'scope': 'Local provenance clues only; not verified upstream notices',
                   'lock_sha256': digest, 'priority_records': len(results),
                   'packages': results}, f, ensure_ascii=False, indent=2)
        f.write('\n')
    print(f'Collected provenance clues for {len(results)} priority records.')
    print(f'Local report: {output.name} (inspect before sharing; do not commit).')


if __name__ == '__main__':
    main()
