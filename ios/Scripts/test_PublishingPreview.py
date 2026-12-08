import unittest
from PublishingPreview import validate, history, simulate_history, readme_with_history, START, END

class PublishingPreviewTests(unittest.TestCase):
    def test_newest_first(self):
        first = history("0.4.23", "367", "Initial features")
        second = history("0.4.23", "368", "Fixed grouping", first)
        self.assertIn("### Build 367 - Initial release", second)
        self.assertLess(second.index("### Build 368"), second.index("### Build 367"))
        self.assertIn("Latest build: 368", second)
        for build in ("367", "368"):
            with self.assertRaises(ValueError):
                history("0.4.23", build, "Duplicate", second)

    def test_simulated_history(self):
        result = simulate_history("0.4.23", "373", "Sample final change")
        self.assertLess(result.index("### Build 373"), result.index("### Build 372"))
        self.assertLess(result.index("### Build 372"), result.index("### Build 371 - Initial release"))
        self.assertNotIn("— Initial release", result)
        with self.assertRaises(ValueError):
            simulate_history("0.4.23", "109", "")
        old = "## v0.4.23\nLatest build: 371\n\n### Build 371 — Initial release\n- Old"
        self.assertIn("### Build 371 - Initial release", history("0.4.23", "372", "New", old))

    def test_readme_preservation(self):
        original = "# App\n\nInstructions\n"
        first = history("0.4.23", "367", "Initial")
        readme = readme_with_history(original, "0.4.23", first)
        second = history("0.4.23", "368", "Fixed", first)
        updated = readme_with_history(readme, "0.4.23", second)
        self.assertTrue(updated.startswith(original.rstrip()))
        self.assertEqual(updated.count("### Build 367"), 1)
        self.assertEqual(updated.count(START), 1)
        self.assertEqual(updated.count(END), 1)
        newer = readme_with_history(updated, "0.4.24", history("0.4.24", "369", "Next"))
        self.assertIn("## v0.4.23", newer)

    def test_validation(self):
        validate("0.4.23", "369", "Good")
        for version, build, notes in [("00.4.23","369",""),("0.4.23","107",""),("0.4.23","0369",""),("0.4.23","369","<!-- bad -->")]:
            with self.assertRaises(ValueError):
                validate(version, build, notes)
