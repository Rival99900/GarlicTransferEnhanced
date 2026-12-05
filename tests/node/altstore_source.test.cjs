// GarlicTransfer Enhanced: AltStore / SideStore source of a release.
const test = require('node:test');
const assert = require('node:assert/strict');
const { source } = require('../../scripts/altstore-source.cjs');

test('the source points at the release IPA with the app version and permissions', () => {
  const value = source({ release: '0.4.40', appVersion: '0.4.145', size: '3800000', repository: 'Rival99900/GarlicTransferEnhanced',
    ipa: 'GarlicTransferEnhanced-0.4.40-ios-unsigned.ipa', privacy: { NSLocalNetworkUsageDescription: 'Connect to your PS5.' },
    date: new Date('2026-12-06T10:00:00Z') });
  const [app] = value.apps;
  assert.equal(app.bundleIdentifier, 'dev.garlictransfer.ios');
  assert.deepEqual(app.versions[0], {
    version: '0.4.145', date: '2026-12-06', size: 3800000, minOSVersion: '17.0',
    localizedDescription: 'Released with GarlicTransfer Enhanced 0.4.40. Notes: https://github.com/Rival99900/GarlicTransferEnhanced/releases/tag/v0.4.40',
    downloadURL: 'https://github.com/Rival99900/GarlicTransferEnhanced/releases/download/v0.4.40/GarlicTransferEnhanced-0.4.40-ios-unsigned.ipa',
  });
  assert.deepEqual(app.appPermissions, { entitlements: [], privacy: { NSLocalNetworkUsageDescription: 'Connect to your PS5.' } });
});

test('the source refuses versions and repositories that do not look right', () => {
  const good = { release: '0.4.40', appVersion: '0.4.145', repository: 'a/b', ipa: 'x.ipa' };
  assert.throws(() => source({ ...good, release: 'v0.4.40' }), /Versions/);
  assert.throws(() => source({ ...good, repository: 'https://evil' }), /Repository/);
  assert.throws(() => source({ ...good, ipa: '' }), /Missing ipa/);
});
