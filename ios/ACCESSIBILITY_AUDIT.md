# RC accessibility audit — December 7, 2026

Scope: source inspection of RC fc20086c58d2 and targeted remediation. No physical accessibility test or release approval is claimed.

## Source findings and changes

| Surface | Finding | Disposition |
| --- | --- | --- |
| Home quick actions | Two fixed columns at accessibility text sizes | Single column at accessibility Dynamic Type sizes. Explicit localized button labels and hints. |
| Save handoff | Batch controls compete horizontally; expand control lacks action name | Vertical layout at accessibility sizes. Explicit expand/collapse name, selection count and target account value respecting Privacy Mode. |
| Destination and local ZIP selection | Selection/checkmark semantics and hit areas incomplete | Selected trait, decorative icon suppression, minimum row height. |
| Diagnostics and PSN profiles | Icon-only share lacked explicit label; copy target small | Localized share labels and 44-point copy target. |
| Updates | Unlabeled download progress | Accessible download progress label. |
| Custom appearance | Button text uses approximate weighted RGB threshold | Choose black or white by actual relative-luminance contrast; regression tests. Stored skins and palette choices unchanged. |

## Existing safeguards inspected

AppFontSettings uses system text styles or custom fonts relative to text styles. iPad text scaling is bounded. EBT radar honors Reduce Motion. Existing selected-state traits, native forms, legal headings and destructive confirmations remain. Privacy Mode continues to govern account disclosure. No save processing, API, protocol, queue or release-policy changes.

## Open device verification (release gate)

Test the exact candidate IPA on iPhone and iPad with VoiceOver, Voice Control, Full Keyboard Access, Switch Control, accessibility text sizes, Increase Contrast, Differentiate Without Color and Reduce Motion. Check pairing, account entry, save selection, queue progress and error state, upload confirmation, cache actions, settings, updates and legal screens. Verify focus order, navigation after dialogs, no clipped text, readable status, and all controls operable. Exercise narrow iPad split view and landscape. Test default and custom fonts and skins in both appearances. The imported-skin contrast guard and button-text change are not a guarantee for arbitrary custom palette combinations or secondary text, accent icons, charts or system controls. Check these visually; document remaining low-contrast combinations. Do not expose hidden account or console information to assistive technologies.

Automated contrast regression added. Native CI and physical verification pending at time of patch. Volunteer Worker and FTP are not added back to the active release checklist.

## December 8 — publishing controls

New RC publishing controls use native buttons, progress indicators, labelled signature and confirmation fields, confirmation dialogs and explicit success/failure text in all five supported languages. The prepared IPA share action remains a native share sheet. Hardware accessibility review remains open: verify VoiceOver focus and announcements during run polling, keyboard dismissal for long signatures and confirmation text, large Dynamic Type, iPad layout, contrast under custom skins and all localized labels. No accessibility pass is claimed from source inspection alone.

## December 9 — RC to main integration

The maintainer authorized RC-to-main synchronization. RC #421 passed core tests, localization, native compilation and IPA packaging at `d611be1d215a36bd2416de76287a0efbbea3181d`. The integration retains the current RC source and both parent histories, preserves the Development-only upstream review workflow and combines its tester notification routing with the RC notification implementation. The obsolete Local JB issue template remains removed in accordance with RC. Main-specific CI and hardware verification remain separate. The stable release is not published. Independent signing, exact prepared-IPA approval and the existing live-promotion gates remain unchanged.
