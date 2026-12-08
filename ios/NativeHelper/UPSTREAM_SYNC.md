# Upstream worker maintenance

GarlicSaves remains the default hosted processing backend. The local JB helper
remains a separate, explicitly selected backend using the upstream local
protocol. The hosted worker binary is not a drop-in local worker and the
hosted API is not an offline replacement. Transfer Oracle selection remains
independent. Never silently upload local inputs to a remote service.

## Current review — 2026-12-06

- Local source: earthonion/GarlicTransfer pinned at
  dad7aa1d01efaa408ffa85910e44985a1c5a0b11 (see actual pin in build script).
- Reviewed upstream local repository main: a5dc57f9498accee18c46b191b9ce259cd1c23ad.
  The 60 tracked blobs in poc/local_worker match the pinned tree exactly.
- Shared-engine reference: earthonion/garlic-worker v1.7.5,
  6426841d58a53dae280b148c0b86b4afc3afb62e, also current upstream main.
  Selected thread-local isolation fixes are already ported. HTTP worker
  concurrency and hosted routing are not part of the local protocol.
- Experimental helper v1.7.5-local-ios3 retains original-image CoW reuse,
  native existing-file resize, detailed failure diagnostics and remount
  verification. The earlier unchanged seven-save round trip and OFW load
  were tester-reported successes on 5.50. Modified/variable-size hardware
  success remains unverified. Added/deleted paths, arbitrary decrypted
  inputs without a linked original, and local transfer Oracle on 5.50 remain
  separate outstanding issues.

## Review workflow

Run **Review upstream Garlic worker** manually from Actions, or execute
`python3 Scripts/ReviewUpstreamWorker.py` from a local checkout with Git and
network access. It reads the actual source pins, checks provenance/baseline
consistency, compares relevant Git trees, and reports changed paths. The job
does not compile, install, deploy, modify code, move pins, or publish an IPA.
A report with changed paths is a request for manual review, not approval.

## Integration gates

1. Compare changed files and upstream release notes; identify shared save
   engine fixes versus server transport, routing, authentication and local
   lifecycle changes. Keep the current local protocol and serialization.
2. Review the smallest applicable patch on a candidate branch. Preserve the
   known baseline payload, pinned SDK, license, source archive, integrity
   checks, original input retention and no-silent-fallback policy.
3. Run native host regressions, Swift tests, SDK cross-build and IPA
   verification. Use disposable hardware saves to verify local decrypt,
   resign, unchanged encrypt, same-size and resized edits, rejected
   system-file edits, capacity failures, remote Oracle upload and in-game
   read-back. Record exact helper, app build, console firmware and evidence.
4. Share a minimal reproducible patch and sanitized test results with
   upstream maintainers, not user saves, account identifiers, raw logs or
   credentials. Original-image reuse requires explicit capability negotiation
   and validation. Propose shared upstream local support only after evidence.
5. Change source pins and helper version deliberately only after review;
   retain baseline rollback and experimental gating. No automatic upstream
   code or payload updates.

Long-term goal: a maintained upstream save engine and compatible local mode,
with GarlicTransfer iOS responsible for UI, queue, local library and transport
integration. No upstream maintainer acceptance or new compatibility is
implied by this plan.

## Official volunteer worker integration

The iOS contribution screen downloads the unmodified PS5 release asset from upstream on explicit consent. It uses a separately reviewed version, size and SHA-256 pin in `Sources/GarlicCore/VolunteerWorker.swift`, not the personal helper manifest. Update that pin after reviewing official releases and retest; do not rebuild or substitute the hosted worker. See [volunteer worker controls](VOLUNTEER_WORKER.md).
