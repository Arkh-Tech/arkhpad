#!/usr/bin/env python3
"""Collect declared licenses and candidate notice evidence; not legal approval."""
import collections
import hashlib
import json
from pathlib import Path
import subprocess
import tomllib

REGISTRY = 'registry+https://github.com/rust-lang/crates.io-index'


def identity(package):
    return (package['name'], package['version'], package.get('source') or '')


def candidate(path):
    name = path.name.lower()
    return (name.startswith(('license', 'licence', 'copying', 'copyright', 'notice',
                             'third-party', 'third_party', 'ofl', 'ufl', 'unlicense',
                             'authors', 'attribution', 'patents'))
            or any(word in name for word in ('license', 'licence', 'copyright', 'notice'))
            or (path.suffix.lower() in {'.txt', '.md'} and
                any(part.lower() in {'fonts', 'licenses', 'licences'} for part in path.parts)))


def evidence(package):
    base = Path(package['manifest_path']).parent.resolve()
    files = {p for p in base.rglob('*') if p.is_file() and candidate(p.relative_to(base))}
    declared = package.get('license_file')
    issues = []
    if declared:
        file = base / declared
        if file.is_file():
            files.add(file)
        else:
            issues.append('Declared license_file not found')
    records = []
    for file in sorted(files):
        if not file.resolve().is_relative_to(base):
            issues.append('Candidate outside package directory skipped')
            continue
        relative = file.relative_to(base).as_posix()
        # Never copy fonts, executables or other binary resources.
        if file.suffix.lower() in {'.ttf', '.otf', '.woff', '.woff2', '.png', '.jpg', '.pdf', '.so', '.dll', '.a', '.lib', '.exe', '.zip'}:
            continue
        if file.stat().st_size > 512 * 1024:
            issues.append(f'Oversize candidate: {relative}')
            continue
        data = file.read_bytes()
        if b'\x00' in data:
            continue
        try:
            content = data.decode('utf-8-sig')
        except UnicodeDecodeError:
            issues.append(f'Non-UTF-8 candidate: {relative}')
            continue
        records.append({'file': relative, 'sha256': hashlib.sha256(data).hexdigest(), 'text': content})
    if not records:
        issues.append('No candidate notice text found; inspect package manually')
    return records, issues


def main():
    root = Path(__file__).resolve().parent.parent
    lock_bytes = (root / 'Cargo.lock').read_bytes()
    lock = tomllib.loads(lock_bytes.decode('utf-8'))['package']
    expected = {identity(p) for p in lock if p.get('source')}
    if any(key[2] != REGISTRY for key in expected):
        raise SystemExit('Unexpected non-crates.io dependency; review sources manually.')
    # No --filter-platform: inventory all platforms, not just the host.
    raw = subprocess.check_output(['cargo', 'metadata', '--locked', '--format-version', '1'], cwd=root)
    metadata = json.loads(raw)
    nodes = {n['id']: n for n in metadata['resolve']['nodes']}
    packages = {identity(p): p for p in metadata['packages'] if p.get('source')}
    if (root / 'Cargo.lock').read_bytes() != lock_bytes:
        raise SystemExit('Cargo.lock changed unexpectedly; review before proceeding.')
    rows = []
    for key in sorted(expected):
        name, version, source = key
        p = packages.get(key)
        row = {'name': name, 'version': version, 'source': source}
        if p is None:
            row.update(status='missing_metadata', license=None, evidence=[], issues=['Lock entry not returned by cargo metadata'])
        else:
            records, issues = evidence(p)
            if not p.get('license'):
                issues.append('No declared SPDX expression; inspect license_file and source')
            row.update(status='collected', license=p.get('license'),
                       license_file=bool(p.get('license_file')),
                       features=nodes.get(p['id'], {}).get('features', []),
                       evidence=records, issues=issues)
        rows.append(row)
    report = {
        'scope': 'Cargo.lock inventory, all platforms; candidate evidence only; not a binary notice bundle',
        'lock_sha256': hashlib.sha256(lock_bytes).hexdigest(),
        'locked_external_records': len(expected),
        'collected_records': sum(r['status'] == 'collected' for r in rows),
        'metadata_only_records': [list(k) for k in sorted(set(packages) - expected)],
        'license_counts': dict(collections.Counter(r['license'] or '(missing)' for r in rows)),
        'packages': rows,
    }
    output = root / 'license-audit.local.json'
    # Exclusive creation prevents overwriting a previous audit.
    with output.open('x', encoding='utf-8') as file:
        json.dump(report, file, ensure_ascii=False, indent=2)
        file.write('\n')
    print(f'Collected {report["collected_records"]}/{len(expected)} external lock records.')
    for license_id, count in sorted(report['license_counts'].items()):
        print(f'{count:4}  {license_id}')
    print('Review required: SPDX alternatives, notices, font licenses and target-specific linkage.')
    print(f'Local report: {output.name} (do not commit raw evidence).')


if __name__ == '__main__':
    main()
