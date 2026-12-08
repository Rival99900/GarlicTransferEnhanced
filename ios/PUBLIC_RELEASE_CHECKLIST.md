# Public alpha release checklist

The source repository is a standalone iOS contribution for upstream review. Historical private development data and builds must not be copied into the public project.

## Public source gate

- [x] Clean source-only migration to a new repository, without the old development commit history, tags or releases.
- [x] Remove obsolete databases and block database and credential files from the build source and IPA.
- [x] Review current text files using targeted credential and personal-data pattern checks.
- [x] Inspect bundled image metadata, font attribution and embedded ZIP test fixtures.
- [x] Replace realistic account and job identifier examples with explicitly synthetic values.
- [x] Preserve the GPL-3.0 license, upstream source attribution and third-party notices.
- [x] Exclude bundled game cover artwork files and third-party EBT logo artwork from default builds.
- [ ] Review rights for the bundled game-cover URL index and opt-in runtime artwork requests before official upstream distribution. The build can exclude the index with ENABLE_GAME_COVER_INDEX=false.
- [x] Use pinned GitHub Actions, minimal job permissions and opt-in alpha release publication.
- [ ] Verify that all public commit author and committer identities are intentional. Review the history of replaced examples and sanitize any private identifiers before making the repository public.
- [x] Run a dedicated secret scanner against the full reachable history. Gitleaks 8.28.0 reported zero findings in the 0.4.23 candidate checkout.
- [ ] Confirm remaining branding permissions with the upstream maintainer.
- [ ] Review repository settings, private vulnerability reporting, branch protection and repository secrets. Do not expose the private development archive.

## Binary release gate

- [x] Successful Swift core tests and native iOS build on clean candidate source `2222f36`. See [CI run 47686871363](https://github.com/jxz4y/GarlicTransfer-iOS/actions/runs/47686871363) and [the validated 0.4.23 build 363 IPA](https://github.com/jxz4y/GarlicTransfer-iOS/actions/runs/47686871363/artifacts/16003352384).
- [x] Physical testing confirmed an Ethernet-connected PS5 with an iPhone on Wi-Fi.
- [ ] USB-C Ethernet on iPhone and iPad remains untested. Validate device-side Ethernet separately before claiming support.
- [ ] On the exact candidate IPA, verify the “Locating PS5…” heading and the Upload Saves waiting label and spinner.
- [ ] Test clean installation, data-preserving upgrades, pairing, downloads, decrypt, encrypt, resign, supported uploads, destination selection, group deletion, interrupted queue recovery and actual supporter status using disposable backups.
- [ ] Run the GarlicSaves review checks in [the roadmap](RELEASE_ROADMAP.md#independent-review-of-the-garlicsaves-follow-up) on the exact IPA. Verify live revocation, replacement-key access, timed-out result recovery and queue checkpoint recovery.
- [ ] Recheck the [build 357 device findings](RELEASE_ROADMAP.md#physical-testing-follow-up-for-0423-build-357) on the exact candidate IPA. Cover resign grouping and batch controls, hosted progress and Privacy Mode, default batch encryption with developer access off, and both upload confirmations.
- [x] Experimental helper host tests passed locally. The matching source cross-compiled with the pinned SDK in [native helper CI](https://github.com/jxz4y/GarlicTransfer-iOS/actions/runs/47683044852/job/146188259311).
- [ ] Verify variable-size original CoW on hardware using a separate opt-in build and disposable backups. Include growth, shrink, capacity rejection and in-game loading.
- [ ] Verify that transferred saves work in-game. Local JB Worker, ReRegion and LiveContainer remain experimental or require additional testing.
- [ ] Verify anonymous public update checks, IPA checksum validation and signer handoffs.
- [ ] Publish the tested unsigned alpha IPA and SHA-256 checksum from the reviewed source commit.

GitHub Actions builds unsigned IPAs without automatically publishing a release by default. Use the manual publish option after validation, or enable AUTO_PUBLISH_ALPHA only when automatic alpha publishing is intended.

Source publication and a verified binary release are separate milestones. The candidate has passed native CI. Physical hardware validation and release approval remain open.

## Legal, privacy and accessibility release gate

- [x] Client privacy policy, terms of use, security reporting guidance and third-party notices available in the candidate source and bundled legal screen.
- [x] Explain optional external payments, refund/provider responsibility and local versus server deletion; do not guarantee queue speed or unlimited service.
- [ ] Maintainer review and approval of policy text, intended audience, contact/private reporting route, actual jurisdictions and consumer/privacy obligations. Obtain legal review where needed. Do not claim compliance certification.
- [ ] Verify current GarlicSaves checkout pricing, renewal, cancellation and refund policy against displayed copy; verify all service links.
- [ ] Map every external data flow, credential and retention path against the policy; confirm removal/revocation behavior and external deletion-request route, including interrupted jobs. Do not silently purge active save recovery data.
- [ ] Verify native screens and external web views for cookies/tracking and consent requirements; no blanket native cookie banner assumed necessary. Review issue-draft consent and optional cover requests.
- [ ] Assess children's privacy applicability, including actual audience and third-party collection; implement required protections if applicable. No unnecessary birth-date collection added. See FTC COPPA guidance: https://www.ftc.gov/business-guidance/resources/complying-coppa-frequently-asked-questions.
- [ ] Audit all SDKs, native helper dependencies, generated IPA resources and privacy-sensitive APIs. Review Apple privacy manifest requirements for any intended distribution channel; do not invent required-reason declarations.
- [ ] Test VoiceOver focus order, labels and selected values, Voice Control, Full Keyboard Access on iPad, large Dynamic Type, Increase Contrast, Differentiate Without Color, Reduce Motion, hit targets and custom skin contrast. Test critical pairing, selection, destructive confirmations, processing, update and legal paths. See https://developer.apple.com/documentation/accessibility/performing-accessibility-testing-for-your-app.
- [ ] Review README/app claims and disclosures (firmware, save compatibility, rates, signer support). Verify no misleading price or renewal messaging, forced donations, fake reviews or unexpected marketing messages. If marketing email is introduced, review consent and opt-out rules first.
- [ ] Finish game-cover URL/artwork and upstream branding review. Confirm font notices and exact corresponding source for each distributed IPA and helper, including build scripts and source SHA for same-tag replacement (GPL-3.0 section 6).
- [ ] Confirm a private security/privacy contact route and maintainer-approved public contact details. Test links on exact release IPA.
- [ ] Keep live promotion disabled until the legal/privacy/accessibility review and other release gates are approved. Candidate documentation is not legal clearance.
