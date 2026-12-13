#!/usr/bin/env python3
"""Promote the exact prepared IPA, or inspect the transaction with no writes.

The live workflow requires a separate owner-controlled gate and explicit
confirmation of the IPA digest. No blind retries or release/tag recreation.
An interrupted run may be explicitly resumed using the same preparation ID.
"""
import base64
import hashlib
import io
import json
import os
import re
import subprocess
import tempfile
import urllib.error
import urllib.parse
import urllib.request
import zipfile
from pathlib import Path

from IPADistribution import require
from PublishingPreview import VERSION, ENTRY, gh, public_ipa_name, readme_with_history
from PublishingRehearsal import SOURCES, asset_snapshot, file_record, old_asset_names, package_files, tag_ref
from UpdateSigning import METADATA, configured_keys, ipa_keys, metadata as update_metadata, verify as verify_update_signature

REPO = "jxz4y/GarlicTransfer-iOS"
MAX_IPA = 128 * 1024 * 1024
SHA = re.compile(r"[a-f0-9]{64}")
COMMIT = re.compile(r"[a-f0-9]{40}")
AUTO_SOURCE_SYNC = 1

def sha(data):
    return hashlib.sha256(data).hexdigest()

def numbered(value):
    return isinstance(value, str) and re.fullmatch(r"[1-9][0-9]{0,18}", value)

def verified_archive(artifact, limit, fetch_bytes):
    require(type(artifact["id"]) is int and artifact["id"] > 0 and artifact.get("expired") is False,
            "Prepared artifact missing or expired")
    require(type(artifact["size_in_bytes"]) is int and 0 < artifact["size_in_bytes"] <= limit,
            "Prepared artifact exceeds size limit")
    require(re.fullmatch(r"sha256:[a-f0-9]{64}", artifact.get("digest") or ""), "Missing artifact digest")
    data = fetch_bytes(artifact["id"])
    require(len(data) == artifact["size_in_bytes"] and "sha256:" + sha(data) == artifact["digest"],
            "Actions archive digest mismatch")
    result = {}
    with zipfile.ZipFile(io.BytesIO(data)) as z:
        require(0 < len(z.infolist()) <= 12, "Unexpected artifact archive entries")
        total = 0
        for item in z.infolist():
            total += item.file_size
            require(re.fullmatch(r"[A-Za-z0-9_.-]{1,200}", item.filename) and item.filename not in result
                    and not item.is_dir() and total <= limit, "Unsafe or oversized artifact archive")
            result[item.filename] = z.read(item)
    return result

def download_archive(artifact_id):
    # gh follows the authenticated artifact download redirect; no token is
    # placed in a URL or printed. The returned archive is checked by digest.
    return subprocess.run(["gh", "api", f"repos/{REPO}/actions/artifacts/{artifact_id}/zip"],
                          capture_output=True, check=True, timeout=120).stdout

def load_prepared(run_id, fetch=gh, fetch_bytes=download_archive):
    require(numbered(run_id), "Invalid prepared run ID")
    root = f"repos/{REPO}/actions/runs/{run_id}"
    run = fetch(root)
    require(str(run["id"]) == run_id and run.get("event") == "workflow_dispatch"
            and run.get("head_branch") in ("release-candidate", "release/public-candidate")
            and run.get("path") in (".github/workflows/ios.yml", ".github/workflows/ios.yml@" + run["head_branch"])
            and run.get("conclusion") == "success" and run.get("status") == "completed"
            and run.get("repository", {}).get("full_name", "").lower() == REPO.lower()
            and run.get("head_repository", {}).get("full_name", "").lower() == REPO.lower()
            and COMMIT.fullmatch(run.get("head_sha", "")), "Run is not a successful standalone preparation")
    jobs = fetch(root + "/jobs?filter=latest&per_page=100")
    require(jobs["total_count"] == len(jobs["jobs"]) < 100, "Incomplete run job list")
    for name in ("build", "publishing-rehearsal"):
        matches = [j for j in jobs["jobs"] if j["name"] == name]
        require(len(matches) == 1 and matches[0]["conclusion"] == "success", "Preparation or rehearsal did not pass")
    a = fetch(root + "/artifacts?per_page=100")
    require(a["total_count"] == len(a["artifacts"]) < 100, "Incomplete run artifact list")
    artifacts = {}
    for item in a["artifacts"]:
        require(item["name"] not in artifacts, "Ambiguous artifact names")
        artifacts[item["name"]] = item
    report = verified_archive(artifacts["publishing-rehearsal"], 2*1024*1024, fetch_bytes)
    m = json.loads(report["manifest.json"])
    require(m.get("schema") == 2 and m.get("rehearsal_only") is True
            and m.get("repository") == REPO and m.get("source_run_id") == run_id
            and m.get("source_sha") == run["head_sha"], "Preparation needs a new schema-2 rehearsal")
    version, build, kind = m["version"], m["build"], m["kind"]
    require(isinstance(version, str) and len(version) <= 29 and VERSION.fullmatch(version)
            and isinstance(build, str) and re.fullmatch(r"[1-9][0-9]{2,8}", build) and int(build) >= 108
            and kind in ("stable", "prerelease"), "Invalid prepared metadata")
    name = public_ipa_name(version, build, kind)
    tag_pattern = re.escape("v" + version) + (r"-beta\.[1-9][0-9]*" if kind == "prerelease" else "")
    require(m["ipa"] == name and re.fullmatch(tag_pattern, m["tag"]) and SHA.fullmatch(m["sha256"])
            and type(m["size"]) is int and 0 < m["size"] <= MAX_IPA
            and type(m["update_readme"]) is bool and COMMIT.fullmatch(m["readme_sha"])
            and m.get("failure_cases", 0) > 5, "Invalid rehearsal manifest")
    require(report.get(METADATA) == update_metadata(m), "Prepared update signing metadata mismatch")
    description, readme = report["release-description.md"], report["README.md"]
    require(sha(description) == m["description_sha256"] and sha(readme) == m["readme_result_sha256"],
            "Prepared changelog or README digest mismatch")
    description = description.decode("utf-8")
    readme = readme.decode("utf-8")
    require(description.startswith(f"## {m['tag']}\nLatest build: {build}\n")
            and description.rstrip().endswith(f"<!-- garlic-source:{m['source_sha']} -->")
            and ENTRY.search(description) and ENTRY.search(description).group(1) == build,
            "Prepared release history mismatch")
    package = verified_archive(artifacts[name[:-4]], MAX_IPA + 1024*1024, fetch_bytes)
    require(set(package) == {name}, "Unexpected IPA archive contents")
    ipa = package[name]
    require(len(ipa) == m["size"] and sha(ipa) == m["sha256"], "Prepared IPA digest mismatch")
    raw = artifacts[name]
    require(raw.get("expired") is False and raw["size_in_bytes"] == len(ipa)
            and raw["digest"] == "sha256:" + m["sha256"], "Raw IPA does not match rehearsed IPA")
    with tempfile.TemporaryDirectory() as rootdir:
        path = Path(rootdir) / name
        path.write_bytes(ipa)
        source = None
        if kind == "stable":
            source = Path(rootdir) / SOURCES[0]
            source.write_bytes(report[SOURCES[0]])
        files = package_files(path, version, build, run_id, REPO, kind, source)
    for n, (data, _) in files.items():
        if n != name:
            require(report.get(n) == data, "Prepared release asset bytes differ")
    return m, files, description, readme

def normalized(asset):
    return {k: ((asset.get(k) or None) if k == "label" else asset.get(k))
            for k in ("size", "digest", "state", "label")}

def exact_file(asset, file):
    return asset is not None and normalized(asset) == normalized(file_record(*file))

def matches_old(asset, old):
    return asset is not None and old is not None and asset["id"] == old["id"] and normalized(asset) == normalized(old)

class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None

class GitHubRelease:
    """Only this transport can write. All mutation URLs are fixed GitHub hosts."""
    def __init__(self, writable=False, fetch=gh):
        self.writable = writable
        self.fetch = fetch
        self.root = f"repos/{REPO}"
        self.release_id = None

    def releases(self):
        rows = self.fetch(self.root + "/releases?per_page=100")
        require(isinstance(rows, list) and len(rows) < 100, "Incomplete releases list")
        return rows

    def find(self, tag):
        if self.release_id is not None:
            exact = self.fetch(f"{self.root}/releases/{self.release_id}")
            require(exact["tag_name"] == tag, "Release ID changed")
            return exact
        rows = [r for r in self.releases() if r["tag_name"] == tag]
        require(len(rows) <= 1, "Ambiguous release")
        if not rows:
            self.release_id = None
            return None
        self.release_id = rows[0]["id"]
        require(type(self.release_id) is int and self.release_id > 0, "Invalid release ID")
        return self.fetch(f"{self.root}/releases/{self.release_id}")

    def assets(self):
        return asset_snapshot(self.fetch(f"{self.root}/releases/{self.release_id}/assets?per_page=100")) if self.release_id else {}

    def ref(self, tag):
        return tag_ref(REPO, tag, self.fetch)

    def readme(self):
        r = self.fetch(self.root + "/contents/README.md?ref=main")
        require(COMMIT.fullmatch(r["sha"]) and r.get("encoding") == "base64", "Invalid README")
        return r["sha"], base64.b64decode(r["content"]).decode("utf-8")

    def request(self, method, path, payload=None, raw=None, query=None, upload=False):
        require(self.writable, "Write attempted during read-only check")
        require(method in ("POST", "PATCH", "PUT", "DELETE"), "Invalid mutation")
        host = "uploads.github.com" if upload else "api.github.com"
        url = f"https://{host}/{self.root}/{path}"
        if query:
            url += "?" + urllib.parse.urlencode(query)
        data = raw if raw is not None else (json.dumps(payload).encode() if payload is not None else None)
        request = urllib.request.Request(url, data=data, method=method, headers={
            "Authorization": "Bearer " + os.environ["GH_TOKEN"],
            "Accept": "application/vnd.github+json",
            "X-GitHub-Api-Version": "2022-11-28",
            "Content-Type": "application/octet-stream" if raw is not None else "application/json",
            "User-Agent": "GarlicTransfer-Public-Promotion"})
        # Never follow redirects with a write token or automatically replay a
        # failed mutation. A later explicit resume reconciles remote state.
        try:
            with urllib.request.build_opener(NoRedirect()).open(request, timeout=120) as response:
                require(response.status in (200, 201, 204), "Unexpected mutation response")
                result = response.read(4*1024*1024 + 1)
                require(len(result) <= 4*1024*1024, "Mutation response too large")
                return json.loads(result) if result else None
        except urllib.error.HTTPError as e:
            raise RuntimeError(f"GitHub mutation returned HTTP {e.code}; inspect or explicitly resume the same preparation") from None

    def create_tag(self, tag, commit):
        self.request("POST", "git/refs", {"ref": "refs/tags/" + tag, "sha": commit})

    def create_release(self, tag, commit, name, body, pre):
        created = self.request("POST", "releases", {"tag_name": tag, "target_commitish": commit,
                     "name": name, "body": body, "draft": True, "prerelease": pre, "make_latest": "false"})
        require(type(created.get("id")) is int and created["id"] > 0
                and created["tag_name"] == tag and created["draft"] is True, "Invalid draft creation response")
        self.release_id = created["id"]

    def upload(self, name, file):
        data, label = file
        query = {"name": name}
        if label:
            query["label"] = label
        self.request("POST", f"releases/{self.release_id}/assets", raw=data, query=query, upload=True)

    def rename(self, asset, name):
        self.request("PATCH", f"releases/assets/{asset['id']}", {"name": name})

    def delete(self, asset):
        self.request("DELETE", f"releases/assets/{asset['id']}")

    def describe(self, name, body):
        self.request("PATCH", f"releases/{self.release_id}", {"name": name, "body": body})

    def write_readme(self, old_sha, text):
        self.request("PUT", "contents/README.md", {"message": "Update release history [skip ci]",
                     "content": base64.b64encode(text.encode()).decode(), "sha": old_sha, "branch": "main"})

    def publish(self, pre):
        self.request("PATCH", f"releases/{self.release_id}", {"draft": False, "prerelease": pre,
                     "make_latest": "false" if pre else "true"})

class Promotion:
    def __init__(self, transport, manifest, files, description, readme, signature=""):
        self.t, self.m, self.files, self.readme = transport, manifest, files, readme
        self.tag, self.name, self.run = manifest["tag"], manifest["ipa"], manifest["source_run_id"]
        self.pre = manifest["kind"] == "prerelease"
        self.old = manifest["release_snapshot"]
        self.baseline = self.old["assets"]
        self.title = self.tag
        self.body = description.rstrip() + f"\n\n<!-- garlic-promotion-run:{self.run} -->\n"
        if signature:
            self.body += f"<!-- garlic-update-signature:{signature} -->\n"
        self.ref = self.old["tag_ref"] or {"type": "commit", "sha": manifest["source_sha"]}
        self.remove = old_asset_names([dict(a, name=n) for n,a in self.baseline.items()],
                                      manifest["version"], manifest["build"], self.name)
        self.stage = {n: f"garlic-promotion-{self.run}-new-{n}" for n in SOURCES if n in files}
        self.backup = {n: f"garlic-promotion-{self.run}-old-{n}" for n in self.stage if n in self.baseline}
        require(not set(self.stage.values()) & set(self.baseline) and not set(self.backup.values()) & set(self.baseline),
                "Unfinished earlier promotion; review manually")

    def ready(self, release, assets, readme):
        return bool(release and release.get("body") == self.body and release.get("name") == self.title
                    and all(exact_file(assets.get(n), f) for n,f in self.files.items())
                    and (not self.m["update_readme"] or readme == self.readme))

    def state(self):
        release = self.t.find(self.tag)
        ref = self.t.ref(self.tag)
        assets = self.t.assets()
        readme_sha, readme = self.t.readme()
        old = self.old["release"]
        # Prevent promoting a stale stable version, even after an interruption.
        if not self.pre:
            version = tuple(map(int,self.m["version"].split(".")))
            for r in self.t.releases():
                tag = r["tag_name"]
                if not r.get("draft") and not r.get("prerelease") and tag.startswith("v") and VERSION.fullmatch(tag[1:]):
                    require(tuple(map(int,tag[1:].split("."))) <= version, "A newer stable release exists")
        require(ref == self.ref or (old is None and release is None and ref is None), "Tag reference changed")
        if old:
            require(release is not None and release["id"] == old["id"]
                    and not release["draft"] and not release.get("immutable")
                    and release["target_commitish"] == old["target_commitish"], "Existing release changed or is immutable")
            require((release.get("name"), release.get("body")) in
                    ((old.get("name"),old.get("body")), (self.title,self.body)), "Release notes changed since preparation")
        elif release:
            require(release.get("target_commitish") == self.m["source_sha"] and release.get("body") == self.body
                    and release.get("name") == self.title, "Unexpected release at prepared tag")
        if release:
            require(release["tag_name"] == self.tag and bool(release["prerelease"]) == self.pre, "Release type changed")
        require(not self.m["update_readme"] or readme_sha == self.m["readme_sha"] or readme == self.readme,
                "README changed since preparation; do not overwrite it")
        # Every asset must be either the exact snapshot asset, verified new
        # content, or a deterministic staging/backup alias from this run.
        allowed = set(self.baseline) | set(self.files) | set(self.stage.values()) | set(self.backup.values())
        require(set(assets) <= allowed, "Unexpected asset appeared; inspect release")
        stage_inverse = {v:k for k,v in self.stage.items()}
        backup_inverse = {v:k for k,v in self.backup.items()}
        for n,a in assets.items():
            if n in stage_inverse:
                ok = exact_file(a,self.files[stage_inverse[n]])
            elif n in backup_inverse:
                ok = matches_old(a,self.baseline[backup_inverse[n]])
            else:
                ok = matches_old(a,self.baseline.get(n)) or (n in self.files and exact_file(a,self.files[n]))
            require(ok, "Unexpected asset content or ID; inspect release")
        final = self.ready(release,assets,readme) and not release["draft"]
        for n,a in self.baseline.items():
            present = matches_old(assets.get(n),a) or (n in self.backup and matches_old(assets.get(self.backup[n]),a))
            require(present or (final and (n in self.remove or n in self.backup)), "Original asset missing before commit")
        return release,assets,readme_sha,readme

    def ensure_upload(self, name, file):
        assets = self.t.assets()
        if name not in assets:
            self.t.upload(name,file)
        require(exact_file(self.t.assets().get(name),file), "Upload not verified")

    def promote(self):
        release,assets,_,_ = self.state()
        if not release:
            if self.t.ref(self.tag) is None:
                self.t.create_tag(self.tag,self.m["source_sha"])
            require(self.t.ref(self.tag) == self.ref, "Tag creation not confirmed")
            self.t.create_release(self.tag,self.m["source_sha"],self.title,self.body,self.pre)
            release,assets,_,_ = self.state()
            require(release is not None and release["draft"], "Draft creation not confirmed")
        self.ensure_upload(self.name,self.files[self.name])
        for n,staged in self.stage.items():
            assets = self.t.assets()
            if exact_file(assets.get(n),self.files[n]):
                continue
            self.ensure_upload(staged,self.files[n])
            assets = self.t.assets()
            if n in assets:
                require(n in self.backup and matches_old(assets[n],self.baseline[n]) and self.backup[n] not in assets,
                        "Source alias changed")
                self.t.rename(assets[n],self.backup[n])
                assets = self.t.assets()
                require(n not in assets and matches_old(assets.get(self.backup[n]),self.baseline[n]),"Old source backup not confirmed")
            self.t.rename(assets[staged],n)
            require(exact_file(self.t.assets().get(n),self.files[n]),"Source alias replacement not verified")
        checksum = self.name + ".sha256"
        self.ensure_upload(checksum,self.files[checksum])
        release,_,readme_sha,readme = self.state()
        if (release.get("name"),release.get("body")) != (self.title,self.body):
            self.t.describe(self.title,self.body)
        # For first release, publish only after complete assets and notes.
        release,assets,readme_sha,readme = self.state()
        require(all(exact_file(assets.get(n),f) for n,f in self.files.items())
                and release.get("body") == self.body and release.get("name") == self.title, "New release incomplete")
        if release["draft"]:
            self.t.publish(self.pre)
        release,assets,readme_sha,readme = self.state()
        require(not release["draft"],"Publication not confirmed")
        if self.m["update_readme"] and readme != self.readme:
            require(readme_sha == self.m["readme_sha"],"README changed")
            self.t.write_readme(readme_sha,self.readme)
        release,assets,_,readme = self.state()
        require(not release["draft"] and self.ready(release,assets,readme),"Final verification failed; old IPA retained")
        # Delete only snapshot IDs. Re-read and verify the complete new release
        # before each irreversible removal. An interrupted cleanup can resume.
        cleanup = [(n,self.baseline[n]) for n in self.remove] + [(b,self.baseline[n]) for n,b in self.backup.items()]
        for n,old in cleanup:
            release,assets,_,readme = self.state()
            require(not release["draft"] and self.ready(release,assets,readme),"Release changed during cleanup")
            if n in assets:
                require(matches_old(assets[n],old),"Cleanup ID mismatch")
                self.t.delete(assets[n])
                require(n not in self.t.assets(),"Cleanup deletion not confirmed")
        release,assets,_,readme = self.state()
        require(self.ready(release,assets,readme) and not release["draft"]
                and not any(n in assets for n,_ in cleanup)
                and not any(n in assets for n in self.stage.values()),"Promotion incomplete")
        return release

def git_command(*args):
    result = subprocess.run(["git", *args], capture_output=True, timeout=180)
    require(result.returncode == 0, "Source synchronization stopped: Git operation failed or merge conflict")
    return result.stdout.decode("utf-8")


def source_sync_plan(manifest, description, prepared_readme, head, candidate, git=git_command):
    """Compute a clean merge of the signed source, without modifying any ref.

    A prior synchronization is recovered from its exact two-parent merge
    commit. The original rehearsed README must be the first parent's blob.
    This permits the managed history update to preserve both branches' docs
    without weakening the existing concurrent-README-change guard.
    """
    source = manifest["source_sha"]
    require(all(COMMIT.fullmatch(s) for s in (head, candidate, source)), "Invalid source ref")
    marker = "Integrate prepared GarlicTransfer source " + manifest["source_run_id"] + " " + source
    integrated = git("merge-base", source, head).strip() == source
    merge = None
    if integrated:
        matches = git("log", "--first-parent", "--format=%H", "--fixed-strings",
                      "--grep=" + marker, head).splitlines()
        if not matches:
            return manifest, prepared_readme, None
        require(len(matches) == 1, "Ambiguous source synchronization history")
        commit = matches[0]
        parents = git("show", "-s", "--format=%P", commit).split()
        require(len(parents) == 2 and parents[1] == source
                and git("show", "-s", "--format=%B", commit).strip() == marker,
                "Invalid source synchronization receipt")
        base = parents[0]
        tree = git("rev-parse", commit + "^{tree}").strip()
        require(git("merge-tree", "--write-tree", base, source).strip() == tree,
                "Source synchronization tree changed")
    else:
        require(git("merge-base", source, candidate).strip() == source,
                "Prepared source no longer belongs to release-candidate")
        base = head
        tree = git("merge-tree", "--write-tree", head, source).strip()
        require(COMMIT.fullmatch(tree), "Invalid source synchronization tree")
        merge = (head, source, tree, marker)
    require(git("rev-parse", base + ":README.md").strip() == manifest["readme_sha"],
            "README changed since preparation; do not overwrite it")
    merged_blob = git("rev-parse", tree + ":README.md").strip()
    require(COMMIT.fullmatch(merged_blob), "Invalid merged README")
    merged_readme = git("show", tree + ":README.md")
    require(len(merged_readme.encode("utf-8")) <= 2*1024*1024, "Merged README exceeds size limit")
    # The IPA signature binds source, build, run, size and digest, not the
    # README. Only the deterministic managed history is reapplied to the
    # cleanly merged README; the prepared release description stays exact.
    adjusted = dict(manifest, readme_sha=merged_blob)
    target = (readme_with_history(merged_readme, manifest["tag"][1:], description)
              if manifest["update_readme"] else merged_readme)
    return adjusted, target, merge


def apply_source_sync(merge, git=git_command):
    head, source, tree, marker = merge
    require(git("ls-remote", "--refs", "origin", "refs/heads/main").split()
            == [head, "refs/heads/main"], "Main changed during source synchronization")
    commit = git("-c", "user.name=GarlicTransfer release automation",
                 "-c", "user.email=41898282+github-actions[bot]@users.noreply.github.com",
                 "-c", "commit.gpgsign=false", "commit-tree", tree,
                 "-p", head, "-p", source, "-m", marker).strip()
    require(COMMIT.fullmatch(commit), "Invalid synchronization commit")
    # A non-forced fast-forward push preserves unrelated main history and
    # rejects a competing branch advance. Never retry an ambiguous push.
    git("push", "origin", commit + ":refs/heads/main")
    require(git("ls-remote", "--refs", "origin", "refs/heads/main").split()
            == [commit, "refs/heads/main"], "Source synchronization not confirmed")
    print("Prepared source synchronized to main")


def live_source_plan(manifest, description, readme):
    refs = ["+refs/heads/main:refs/remotes/origin/main",
            "+refs/heads/release-candidate:refs/remotes/origin/release-candidate"]
    shallow = ["--unshallow"] if git_command("rev-parse", "--is-shallow-repository").strip() == "true" else []
    git_command("fetch", "--no-tags", *shallow, "origin", *refs)
    head = git_command("rev-parse", "refs/remotes/origin/main").strip()
    candidate = git_command("rev-parse", "refs/remotes/origin/release-candidate").strip()
    return source_sync_plan(manifest, description, readme, head, candidate)


def main():
    require(os.environ["GITHUB_REPOSITORY"].lower() == REPO.lower(),"Wrong repository")
    run = os.environ["PREPARED_RUN"]
    m,files,description,readme = load_prepared(run)
    live = os.environ.get("PROMOTION_MODE") == "live"
    signature = os.environ.get("UPDATE_SIGNATURE", "")
    if live:
        require(os.environ.get("GITHUB_REF") == "refs/heads/main" and os.environ.get("PROMOTION_ENABLED") == "true"
                and os.environ.get("PROMOTION_CONFIRMATION") == "PUBLISH " + m["sha256"],
                "Live publishing locked or exact IPA confirmation missing")
        head = os.environ["GITHUB_SHA"]
        require(COMMIT.fullmatch(head),"Invalid main source")
    if live or signature:
        verify_update_signature(m, signature, configured_keys() & ipa_keys(files[m["ipa"]][0]))
    store = GitHubRelease(writable=live)
    if live:
        adjusted, target, merge = live_source_plan(m, description, readme)
        if merge:
            # Validate the existing release/tag/assets/README before the
            # first write. The exact IPA and signature were checked above.
            Promotion(store,m,files,description,readme,signature).state()
            subprocess.run(["gh", "auth", "setup-git", "--hostname", "github.com"],
                           capture_output=True, check=True, timeout=30)
            apply_source_sync(merge)
        m, readme = adjusted, target
        comparison = gh(f"repos/{REPO}/compare/{m['source_sha']}...main")
        require(comparison["status"] in ("ahead","identical"), "Prepared source must be contained in main")
    transaction = Promotion(store,m,files,description,readme,signature)
    transaction.state()
    if live:
        transaction.promote()
        status = "Public promotion verified"
    else:
        status = "Promotion preflight passed - no writes" + (" (signature verified)" if signature else " (unsigned rehearsal)")
    if not live and signature:
        # Machine-readable evidence for the exact successful signed check.
        # This is public metadata only and is never a live approval.
        check_run = os.environ["GITHUB_RUN_ID"]
        require(numbered(check_run) and check_run != run, "Invalid signed check run")
        receipt = {"schema": 1, "repository": REPO, "check_run": check_run,
                   "prepared_run": run, "source": m["source_sha"],
                   "ipa_sha256": m["sha256"], "signature": signature,
                   "result": "signed-read-only-passed"}
        Path("promotion-preflight.json").write_text(
            json.dumps(receipt, sort_keys=True, separators=(",", ":")) + "\n", encoding="utf-8")
    with open(os.environ["GITHUB_STEP_SUMMARY"],"a",encoding="utf-8") as f:
        f.write(f"# {status}\n\nTag: {m['tag']}\n\nPrepared run: {run}\n\nIPA: {m['ipa']}\n\nSHA-256: {m['sha256']}\n\n")
    print(status)

if __name__ == "__main__":
    try:
        main()
    except (ValueError, KeyError, OSError, RuntimeError, subprocess.SubprocessError, zipfile.BadZipFile) as exc:
        raise SystemExit("Promotion stopped. No automatic retries. Inspect Actions and the release before explicitly resuming the same prepared run. " + (str(exc) if isinstance(exc,(ValueError,RuntimeError)) else type(exc).__name__)) from None
