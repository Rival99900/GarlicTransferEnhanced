import unittest

from poc.dt_console_manifest import ready_file_name


class SaveFileNameTests(unittest.TestCase):
    """GarlicTransfer Enhanced: game-chosen PS4 save names with any short suffix."""

    def test_unusual_save_names_are_accepted(self):
        for name in ("SAVE.DAT", "SLOT.1", "Profile.data", "save 1.sav", "GAME_SAVE-02.sdat", "SAVEDATA00", "sdimg_x"):
            self.assertTrue(ready_file_name(name), name)

    def test_files_that_are_not_saves_stay_out(self):
        for name in ("readme.md", "cover.png", "notes.txt", "save.json", "old.bak", "part.tmp", ".hidden", "a/b", "x.verylongsuffix"):
            self.assertFalse(ready_file_name(name), name)


if __name__ == "__main__":
    unittest.main()
