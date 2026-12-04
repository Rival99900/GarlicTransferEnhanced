"""A refused saved pairing must be reported so the app can forget it."""
import unittest

from poc.dt_backend import approval_rejection, uses_stored_pairing

STORED = {"approvalPrefixPath": "/data/pairings/A1B2C3D4E5F6-14220000/pairing-prefix.bin"}


class StoredPairingTests(unittest.TestCase):
    def test_saved_pairing_alone_is_detected(self):
        self.assertTrue(uses_stored_pairing(STORED))
        self.assertFalse(uses_stored_pairing({**STORED, "accountId": "1234"}))
        self.assertFalse(uses_stored_pairing({"accountId": "1234"}))
        self.assertFalse(uses_stored_pairing({}))

    def test_wrong_user_with_saved_pairing_asks_to_pair_again(self):
        message, refused = approval_rejection(0x11, b"p" * 32, STORED)
        self.assertTrue(refused)
        self.assertIn("result 0x11", message)
        self.assertIn("pair this PS5 again", message)

    def test_other_refusals_of_a_saved_pairing_are_reported(self):
        message, refused = approval_rejection(0x21, b"p" * 32, STORED)
        self.assertTrue(refused)
        self.assertIn("saved pairing was not accepted", message)

    def test_account_id_refusal_keeps_the_pairing(self):
        message, refused = approval_rejection(0x11, b"p" * 32, {**STORED, "accountId": "1234"})
        self.assertFalse(refused)
        self.assertIn("account ID", message)

    def test_legacy_template_refusal(self):
        message, refused = approval_rejection(0x11, None, {})
        self.assertFalse(refused)
        self.assertIn("captured template", message)


if __name__ == "__main__":
    unittest.main()
