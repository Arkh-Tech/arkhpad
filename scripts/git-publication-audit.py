#!/usr/bin/env python3
"""Read-only heuristic audit of locally reachable Git history; no secret values exported."""
import argparse
import collections
import json
import os
from pathlib import Path
import re
import subprocess
import sys

MAX_BLOB = 5 * 1024 * 1024
RULES = {
    "private-key": rb"-----BEGIN (?:[A-Z0-9]+ )*PRIVATE KEY-----",
    "github-token": rb"\b(?:gh[pousr]_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{30,})\b",
    "aws-access-key": rb"\b(?:AKIA|ASIA)[A-Z0-9]{16}\b",
    "slack-token": rb"\bxox[baprs]-[A-Za-z0-9-]{15,}\b",
    "credential-in-url": rb"https?://[^\s/@:]+:[^\s/@]+@",
    "credential-assignment": rb"(?i)\b(?:password|passwd|api[_-]?key|secret[_-]?key|access[_-]?token|client[_-]?secret)\s*[:=]\s*[\"'][^\"'\r\n]{8,}[\"']",
    "personal-path": rb"(?:/home/|/Users/|[A-Za-z]:\\Users\\)[^\s/\\\"'<>|]+[/\\]",
}
RULES = {name: re.compile(pattern) for name, pattern in RULES.items()}
LOCAL_PATH = re.compile(
    r"(?i)(?:^|/)(?:target|\.openidea|\.idea|\.vscode|\.venv|__pycache__|dist|artifacts|\.git)(?:/|$)"
    r"|(?:^|/)(?:\.env(?:\.(?!example$)[^/]*)?|validate[^/]*\.txt|[^/]*\.local\.json|arkhpad-[^/]*\.(?:zip|patch))$"
    r"|\.(?:pem|key|p12|pfx|log|bak|orig|rej|swp|swo|tmp|pyc|pyo|zip|7z|tar|gz|exe|dll|so|dylib|appimage|dmg|msi|deb|rpm)$"
    r"|(?:^|/)(?:\.DS_Store|Thumbs\.db|Desktop\.ini)$"
)
EXPECTED_BINARY = {
    "assets/icon.ico", "assets/icon.png", "assets/icon.rgba",
    "docs/screenshots/arkh-dark.png", "docs/screenshots/arkh-light.png",
    "docs/screenshots/charm-dark.png", "docs/screenshots/charm-light.png",
}


def git(*args, cwd=None, allowed=(0,)):
    env = dict(os.environ, GIT_NO_REPLACE_OBJECTS="1", GIT_OPTIONAL_LOCKS="0", GIT_NO_LAZY_FETCH="1")
    result = subprocess.run(["git", *args], cwd=cwd, env=env, stdout=subprocess.PIPE,
                            stderr=subprocess.PIPE, check=False)
    if result.returncode not in allowed:
        raise RuntimeError(f"git {args[0]} failed (exit {result.returncode})")
    return result.stdout


def decode(raw):
    return raw.decode("utf-8", errors="backslashreplace")


def entries(raw):
    for item in raw.split(b"\0"):
        if item:
            yield item


def findings(data):
    # Report only category and line numbers, never matching bytes.
    return [{"rule": name, "lines": sorted({data.count(b"\n", 0, m.start()) + 1
                                             for m in pattern.finditer(data)})}
            for name, pattern in RULES.items() if pattern.search(data)]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", default="git-publication-audit.local.json")
    args = parser.parse_args()
    root = Path(os.fsdecode(git("rev-parse", "--show-toplevel").rstrip(b"\n")))
    output = Path(args.output)
    if not output.is_absolute():
        output = root / output
    if output.exists():
        raise RuntimeError("Report already exists; move it or use --output with a new path")
    def run(*cmd, **kwargs):
        return git(*cmd, cwd=root, **kwargs)
    head = decode(run("rev-parse", "HEAD")).strip()
    commits = decode(run("rev-list", "--all", "HEAD")).splitlines()
    objects = collections.defaultdict(lambda: {"paths": set(), "commits": set()})
    paths = collections.defaultdict(set)
    special = set()
    message_findings = []
    email_types = collections.Counter()
    for commit in commits:
        for entry in entries(run("ls-tree", "-r", "-z", commit)):
            meta, raw_path = entry.split(b"\t", 1)
            mode, kind, oid = decode(meta).split()
            path = decode(raw_path)
            paths[path].add(commit)
            if mode in {"120000", "160000"}:
                special.add((path, mode))
            if kind == "blob":
                objects[oid]["paths"].add(path)
                objects[oid]["commits"].add(commit)
        message = run("show", "-s", "--format=%B", commit)
        hits = findings(message)
        if hits:
            message_findings.append({"commit": commit, "findings": hits})
        for email in decode(run("show", "-s", "--format=%ae%n%ce", commit)).splitlines():
            email_types["github-noreply" if email.lower().endswith("@users.noreply.github.com")
                        else "other-or-missing"] += 1
    blob_findings, binaries, skipped = [], [], []
    for oid, locations in sorted(objects.items()):
        record = {"blob": oid, "paths": sorted(locations["paths"]),
                  "commits": sorted(locations["commits"])}
        size = int(run("cat-file", "-s", oid))
        record["bytes"] = size
        if size > MAX_BLOB:
            skipped.append(record)
            continue
        data = run("cat-file", "blob", oid)
        if b"\0" in data:
            record["expected_asset_path"] = set(record["paths"]) <= EXPECTED_BINARY
            binaries.append(record)
            continue
        try:
            data.decode("utf-8")
        except UnicodeDecodeError:
            record["expected_asset_path"] = set(record["paths"]) <= EXPECTED_BINARY
            binaries.append(record)
            continue
        hits = findings(data)
        if hits:
            blob_findings.append({**record, "findings": hits})
    tracked = [decode(p) for p in entries(run("ls-files", "-z"))]
    ignored_tracked = [decode(p) for p in entries(run("ls-files", "-ci", "--exclude-standard", "-z"))]
    report = {
        "scope": "Locally reachable commits from all refs plus HEAD; no fetch; heuristic checks only",
        "head": head,
        "shallow": decode(run("rev-parse", "--is-shallow-repository")).strip() == "true",
        "working_tree_dirty": bool(run("status", "--porcelain", "--untracked-files=normal")),
        "refs_count": len(run("for-each-ref", "--format=%(refname)").splitlines()),
        "commits_count": len(commits), "unique_blobs": len(objects),
        "tracked_paths_count": len(tracked), "historical_paths_count": len(paths),
        "ignored_tracked": ignored_tracked,
        "historical_local_paths": [{"path": p, "commits": sorted(cs)}
                                   for p, cs in sorted(paths.items()) if LOCAL_PATH.search(p)],
        "blob_findings": blob_findings, "commit_message_findings": message_findings,
        "binary_blobs_manual_review": binaries, "large_blobs_not_scanned": skipped,
        "special_entries_manual_review": [{"path": p, "mode": m} for p, m in sorted(special)],
        "asset_paths_manual_rights_review": sorted(p for p in paths if p.startswith(("assets/", "docs/screenshots/"))),
        "author_and_committer_email_occurrences": dict(email_types),
        "limitations": ["No unreachable objects, reflogs, remote-only refs or uncommitted file contents scanned.",
                        "Binary and oversized blobs are not inspected for secrets.",
                        "Patterns can miss secrets and produce false positives; manual review is required.",
                        "Filenames and commit IDs may themselves be sensitive; review report before sharing.",
                        "Rights to assets and copied code cannot be inferred by this tool."],
    }
    with output.open("x", encoding="utf-8") as stream:
        json.dump(report, stream, ensure_ascii=True, indent=2)
        stream.write("\n")
    print(f"Commits: {len(commits)} | Unique blobs: {len(objects)} | Tracked paths: {len(tracked)}")
    print(f"Ignored tracked: {len(ignored_tracked)} | Historical local paths: {len(report['historical_local_paths'])}")
    print(f"Text findings: {len(blob_findings)} | Commit message findings: {len(message_findings)}")
    print(f"Binary blobs: {len(binaries)} | Oversized blobs: {len(skipped)} | Shallow: {report['shallow']}")
    print("Review findings locally; successful execution is not publication approval.")
    print(f"Local report: {output.name}")


if __name__ == "__main__":
    try:
        main()
    except (OSError, RuntimeError, ValueError) as error:
        print(f"Audit failed: {error}", file=sys.stderr)
        sys.exit(1)
