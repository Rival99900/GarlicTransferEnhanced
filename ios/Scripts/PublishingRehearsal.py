#!/usr/bin/env python3
"""Verify the exact packaged IPA and exercise a release transaction in memory.

This module deliberately has no GitHub write transport. The same transaction
ordering must be preserved in the separately approved production adapter.
"""
import copy
import hashlib
import json
import os
import re
from pathlib import Path

from IPADistribution import BUNDLE, digest, require, validate as validate_ipa
from PublishingPreview import gh, history, plan_release, public_ipa_name, readme_with_history
from UpdateSigning import METADATA, configured_keys, ipa_keys, metadata as update_metadata

SOURCES = ("sideload-source.json", "altstore-source.json")

def file_record(data, label=None):
    return {"size": len(data), "digest": "sha256:" + hashlib.sha256(data).hexdigest(),
            "state": "uploaded", "label": label}

def package_files(ipa, version, build, run, repo, kind, source_path=None):
    require(ipa.name == public_ipa_name(version, build, kind), "Prepared filename mismatch")
    require(re.fullmatch(r"[1-9][0-9]*", run), "Invalid source run")
    info, privacy = validate_ipa(ipa, version, build)
    sha = digest(ipa)
    data = ipa.read_bytes()
    require(hashlib.sha256(data).hexdigest() == sha, "IPA changed during validation")
    files = {ipa.name: (data, None),
             ipa.name + ".sha256": ((sha + "  " + ipa.name + "\n").encode(),
                                    f"SHA-256 checksum (build {build}, run {run})")}
    if kind == "stable":
        require(source_path is not None and source_path.stat().st_size <= 65536, "Missing or oversized signing source")
        raw = source_path.read_bytes()
        app, = json.loads(raw)["apps"]
        entry, = app["versions"]
        expected = {"version": version, "buildVersion": build,
                    "downloadURL": f"https://github.com/{repo}/releases/download/v{version}/{ipa.name}",
                    "size": len(data), "sha256": sha, "minOSVersion": info["MinimumOSVersion"]}
        require(app["bundleIdentifier"] == BUNDLE and all(entry.get(k) == v for k, v in expected.items()),
                "Signing source does not match prepared IPA")
        require(app.get("downloadURL") == entry["downloadURL"] and app.get("size") == len(data)
                and app.get("version") == version and app["appPermissions"]["privacy"] == privacy,
                "Legacy signing source metadata mismatch")
        for name in SOURCES:
            files[name] = (raw, None)
    else:
        require(kind == "prerelease", "Unknown release type")
    return files

def old_asset_names(assets, version, build, name):
    """Delete only recognized complete, older IPA/checksum pairs."""
    found = {}
    base = f"GarlicTransfer-iOS-{version}"
    pattern = re.compile(re.escape(base) + r"(?:-b([1-9][0-9]*))?\.ipa(?:\.sha256)?")
    for a in assets:
        n = a["name"]
        if n == name or n == name + ".sha256":
            raise ValueError("Duplicate target asset; inspect existing release before retrying")
        if pattern.fullmatch(n):
            require(n not in found and a.get("state") == "uploaded" and type(a.get("size")) is int
                    and 0 < a["size"] <= 128 * 1024 * 1024, "Invalid old asset")
            require(re.fullmatch(r"sha256:[a-f0-9]{64}", a.get("digest") or ""), "Missing old asset digest")
            found[n] = a
    remove = []
    for n, a in found.items():
        if n.endswith(".sha256"):
            require(n[:-7] in found, "Orphaned old checksum; inspect release")
            continue
        checksum = found.get(n + ".sha256")
        require(checksum is not None, "Orphaned old IPA; inspect release")
        match = re.fullmatch(r"SHA-256 checksum \(build ([1-9][0-9]*), run [1-9][0-9]*\)", checksum.get("label") or "")
        require(match is not None, "Unmanaged checksum; inspect release")
        old = int(match.group(1))
        suffix = pattern.fullmatch(n).group(1)
        require(old >= 108 and old < int(build) and (suffix is None or int(suffix) == old), "Invalid prior build")
        remove.extend([n + ".sha256", n])
    return remove

class MemoryRelease:
    """An isolated transport; operations record confirmed writes and can fail."""
    def __init__(self, assets=None, body="", readme="", fail=None):
        self.assets = copy.deepcopy(assets or {})
        self.body, self.readme = body, readme
        self.trace, self.fail = [], fail

    def step(self, action):
        self.trace.append(action)
        if self.fail == action:
            raise RuntimeError("Injected failure: " + action)

    def put(self, name, data, label, replace=False):
        self.step("upload:" + name)
        require(replace or name not in self.assets, "Asset already exists")
        self.assets[name] = file_record(data, label)

    def verify(self, name, data, label):
        self.step("verify:" + name)
        require(self.assets.get(name) == file_record(data, label), "Uploaded asset mismatch")

    def describe(self, value):
        self.step("release-description")
        self.body = value

    def update_readme(self, value):
        self.step("readme")
        self.readme = value

    def delete(self, name):
        self.step("delete:" + name)
        del self.assets[name]

def execute(store, name, files, description, readme, remove):
    """Transport-independent ordering. Never delete old IPA/checksum pairs
    before the new package, source aliases, description and README are verified.
    A production transport must verify each operation and handle partial writes.
    """
    require(name in files and name + ".sha256" in files, "Missing prepared pair")
    require(not set(files) & set(remove), "Cleanup overlaps new assets")
    require(name not in store.assets and name + ".sha256" not in store.assets, "Duplicate build")
    # Upload the new IPA first. Source URLs never point to an absent new IPA.
    store.put(name, *files[name])
    store.verify(name, *files[name])
    for source in SOURCES:
        if source in files:
            store.put(source, *files[source], replace=True)
            store.verify(source, *files[source])
    # The public updater selects a complete IPA/checksum pair, not a lone IPA.
    store.put(name + ".sha256", *files[name + ".sha256"])
    store.verify(name + ".sha256", *files[name + ".sha256"])
    store.describe(description)
    if readme is not None:
        store.update_readme(readme)
    # Recheck before cleanup. Earlier failures leave all old IPA pairs intact.
    for key, (data, label) in files.items():
        store.verify(key, data, label)
    require(store.body == description and (readme is None or store.readme == readme), "Publication metadata mismatch")
    for old in remove:
        store.delete(old)
    return store.trace

def fixture_assets(version, build, stable):
    old = str(int(build) - 1)
    name = f"GarlicTransfer-iOS-{version}-b{old}.ipa"
    result = {name: file_record(b"synthetic old IPA"),
              name + ".sha256": file_record(b"synthetic checksum", f"SHA-256 checksum (build {old}, run 1)")}
    if stable:
        for key in SOURCES:
            result[key] = file_record(b"synthetic old source")
    result["unrelated.txt"] = file_record(b"keep")
    return result

def rehearse(version, build, kind, files, plan, update_readme):
    name = plan["name"]
    # Test the actual proposed release against its existing asset metadata.
    current = plan["current"] or {}
    old = current.get("assets") or []
    require(len({a["name"] for a in old}) == len(old), "Ambiguous asset names")
    remove = old_asset_names(old, version, build, name)
    actual = MemoryRelease({a["name"]: {k: a.get(k) for k in ("size", "digest", "state", "label")} for a in old},
                           current.get("body") or "", plan["readme_original"])
    target_readme = plan["readme"] if update_readme else None
    actual_trace = execute(actual, name, files, plan["description"], target_readme, remove)
    # Always exercise a same-tag replacement, even before the first release.
    # Synthetic old content is never used in the real proposed changelog.
    synthetic_build = str(max(109, int(build)))
    synthetic_name = f"GarlicTransfer-iOS-{version}-b{synthetic_build}.ipa"
    synthetic = fixture_assets(version, synthetic_build, kind == "stable")
    old_description = history(version, str(int(synthetic_build) - 1), "Synthetic previous build")
    new_description = history(version, synthetic_build, "Synthetic replacement", old_description)
    sample_files = {synthetic_name: files[name], synthetic_name + ".sha256": files[name + ".sha256"]}
    sample_files.update({k: files[k] for k in SOURCES if k in files})
    # The transaction checks metadata identity independently of filename; use
    # the same bytes, but build a valid simulated checksum label.
    sample_files[synthetic_name + ".sha256"] = ((hashlib.sha256(sample_files[synthetic_name][0]).hexdigest() + "  " + synthetic_name + "\n").encode(),
                                                f"SHA-256 checksum (build {synthetic_build}, run 2)")
    old_names = old_asset_names([dict(a, name=n) for n, a in synthetic.items()], version, synthetic_build, synthetic_name)
    sample_readme = readme_with_history("Fixture README\n", version, new_description)
    success = MemoryRelease(synthetic, old_description, "Fixture README\n")
    trace = execute(success, synthetic_name, sample_files, new_description, sample_readme, old_names)
    require(all(k not in success.assets for k in old_names) and "unrelated.txt" in success.assets, "Cleanup scope mismatch")
    # Inject failure at each distinct pre-cleanup stage. The previous IPA and
    # checksum must remain, including when source or README updates fail.
    failures = 0
    for step in dict.fromkeys(trace):
        if step.startswith("delete:"):
            continue
        trial = MemoryRelease(synthetic, old_description, "Fixture README\n", fail=step)
        try:
            execute(trial, synthetic_name, sample_files, new_description, sample_readme, old_names)
        except RuntimeError:
            require(all(trial.assets.get(k) == synthetic[k] for k in old_names), "Previous package lost on failure")
            failures += 1
        else:
            raise ValueError("Failure injection did not fail")
    return {"planned_operations": actual_trace, "replacement_operations": trace,
            "old_assets_planned_for_removal": remove, "failure_cases": failures}

def tag_ref(repo, tag, fetch=gh):
    refs = fetch(f"repos/{repo}/git/matching-refs/tags/{tag}")
    require(isinstance(refs, list) and len(refs) < 100, "Incomplete tag reference list")
    exact = [r["object"] for r in refs if r["ref"] == "refs/tags/" + tag]
    require(len(exact) <= 1, "Ambiguous tag reference")
    if exact:
        require(exact[0].get("type") in ("tag", "commit") and
                re.fullmatch(r"[a-f0-9]{40}", exact[0].get("sha", "")), "Invalid tag reference")
        return {"type": exact[0]["type"], "sha": exact[0]["sha"]}
    return None

def asset_snapshot(assets):
    require(isinstance(assets, list) and len(assets) < 100, "Incomplete asset inventory")
    result = {}
    for asset in assets:
        name = asset["name"]
        require(re.fullmatch(r"[A-Za-z0-9_.-]{1,200}", name) and name not in result, "Unsupported or duplicate asset name")
        require(type(asset["id"]) is int and asset["id"] > 0, "Invalid asset ID")
        result[name] = {k: asset.get(k) for k in ("id", "size", "digest", "state", "label")}
    require(len({a["id"] for a in result.values()}) == len(result), "Duplicate asset ID")
    return result

def release_snapshot(repo, tag, current, fetch=gh):
    ref = tag_ref(repo, tag, fetch)
    if current is None:
        require(ref is None, "Tag already exists without a matching release")
        return {"release": None, "tag_ref": None, "assets": {}}
    require(ref is not None and type(current["id"]) is int and current["id"] > 0, "Existing release has no valid tag")
    exact = fetch(f"repos/{repo}/releases/{current['id']}")
    fields = ("id", "tag_name", "name", "body", "draft", "prerelease", "immutable", "target_commitish")
    require(all(exact.get(k) == current.get(k) for k in fields), "Release changed during preparation")
    assets = asset_snapshot(fetch(f"repos/{repo}/releases/{current['id']}/assets?per_page=100"))
    require(assets == asset_snapshot(current["assets"]), "Release assets changed during preparation")
    return {"release": {k: exact.get(k) for k in fields}, "tag_ref": ref, "assets": assets}

def main():
    repo, sha, run = (os.environ[k] for k in ("GITHUB_REPOSITORY", "GITHUB_SHA", "GITHUB_RUN_ID"))
    version, build, kind = (os.environ[k] for k in ("PUBLISH_VERSION", "PUBLISH_BUILD", "RELEASE_TYPE"))
    update = os.environ.get("UPDATE_README") == "true"
    notes = os.environ.get("RELEASE_NOTES", "")
    if version == "0.4.27" and not notes.strip():
        notes = Path("Scripts/release-notes-0.4.27.md").read_text(encoding="utf-8")
    plan = plan_release(repo, sha, kind, version, build, notes, update)
    ipa = Path("ipa") / plan["name"]
    files = package_files(ipa, version, build, run, repo, kind, Path("source/sideload-source.json") if kind == "stable" else None)
    results = rehearse(version, build, kind, files, plan, update)
    out = Path("publishing-rehearsal")
    out.mkdir(exist_ok=True)
    snapshot = release_snapshot(repo, plan["tag"], plan["current"])
    manifest = {"schema": 2, "rehearsal_only": True, "repository": repo, "source_sha": sha, "source_run_id": run,
                "update_readme": update, "release_snapshot": snapshot,
                "version": version, "build": build, "kind": kind, "tag": plan["tag"], "ipa": ipa.name,
                "sha256": digest(ipa), "size": ipa.stat().st_size, "readme_sha": plan["readme_sha"],
                "description_sha256": hashlib.sha256(plan["description"].encode()).hexdigest(),
                "readme_result_sha256": hashlib.sha256(plan["readme"].encode()).hexdigest(), **results}
    (out / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    (out / METADATA).write_bytes(update_metadata(manifest))
    (out / "release-description.md").write_text(plan["description"], encoding="utf-8")
    (out / "README.md").write_text(plan["readme"], encoding="utf-8")
    for key, (data, _) in files.items():
        if key != ipa.name:
            (out / key).write_bytes(data)
    summary = (f'# Prepared IPA - publishing rehearsal passed\n\nTag: {plan["tag"]}\n\nSource: {sha}\n\n'
               f'IPA: {ipa.name}\n\nSHA-256: {manifest["sha256"]}\n\n'
               f'Isolated replacement failure cases passed: {results["failure_cases"]}\n\n'
               'No release, tag, asset or README was modified. Install and test the exact IPA before approval.\n\n'
               + plan["description"])
    (out / "summary.md").write_text(summary, encoding="utf-8")
    with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8") as f:
        f.write(summary)

if __name__ == "__main__":
    main()
