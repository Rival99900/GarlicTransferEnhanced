import base64
import io
import os
import shutil
import subprocess
import unittest
import zipfile
from unittest.mock import patch

import PublishingPromotion
from UpdateSigning import ipa_keys, metadata, public_keys, verify

# Public material from a disposable test-only key. The private key was discarded.
KEY = b"MCowBQYDK2VwAyEAqpvzkqhIrvOXNwhSNGJiwNsWH4sRsUiZTRLMfq2XLuU="
SIGNATURE = "pDLKax/ZqELCA9vaM2V1Dlw7rszYAWp8MpdEiYdZEBJlhshMGlnnCgbfvTJbtJhGn0kG8KxgIRVfQTcgzm0vBg=="
MANIFEST = dict(repository="jxz4y/GarlicTransfer-iOS", tag="v0.4.23", version="0.4.23", build="503",
                source_run_id="42", source_sha="b" * 40, ipa="GarlicTransfer-iOS-0.4.23.ipa", size=1024,
                sha256="a" * 64)
OPENSSL3 = shutil.which("openssl") and subprocess.run(["openssl", "version"], capture_output=True).stdout.startswith(b"OpenSSL 3.")


class UpdateSigningTests(unittest.TestCase):
    def test_extract_only_valid_pinned_keys(self):
        archive = io.BytesIO()
        with zipfile.ZipFile(archive, "w") as output:
            output.writestr("Payload/App.app/UpdateSigningKeys.txt", KEY + b"\n")
        self.assertEqual(ipa_keys(archive.getvalue()), {base64.b64decode(KEY)})
        with self.assertRaises(ValueError):
            public_keys(KEY + b"\n" + KEY)
        with self.assertRaises(ValueError):
            public_keys(base64.b64encode(b"x" * 44))

    @unittest.skipUnless(OPENSSL3, "OpenSSL 3 required")
    def test_signature_binds_exact_ipa_and_release_metadata(self):
        keys = public_keys(KEY)
        verify(MANIFEST, SIGNATURE, keys)
        for field, changed in (("repository", "example/Other"), ("tag", "v0.4.23-beta.1"), ("version", "0.4.24"),
                               ("build", "504"), ("source_run_id", "43"), ("source_sha", "c" * 40),
                               ("ipa", "other.ipa"), ("size", 1025), ("sha256", "d" * 64)):
            with self.subTest(field=field), self.assertRaises(ValueError):
                verify(dict(MANIFEST, **{field: changed}), SIGNATURE, keys)
        with self.assertRaises(ValueError):
            verify(MANIFEST, SIGNATURE, set())
        with self.assertRaises(ValueError):
            metadata(dict(MANIFEST, tag="v0.4.23\ninjected"))

    def test_live_promotion_cannot_open_write_transport_without_signature(self):
        env = {"GITHUB_REPOSITORY": MANIFEST["repository"], "PREPARED_RUN": "42", "PROMOTION_MODE": "live",
               "GITHUB_REF": "refs/heads/main", "PROMOTION_ENABLED": "true", "GITHUB_SHA": "e" * 40,
               "PROMOTION_CONFIRMATION": "PUBLISH " + MANIFEST["sha256"]}
        with patch.dict(os.environ, env, clear=True), \
             patch.object(PublishingPromotion, "load_prepared", return_value=(MANIFEST, {MANIFEST["ipa"]: (b"IPA", None)}, "", "")), \
             patch.object(PublishingPromotion, "gh", return_value={"status": "ahead"}), \
             patch.object(PublishingPromotion, "configured_keys", return_value=public_keys(KEY)), \
             patch.object(PublishingPromotion, "ipa_keys", return_value=public_keys(KEY)), \
             patch.object(PublishingPromotion, "GitHubRelease") as transport:
            with self.assertRaisesRegex(ValueError, "signature"):
                PublishingPromotion.main()
            transport.assert_not_called()
