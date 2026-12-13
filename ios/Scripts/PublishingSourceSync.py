#!/usr/bin/env python3
"""Narrow conflict resolution for the publication source integration."""
import os
import subprocess
import tempfile
import zipfile
from pathlib import Path

STATUS = "> **Release status:**"
# These exact publishing-only blobs were independently added on both
# branches before build 640. Keep the updated main infrastructure when
# integrating the already-signed legacy source, never application files.
LEGACY_SYNC_BLOBS = {
    "Scripts/PublishingSourceSync.py": "8111fcb038e7ccc0d2c238eee110eec79156e785",
    "Scripts/test_PublishingSourceSync.py": "3ec6192bea55145937a96ee91c24e9714131a308",
}


class Git:
    def __init__(self, cwd=None):
        self.cwd = cwd

    def run(self, *args, data=None, env=None):
        return subprocess.run(["git", *args], cwd=self.cwd, input=data,
                              env=env, capture_output=True, timeout=180)

    def checked(self, *args, data=None, env=None):
        result = self.run(*args, data=data, env=env)
        if result.returncode:
            # Do not print command output, which can include credentials.
            raise ValueError("Source synchronization stopped at git " + args[0])
        return result.stdout.decode("utf-8")

    def __call__(self, *args):
        if args[:2] == ("merge-tree", "--write-tree"):
            return self.merge(*args[2:])
        return self.checked(*args)

    def merge(self, head, source):
        result = self.run("merge-tree", "--write-tree", head, source)
        if result.returncode == 0:
            return result.stdout.decode("utf-8")
        if result.returncode != 1:
            raise ValueError("Source synchronization stopped at git merge-tree")
        base = self.checked("merge-base", head, source).strip()
        original, main, candidate = (self.checked("show", ref + ":README.md")
                                     for ref in (base, head, source))
        def status_line(text, allow_missing=False):
            lines = [line for line in text.splitlines(keepends=True) if line.startswith(STATUS)]
            if allow_missing and not lines:
                return None
            if len(lines) != 1:
                raise ValueError("README release-status conflict requires review")
            return lines[0]
        old, incoming = map(status_line, (original, candidate))
        current = status_line(main, allow_missing=True)
        deleted = current is None
        if deleted:
            # Main intentionally removed a standalone status paragraph. Only
            # accept that exact deletion in its original location, and keep
            # it deleted rather than resurrecting stale preparation notices.
            start = original.index(old)
            before = "".join(original[:start].splitlines(keepends=True)[-2:])
            tail = original[start + len(old):]
            after = "".join(tail.splitlines(keepends=True)[:3])
            if not (old != incoming and (start == 0 or original[:start].endswith("\n\n"))
                    and after.startswith("\n") and len(after) > 1
                    and main.count(before + after[1:]) == 1
                    and candidate.count(before + incoming + after) == 1):
                raise ValueError("README release-status conflict requires review")
            normalized = candidate.replace(incoming, old, 1)
            parent = source
        else:
            # Preserve the original narrow punctuation-only exception.
            if not (old != current and old.replace(";", ",") == current and incoming not in (old, current)):
                raise ValueError("Source synchronization stopped: unresolved merge conflict")
            normalized = main.replace(current, old, 1)
            parent = head
        blob = self.checked("hash-object", "-w", "--stdin", data=normalized.encode()).strip()
        with tempfile.TemporaryDirectory() as directory:
            env = dict(os.environ, GIT_INDEX_FILE=str(Path(directory) / "index"))
            self.checked("read-tree", parent, env=env)
            self.checked("update-index", "--cacheinfo", "100644," + blob + ",README.md", env=env)
            if deleted:
                for path, legacy in LEGACY_SYNC_BLOBS.items():
                    expected = "100644 blob " + legacy + "\t" + path
                    # Only an exact legacy candidate blob, absent at the
                    # merge base, can be superseded by main's regular file.
                    if self.checked("ls-tree", base, "--", path) or self.checked("ls-tree", source, "--", path).strip() != expected:
                        continue
                    entry = self.checked("ls-tree", head, "--", path).strip()
                    if entry.startswith("100644 blob ") and entry.endswith("\t" + path):
                        current_blob = entry.split()[2]
                        if current_blob != legacy:
                            self.checked("update-index", "--cacheinfo", "100644," + current_blob + "," + path, env=env)
            tree = self.checked("write-tree", env=env).strip()
        virtual = self.checked("-c", "user.name=GarlicTransfer release automation",
                               "-c", "user.email=41898282+github-actions[bot]@users.noreply.github.com",
                               "-c", "commit.gpgsign=false", "commit-tree", tree, "-p", parent,
                               "-m", "Normalize historical README status for merge").strip()
        result = self.run("merge-tree", "--write-tree", head, virtual) if deleted else self.run("merge-tree", "--write-tree", virtual, source)
        if result.returncode:
            raise ValueError("Source synchronization stopped: additional merge conflict requires review")
        merged = result.stdout.decode("utf-8").strip()
        if status_line(self.checked("show", merged + ":README.md"), allow_missing=deleted) != (None if deleted else incoming):
            raise ValueError("Merged release status does not match intended resolution")
        return merged + "\n"


def main():
    import PublishingPromotion as promotion
    git = Git()
    original_apply = promotion.apply_source_sync

    def plan(manifest, description, readme):
        # The original workflow checked out without persisted credentials.
        # Authenticate to the fixed GitHub host before fetching private refs.
        subprocess.run(["gh", "auth", "setup-git", "--hostname", "github.com"],
                       capture_output=True, check=True, timeout=30)
        shallow = ["--unshallow"] if git("rev-parse", "--is-shallow-repository").strip() == "true" else []
        git("fetch", "--no-tags", *shallow, "origin",
            "+refs/heads/main:refs/remotes/origin/main",
            "+refs/heads/release-candidate:refs/remotes/origin/release-candidate")
        head = git("rev-parse", "refs/remotes/origin/main").strip()
        candidate = git("rev-parse", "refs/remotes/origin/release-candidate").strip()
        return promotion.source_sync_plan(manifest, description, readme, head, candidate, git=git)

    promotion.live_source_plan = plan
    promotion.apply_source_sync = lambda merge: original_apply(merge, git=git)
    promotion.main()


if __name__ == "__main__":
    try:
        main()
    except (ValueError, KeyError, OSError, RuntimeError, subprocess.SubprocessError, zipfile.BadZipFile) as exc:
        raise SystemExit("Promotion stopped. No automatic retries. Inspect Actions and the release before explicitly resuming the same prepared run. " + (str(exc) if isinstance(exc, (ValueError, RuntimeError)) else type(exc).__name__)) from None
