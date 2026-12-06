# GarlicTransfer iOS — Development Instructions

## Primary Objective

Prepare GarlicTransfer iOS for a stable public release while preserving existing functionality, protocol compatibility, and user save integrity.

## Development Priorities

1. Save integrity and corruption prevention.
2. Stability and reliability.
3. Security and privacy.
4. Compatibility with the original GarlicTransfer implementation.
5. Performance.
6. Maintainability.
7. New features only after release blockers are resolved.

## Mandatory Rules

- Never sacrifice save integrity for performance.
- Never silently discard original saves.
- Never report a successful transfer without sufficient verification.
- Never automatically repeat a submission when its previous outcome is unknown.
- Never remove existing functionality simply to resolve a bug.
- Never change established protocol behavior without verifying upstream compatibility.
- Never expose credentials, account information, or private user data.
- Never publish a public release without explicit approval.
- Avoid unnecessary dependencies and large rewrites.
- Preserve backward compatibility with existing installations and stored data.
- Treat experimental functionality as experimental until verified on hardware.

## Bug-Fixing Workflow

For each issue:

1. Inspect the current implementation.
2. Identify the root cause.
3. Determine affected components.
4. Identify regression risks.
5. Implement the smallest reliable fix.
6. Add appropriate automated regression tests.
7. Run available tests.
8. Review the complete diff.
9. Document modifications and remaining limitations.

## Testing Requirements

- Verify normal operation and failure scenarios.
- Test cancellation, interruptions, invalid inputs, and network failures.
- Verify checksum and save validation behavior.
- Preserve original files during all tests.
- Distinguish automated test results from physical hardware results.
- Never claim a test passed unless it was actually executed or verified through CI.

## GitHub Workflow

- Keep changes isolated in development or fix branches.
- Use descriptive commits.
- Keep unrelated changes out of the same patch.
- Do not merge into main without approval.
- Do not create or publish public releases without approval.
- Maintain the public release checklist.

## Release Requirements

A successful compilation alone does not establish release readiness.

The release candidate must pass automated tests, native iOS compilation, save integrity checks, and physical PS5 testing.

The exact IPA intended for public distribution must be tested before publication.
