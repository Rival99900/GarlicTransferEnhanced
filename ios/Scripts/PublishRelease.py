#!/usr/bin/env python3
"""Publish the exact package produced and rehearsed in this manual RC run."""
import hashlib
import json
import os
import subprocess
from pathlib import Path

from IPADistribution import require
from PublishingPromotion import REPO, GitHubRelease, Promotion, live_source_plan, apply_source_sync
from PublishingRehearsal import package_files, SOURCES
from PublishingSourceSync import Git
from PublishingPromotion import source_sync_plan

def main():
    require(os.environ["GITHUB_REPOSITORY"].lower() == REPO.lower()
            and os.environ["GITHUB_REF"] == "refs/heads/release-candidate"
            and os.environ["GITHUB_EVENT_NAME"] == "workflow_dispatch", "Publication requires manual RC dispatch")
    report = Path("publishing-rehearsal")
    m = json.loads((report / "manifest.json").read_text())
    require(m["schema"] == 2 and m["rehearsal_only"] is True
            and m["repository"] == REPO and m["source_sha"] == os.environ["GITHUB_SHA"]
            and m["source_run_id"] == os.environ["GITHUB_RUN_ID"]
            and m["kind"] == os.environ["RELEASE_TYPE"] and m["failure_cases"] > 5,
            "Rehearsal identity mismatch")
    ipa = Path("ipa") / m["ipa"]
    require(ipa.parent == Path("ipa") and ipa.name == m["ipa"], "Invalid IPA path")
    files = package_files(ipa, m["version"], m["build"], m["source_run_id"], REPO, m["kind"],
                          report / SOURCES[0] if m["kind"] == "stable" else None)
    data = files[m["ipa"]][0]
    require(len(data) == m["size"] and hashlib.sha256(data).hexdigest() == m["sha256"], "IPA digest mismatch")
    for name, (data, _) in files.items():
        if name != m["ipa"]:
            require((report / name).read_bytes() == data, "Rehearsed asset mismatch")
    description = (report / "release-description.md").read_bytes()
    readme = (report / "README.md").read_bytes()
    require(hashlib.sha256(description).hexdigest() == m["description_sha256"]
            and hashlib.sha256(readme).hexdigest() == m["readme_result_sha256"], "Rehearsed notes mismatch")
    description, readme = description.decode(), readme.decode()
    store = GitHubRelease(writable=True)
    Promotion(store, m, files, description, readme).state()
    subprocess.run(["gh", "auth", "setup-git", "--hostname", "github.com"], check=True, timeout=30)
    git = Git()
    shallow = ["--unshallow"] if git("rev-parse", "--is-shallow-repository").strip() == "true" else []
    git("fetch", "--no-tags", *shallow, "origin", "+refs/heads/main:refs/remotes/origin/main", "+refs/heads/release-candidate:refs/remotes/origin/release-candidate")
    head = git("rev-parse", "refs/remotes/origin/main").strip()
    candidate = git("rev-parse", "refs/remotes/origin/release-candidate").strip()
    adjusted, target, merge = source_sync_plan(m, description, readme, head, candidate, git=git)
    if merge:
        apply_source_sync(merge, git=git)
    Promotion(store, adjusted, files, description, target).promote()
    print("Public release verified:", m["tag"])

if __name__ == "__main__":
    main()
