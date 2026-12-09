"""Canonical public update metadata and OpenSSL Ed25519 verification."""
import base64
import io
import re
import subprocess
import tempfile
import zipfile
from pathlib import Path

from IPADistribution import BUNDLE, require

KEYS = Path("App/Resources/UpdateSigningKeys.txt")
METADATA = "update-signing.txt"
ED25519_PREFIX = bytes.fromhex("302a300506032b6570032100")


def metadata(manifest):
    fields = ("garlictransfer-ios-update-v1", manifest["repository"], BUNDLE, manifest["tag"],
              manifest["version"], manifest["build"], manifest["source_run_id"], manifest["source_sha"],
              manifest["ipa"], str(manifest["size"]), manifest["sha256"])
    require(all(re.fullmatch(r"[A-Za-z0-9_./-]+", v) for v in fields), "Invalid update signing metadata")
    return ("\n".join(fields) + "\n").encode("ascii")


def public_keys(data):
    lines = data.splitlines()
    require(1 <= len(lines) <= 4, "Expected one to four pinned Ed25519 public keys")
    keys = set()
    for line in lines:
        require(re.fullmatch(rb"[A-Za-z0-9+/]{59}=", line), "Invalid Ed25519 public key encoding")
        key = base64.b64decode(line, validate=True)
        require(key.startswith(ED25519_PREFIX) and base64.b64encode(key) == line and key not in keys,
                "Invalid or duplicate Ed25519 public key")
        keys.add(key)
    return keys


def configured_keys():
    require(KEYS.is_file() and KEYS.stat().st_size <= 256, "Missing or oversized update signing pins")
    return public_keys(KEYS.read_bytes())


def ipa_keys(ipa):
    with zipfile.ZipFile(io.BytesIO(ipa)) as archive:
        pins = [v for v in archive.infolist() if re.fullmatch(r"Payload/[^/]+\.app/UpdateSigningKeys\.txt", v.filename)]
        require(len(pins) == 1 and pins[0].file_size <= 256, "Prepared IPA needs embedded update signing pins")
        return public_keys(archive.read(pins[0]))


def verify(manifest, signature, keys):
    require(re.fullmatch(r"[A-Za-z0-9+/]{86}==", signature), "Missing or invalid Ed25519 signature")
    raw = base64.b64decode(signature, validate=True)
    require(base64.b64encode(raw).decode("ascii") == signature, "Invalid Ed25519 signature encoding")
    with tempfile.TemporaryDirectory(prefix="garlic-update-signing-") as directory:
        message, sig, key = (Path(directory) / name for name in ("metadata", "signature", "public.der"))
        message.write_bytes(metadata(manifest))
        sig.write_bytes(raw)
        for candidate in keys:
            key.write_bytes(candidate)
            result = subprocess.run(["openssl", "pkeyutl", "-verify", "-pubin", "-keyform", "DER", "-inkey", key,
                                     "-rawin", "-in", message, "-sigfile", sig],
                                    capture_output=True, timeout=10)
            if result.returncode == 0:
                return
    raise ValueError("Signature does not verify with a public key pinned by both the source and the IPA")
