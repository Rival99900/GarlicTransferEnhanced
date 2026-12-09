# Experimental Garlic Local Worker

Development builds that include a verified experimental payload, v1.7.5-local-ios3, select it by default unless the user has explicitly chosen the original helper. Public releases without the candidate continue to use the proven helper. Turn off the experimental option in Configure JB Worker → Local worker controls to revert; stop the existing helper before restarting. The regular server worker is not a drop-in replacement.

The build starts from the GPL-3.0 upstream local helper at commit dad7aa1d01efaa408ffa85910e44985a1c5a0b11, and applies selective shared-engine changes from garlic-worker v1.7.5 (6426841d58a53dae280b148c0b86b4afc3afb62e). The original local protocol, mutex, ports 9022–9024, account handling, shutdown and integrity checks remain. Server HTTP concurrency and routing are deliberately not ported.

Scripts/PrepareLocalHelper.py is the maintained patch set. Scripts/BuildLocalHelper.sh builds with pinned SDK v0.50, checks its SHA-256, runs upstream host tests, cross-compiles and generates a manifest and complete patched source archive. CI uploads both binary and source. The RC pipeline now rebuilds the pinned personal helper with a process-name-only change (`GarlicLocal.elf`) via `Scripts/BuildRenamedLocalHelper.sh`, including for RC stable preparation. It verifies the upstream revision, pinned SDK, host tests and generated binary manifest. Corresponding modified source is retained in the helper CI artifact. This is distinct from the experimental engine and volunteer payload. Hardware verification of the rebuilt helper remains separate from the successful cross-build. Manual stable/prerelease builds exclude the experimental engine. The development IPA uses the candidate only if explicitly selected.

The candidate greeting reports firmware via the SDK kernel_get_fw_version, or an empty field if unavailable. The iOS app preserves the manual fallback and validates reported versions against the configured limit. The greeting is not cryptographic attestation; no transfer pairing identity is inferred. First-time deployment without a running worker still requires the existing firmware confirmation.

CoW finalization now reports its failing stage, negative return code, original block count, block size, fs_ext and backup-header count through the existing local worker job status/log. No verification is bypassed; this is diagnostic instrumentation, not a proven fix for the 5.50 failure.

Test on disposable copies first: discover, verify reported firmware, decrypt, encrypt, resign, validate in-game, stop, revert to original helper. No hardware compatibility is claimed until verified.

## Experimental original CoW reuse

The candidate advertises `original_cow_reuse`. This explicit local-only path requires a linked original PS5 image and matching CoW geometry and protected source SFO. The new `original_cow_resize` capability permits existing game files to grow or shrink through native filesystem writes. It estimates available capacity after shrinking; if reporting is unavailable, native allocation and read-back checks still apply. It rejects system-file changes or different tree shape, writes the target account through the existing native metadata API, remounts for payload read-back and verifies geometry and protected metadata before returning a result. Originals remain untouched. The previous original-image experiment completed seven jobs on 5.50 with OFW load success reported by the tester. Variable-size edits still require hardware and in-game verification. It is not a replacement for generic encryption. Adding/removing paths and encryption without the original remain unsupported.

## Upstream synchronization

See [upstream worker maintenance](UPSTREAM_SYNC.md) for the read-only review workflow, compatibility gates and contribution plan. Upstream source changes are reviewed rather than automatically installed.
