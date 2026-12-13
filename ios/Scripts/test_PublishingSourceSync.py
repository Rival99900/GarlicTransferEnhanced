import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch
from PublishingSourceSync import Git, LEGACY_SYNC_BLOBS


class ReadmeSynchronizationTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        self.git = Git(self.root)
        self.git('init', '-b', 'main')
        self.git('config', 'user.name', 'Fixture')
        self.git('config', 'user.email', 'fixture@example.invalid')
        self.git('config', 'commit.gpgsign', 'false')
        # Temporary repositories must not spawn background maintenance that
        # races TemporaryDirectory cleanup on macOS.
        self.git("config", "maintenance.auto", "false")
        self.git("config", "maintenance.autoDetach", "false")
        self.git("config", "gc.auto", "0")
        self.git("config", "gc.autoDetach", "false")
        self.write('README.md', '> **Release status:** Old; text.\n\nKeep\n\n<!-- history -->\n')
        self.commit('base')
        self.git('checkout', '-b', 'release-candidate')
        self.write('README.md', '> **Release status:** New version.\n\nKeep\n\n<!-- history -->\n')
        self.write('app.txt', 'candidate')
        self.source = self.commit('candidate')
        self.git('checkout', 'main')
        self.write('README.md', '> **Release status:** Old, text.\n\nKeep\n\n<!-- history -->\nPublished history\n')
        self.write('main.txt', 'preserve')
        self.head = self.commit('main')

    def write(self, name, data):
        (self.root / name).write_text(data, encoding='utf-8')

    def commit(self, message):
        self.git('add', '.')
        self.git('commit', '-m', message)
        return self.git('rev-parse', 'HEAD').strip()

    def test_punctuation_conflict_preserves_history_and_both_trees(self):
        self.assertEqual(self.git.run('merge-tree', '--write-tree', self.head, self.source).returncode, 1)
        tree = self.git.merge(self.head, self.source).strip()
        self.assertEqual(self.git('show', tree + ':README.md'), '> **Release status:** New version.\n\nKeep\n\n<!-- history -->\nPublished history\n')
        self.assertEqual(self.git('show', tree + ':main.txt'), 'preserve')
        self.assertEqual(self.git('show', tree + ':app.txt'), 'candidate')
        self.assertEqual(self.git('rev-parse', 'HEAD').strip(), self.head)
        self.assertEqual(self.git.merge(self.head, self.source).strip(), tree)

    def test_substantive_main_status_change_stops(self):
        self.write('README.md', '> **Release status:** Different release.\n\nKeep\n\n<!-- history -->\nPublished history\n')
        head = self.commit('different release')
        with self.assertRaises(ValueError):
            self.git.merge(head, self.source)
        self.assertEqual(self.git('rev-parse', 'HEAD').strip(), head)

    def test_other_conflict_stops(self):
        self.write('app.txt', 'main conflict')
        head = self.commit('conflict')
        with self.assertRaises(ValueError):
            self.git.merge(head, self.source)
        self.assertEqual(self.git('rev-parse', 'HEAD').strip(), head)

    def test_already_clean_merge_unchanged(self):
        self.write('README.md', '> **Release status:** Old; text.\n\nKeep\n\n<!-- history -->\nPublished history\n')
        head = self.commit('restore punctuation')
        expected = self.git.checked('merge-tree', '--write-tree', head, self.source)
        self.assertEqual(self.git.merge(head, self.source), expected)

    def test_deleted_main_status_preserves_history_and_both_trees(self):
        self.write('README.md', 'Keep\n\n<!-- history -->\nPublished history\n')
        head = self.commit('remove obsolete status')
        self.assertEqual(self.git.run('merge-tree', '--write-tree', head, self.source).returncode, 1)
        tree = self.git.merge(head, self.source).strip()
        self.assertEqual(self.git('show', tree + ':README.md'), 'Keep\n\n<!-- history -->\nPublished history\n')
        self.assertEqual(self.git('show', tree + ':main.txt'), 'preserve')
        self.assertEqual(self.git('show', tree + ':app.txt'), 'candidate')
        self.assertEqual(self.git('rev-parse', 'HEAD').strip(), head)
        self.assertEqual(self.git.merge(head, self.source).strip(), tree)

    def test_deleted_status_with_other_conflict_stops(self):
        self.write('README.md', 'Keep\n\n<!-- history -->\nPublished history\n')
        self.write('app.txt', 'main conflict')
        head = self.commit('unrelated conflict')
        with self.assertRaises(ValueError):
            self.git.merge(head, self.source)

    def test_removed_status_with_changed_context_stops(self):
        self.write('README.md', 'Different\n\n<!-- history -->\nPublished history\n')
        head = self.commit('changed context')
        with self.assertRaises(ValueError):
            self.git.merge(head, self.source)

    def test_deleted_status_in_readme_with_other_nonconflicting_edits(self):
        self.git('checkout', '--orphan', 'layout-base')
        self.git('rm', '-rf', '.')
        self.write('README.md', '<p>links</p>\n\n> **Release status:** Old version.\n\n## Features\n\nFeature table\n\nQueue old\n\nHistory\n')
        self.commit('layout base')
        self.git('checkout', '-b', 'layout-candidate')
        self.write('README.md', '<p>links</p>\n\n> **Release status:** New version.\n\n## Features\n\nFeature table\n\nQueue new\n\nHistory\n')
        source = self.commit('layout candidate')
        self.git('checkout', 'layout-base')
        self.write('README.md', '<p>links</p>\n\n## Features\n\nFeature table\n\nQueue old\n\nHistory\nPublished release\n')
        head = self.commit('layout main')
        self.assertEqual(self.git.run('merge-tree', '--write-tree', head, source).returncode, 1)
        tree = self.git.merge(head, source).strip()
        self.assertEqual(self.git('show', tree + ':README.md'), '<p>links</p>\n\n## Features\n\nFeature table\n\nQueue new\n\nHistory\nPublished release\n')

    def test_legacy_independently_added_publishing_files_preserve_main_fixes(self):
        path = "Scripts/PublishingSourceSync.py"
        self.git('checkout', 'release-candidate')
        (self.root / "Scripts").mkdir()
        self.write(path, 'legacy helper\n')
        source = self.commit('legacy candidate helper')
        blob = self.git('rev-parse', source + ':' + path).strip()
        self.git('checkout', 'main')
        (self.root / "Scripts").mkdir(exist_ok=True)
        self.write(path, 'corrected helper\n')
        self.write('README.md', 'Keep\n\n<!-- history -->\nPublished history\n')
        head = self.commit('main publishing fix and removed status')
        self.assertEqual(self.git.run('merge-tree', '--write-tree', head, source).returncode, 1)
        with patch.dict(LEGACY_SYNC_BLOBS, {path: blob}, clear=True):
            tree = self.git.merge(head, source).strip()
            self.assertEqual(self.git('show', tree + ':' + path), 'corrected helper\n')
            self.assertEqual(self.git('show', tree + ':README.md'), 'Keep\n\n<!-- history -->\nPublished history\n')
            self.assertEqual(self.git.merge(head, source).strip(), tree)
        with patch.dict(LEGACY_SYNC_BLOBS, {path: '0' * 40}, clear=True):
            with self.assertRaises(ValueError):
                self.git.merge(head, source)
