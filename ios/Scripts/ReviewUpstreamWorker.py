#!/usr/bin/env python3
"""Read-only upstream source review. Never run upstream code or change pins."""
import pathlib
import re
import subprocess
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[1]

def one(pattern, source):
    matches = re.findall(pattern, source, re.MULTILINE)
    if len(matches) != 1:
        raise ValueError("Expected one pinned source reference: " + pattern)
    return matches[0]

def pins():
    build = (ROOT / "Scripts/BuildLocalHelper.sh").read_text()
    patch = (ROOT / "Scripts/PrepareLocalHelper.py").read_text()
    workflow = (ROOT / ".github/workflows/ios.yml").read_text()
    local = one(r"^ref=([0-9a-f]{40})$", build)
    shared = one(r"Selective shared-engine changes: earthonion/garlic-worker ([0-9a-f]{40})", patch)
    if ("Local base: earthonion/GarlicTransfer " + local + " poc/local_worker") not in patch:
        raise ValueError("Local source and provenance pins disagree")
    if ("raw.githubusercontent.com/earthonion/GarlicTransfer/" + local + "/poc/local_worker") not in workflow:
        raise ValueError("Bundled baseline and experimental source pins disagree; review intentionally before changing either")
    return local, shared

def git(directory, *args):
    return subprocess.run(
        ["git", "-C", str(directory), *args],
        check=True, stdout=subprocess.PIPE, text=True, timeout=90,
    ).stdout.strip()

def compare(repo, pinned, paths):
    # Only fixed public upstream repository URLs are used. No checkout or
    # executable upstream files; compare Git object trees.
    with tempfile.TemporaryDirectory(prefix="garlic-upstream-review-") as tmp:
        git(tmp, "init", "-q")
        git(tmp, "remote", "add", "origin", "https://github.com/" + repo + ".git")
        git(tmp, "fetch", "--no-tags", "--depth=1", "origin", pinned)
        if git(tmp, "rev-parse", "FETCH_HEAD") != pinned:
            raise ValueError("Pinned reference mismatch")
        git(tmp, "update-ref", "refs/review/pinned", pinned)
        git(tmp, "fetch", "--no-tags", "--depth=1", "origin", "refs/heads/main")
        latest = git(tmp, "rev-parse", "FETCH_HEAD")
        changes = git(tmp, "diff", "--name-status", "--no-renames", pinned, latest, "--", *paths)
        return latest, changes

def main():
    local, shared = pins()
    changed = False
    for repo, pinned, paths in (
        ("earthonion/GarlicTransfer", local, ["poc/local_worker"]),
        ("earthonion/garlic-worker", shared, ["src", "Makefile", "tests"]),
    ):
        latest, diff = compare(repo, pinned, paths)
        print(f"\n{repo}\nPinned: {pinned}\nUpstream main: {latest}")
        if diff:
            changed = True
            print("REVIEW REQUIRED — changed source paths:\n" + diff)
        else:
            print("No changes in reviewed source paths.")
    print("\n" + ("Upstream changes need manual review; no pins were updated." if changed else
                  "Reviewed upstream sources are unchanged. No worker replacement needed."))
    print("A source comparison is not a build, hardware test, or compatibility guarantee.")

if __name__ == "__main__":
    main()
