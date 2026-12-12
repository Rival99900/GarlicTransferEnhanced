import unittest

from poc.dt_ppr_client import oracle_wait_seconds


# GarlicTransfer Enhanced 0.5.0: the key wait follows the app setting.
class OracleWaitTest(unittest.TestCase):
    def test_default_is_thirty_minutes_plus_margin(self):
        self.assertEqual(oracle_wait_seconds({}), 1860)

    def test_setting_is_used_and_bounded(self):
        self.assertEqual(oracle_wait_seconds({"GTE_ORACLE_WAIT_SECONDS": "600"}), 660)
        self.assertEqual(oracle_wait_seconds({"GTE_ORACLE_WAIT_SECONDS": "99999"}), 3660)
        self.assertEqual(oracle_wait_seconds({"GTE_ORACLE_WAIT_SECONDS": "5"}), 120)
        self.assertEqual(oracle_wait_seconds({"GTE_ORACLE_WAIT_SECONDS": "abc"}), 1860)


if __name__ == "__main__":
    unittest.main()
