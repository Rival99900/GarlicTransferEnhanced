#!/usr/bin/env python3
"""Remove only the identified empty draft left by failed RC run 568."""
import os
from IPADistribution import require
from PublishingPromotion import GitHubRelease, REPO
from PublishingPreview import gh

TAG = "v0.4.27"
SOURCE = "656677360abe02cddda0262679d1534c8f2dd3ec"
DRAFT = 480278945
BODY = "## v0.4.27\nLatest build: 656\n\n### Build 656 - Initial release\n#### What's Changed\n\n- No user-facing changes recorded.\n\n<!-- garlic-source:" + SOURCE + " -->\n\n<!-- garlic-promotion-run:49094714679 -->\n"
REF = {"type": "commit", "sha": SOURCE}

def main():
    require(os.environ["GITHUB_REPOSITORY"].lower() == REPO.lower()
            and os.environ["GITHUB_REF"] == "refs/heads/release-candidate"
            and os.environ["GITHUB_EVENT_NAME"] == "workflow_dispatch", "Recovery requires explicit RC dispatch")
    store = GitHubRelease(writable=True)
    rows = [r for r in store.releases() if r["tag_name"] == TAG]
    ref = store.ref(TAG)
    if not rows:
        require(ref is None, "Unexpected orphan tag; inspect manually")
        return
    require(len(rows) == 1, "Ambiguous release")
    if not rows[0]["draft"]:
        return
    require(rows[0]["id"] == DRAFT and ref == REF, "Unexpected draft or tag; inspect manually")
    exact = gh(f"repos/{REPO}/releases/{DRAFT}")
    require(exact["id"] == DRAFT and exact["draft"] is True
            and not exact.get("prerelease") and not exact.get("immutable")
            and exact["tag_name"] == TAG and exact["name"] == TAG
            and exact["target_commitish"] == SOURCE and exact["body"] == BODY
            and not gh(f"repos/{REPO}/releases/{DRAFT}/assets?per_page=100"),
            "Draft changed or contains assets; inspect manually")
    store.request("DELETE", f"releases/{DRAFT}")
    require(not any(r["tag_name"] == TAG for r in store.releases()), "Draft deletion not confirmed")
    ref = store.ref(TAG)
    if ref is not None:
        require(ref == REF, "Tag changed during draft recovery")
        store.request("DELETE", "git/refs/tags/" + TAG)
    require(store.ref(TAG) is None, "Abandoned tag deletion not confirmed")
    print("Recovered empty draft from run 568; no published release touched")

if __name__ == "__main__":
    main()
