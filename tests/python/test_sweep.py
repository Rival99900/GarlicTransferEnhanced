"""GarlicTransfer Enhanced 0.5.0: the address-by-address PS5 search."""
import socket
import threading
import unittest

from poc.dt_discovery import SRCH
from poc.dt_sweep import MAX_TARGETS, sweep, sweep_targets


class SweepTargetTests(unittest.TestCase):
    def test_a_24_lists_every_other_host(self):
        targets = sweep_targets("192.168.1.20", "255.255.255.0")
        self.assertEqual(len(targets), 253)
        self.assertNotIn("192.168.1.20", targets)
        self.assertEqual(targets[0], "192.168.1.1")
        self.assertEqual(targets[-1], "192.168.1.254")

    def test_a_larger_network_is_limited_to_the_pcs_24(self):
        targets = sweep_targets("10.4.7.9", "255.255.0.0")
        self.assertTrue(all(target.startswith("10.4.7.") for target in targets))
        self.assertLessEqual(len(targets), MAX_TARGETS)

    def test_a_small_network_and_a_bad_mask(self):
        self.assertEqual(sweep_targets("192.168.1.2", "255.255.255.252"), ["192.168.1.1"])
        self.assertEqual(sweep_targets("192.168.1.2", "nonsense"), [])


class SweepTests(unittest.TestCase):
    def test_a_ps5_that_ignores_broadcasts_answers_its_own_address(self):
        server = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        try:
            server.bind(("127.0.0.7", 0))
        except OSError:
            self.skipTest("127.0.0.7 is not a local address here")
        port = server.getsockname()[1]
        server.settimeout(5)

        def answer():
            try:
                data, address = server.recvfrom(4096)
            except OSError:
                return
            if data == SRCH:
                server.sendto(b"HTTP/1.1 200 Ok\nhost-id:ABCDEF012345\nhost-type:PS5\nhost-name:Living room\n"
                              b"host-request-port:997\nsystem-version:12345678\n", address)

        thread = threading.Thread(target=answer, daemon=True)
        thread.start()
        try:
            consoles = sweep([("127.0.0.1", "255.255.255.0")], timeout=1.5, port=port, pace=0)
        finally:
            thread.join(2)
            server.close()
        self.assertEqual([(c["host"], c["hostId"], c["name"]) for c in consoles], [("127.0.0.7", "ABCDEF012345", "Living room")])


if __name__ == "__main__":
    unittest.main()
