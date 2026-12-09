import unittest
from PublishingRehearsal import execute, file_record, fixture_assets, MemoryRelease, old_asset_names, rehearse
from PublishingPreview import plan_release
import base64

class PublishingRehearsalTests(unittest.TestCase):
    def setUp(self):
        self.name = "GarlicTransfer-iOS-0.4.23.ipa"
        self.old = fixture_assets("0.4.23", "379", True)
        self.files = {self.name: (b"new IPA", None),
                      self.name + ".sha256": (b"new checksum", "SHA-256 checksum (build 379, run 2)"),
                      "sideload-source.json": (b"new source", None),
                      "altstore-source.json": (b"new source", None)}

    def test_retention_after_verification(self):
        remove = old_asset_names([dict(a, name=n) for n, a in self.old.items()], "0.4.23", "379", self.name)
        store = MemoryRelease(self.old)
        trace = execute(store, self.name, self.files, "new description", "new readme", remove)
        self.assertEqual(set(store.assets), set(self.files) | {"unrelated.txt"})
        self.assertGreater(trace.index("delete:" + remove[0]), trace.index("readme"))
        self.assertEqual(store.assets["unrelated.txt"], self.old["unrelated.txt"])

    def test_failure_retains_previous_package(self):
        remove = old_asset_names([dict(a, name=n) for n, a in self.old.items()], "0.4.23", "379", self.name)
        for fail in ("upload:" + self.name, "verify:sideload-source.json", "release-description", "readme"):
            store = MemoryRelease(self.old, fail=fail)
            with self.assertRaises(RuntimeError):
                execute(store, self.name, self.files, "description", "readme", remove)
            self.assertTrue(all(store.assets[n] == self.old[n] for n in remove))

    def test_reject_duplicate_and_orphan(self):
        rows = [dict(a, name=n) for n, a in self.old.items()]
        with self.assertRaises(ValueError):
            old_asset_names(rows, "0.4.23", "378", "GarlicTransfer-iOS-0.4.23-b378.ipa")
        with self.assertRaises(ValueError):
            old_asset_names([a for a in rows if not a["name"].endswith(".sha256")], "0.4.23", "379", self.name)
        for name in (self.name, self.name + ".sha256"):
            with self.assertRaisesRegex(ValueError, "Duplicate target asset"):
                old_asset_names(rows + [{"name": name}], "0.4.23", "379", self.name)

    def test_readonly_plan_and_rehearsal(self):
        def fetch(path):
            if "/releases?" in path:
                return []
            if "/contents/README.md?" in path:
                return {"content": base64.b64encode(b"# App\n").decode(), "sha": "b"*40}
            raise AssertionError(path)
        plan = plan_release("jxz4y/GarlicTransfer-iOS", "a"*40, "stable", "0.4.23", "379", "New", True, fetch=fetch)
        self.assertEqual(plan["name"], self.name)
        result = rehearse("0.4.23", "379", "stable", self.files, plan, True)
        self.assertGreater(result["failure_cases"], 5)
        self.assertEqual(result["old_assets_planned_for_removal"], [])
        self.assertIn("### Build 379 - Initial release", plan["readme"])

    def test_beta_readme_does_not_replace_stable(self):
        from PublishingPreview import history, readme_with_history
        stable = readme_with_history("# App\n", "0.4.23", history("0.4.23", "378", "Stable"))
        beta = readme_with_history(stable, "0.4.23-beta.1", history("0.4.23-beta.1", "379", "Beta"))
        self.assertIn("## v0.4.23\n", beta)
        self.assertIn("## v0.4.23-beta.1\n", beta)

    def test_lower_stable_version_rejected(self):
        def fetch(path):
            return [{"tag_name": "v0.4.24", "draft": False, "prerelease": False}]
        with self.assertRaises(ValueError):
            plan_release("jxz4y/GarlicTransfer-iOS", "a"*40, "stable", "0.4.23", "379", "New", True, fetch=fetch)
