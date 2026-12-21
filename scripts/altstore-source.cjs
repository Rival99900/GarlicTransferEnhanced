#!/usr/bin/env node
// Writes the AltStore / SideStore source of a release (altstore-source.json).
// Added to SideStore or AltStore by its URL,
//   https://github.com/<repo>/releases/latest/download/altstore-source.json
// it lets the iPhone see and install new versions of the iOS port by itself.
//
// node scripts/altstore-source.cjs --release 0.4.40 --app-version 0.4.145 \
//   --size 3800000 --repository Rival99900/GarlicTransferEnhanced \
//   --ipa GarlicTransferEnhanced-0.4.40-ios-unsigned.ipa [--info Info.plist.json] --output altstore-source.json
const fs = require('node:fs');

// Function = Arguments
function options(argv) {
  const out = {};
  for (let index = 0; index < argv.length; index += 2) {
    if (!argv[index].startsWith('--')) throw new Error(`Unexpected argument ${argv[index]}`);
    out[argv[index].slice(2)] = argv[index + 1];
  }
  return out;
}

// Function = Source
function source({ release, appVersion, size, repository, ipa, privacy = {}, date = new Date() }) {
  for (const [name, value] of Object.entries({ release, appVersion, repository, ipa })) {
    if (!value) throw new Error(`Missing ${name}`);
  }
  if (!/^\d+\.\d+\.\d+$/.test(release) || !/^\d+\.\d+\.\d+$/.test(appVersion)) throw new Error('Versions must look like 1.2.3');
  if (!/^[\w.-]+\/[\w.-]+$/.test(repository)) throw new Error('Repository must look like owner/name');
  const site = `https://github.com/${repository}`;
  return {
    name: 'GarlicTransfer Enhanced',
    identifier: 'com.rival960.garlictransferenhanced.source',
    subtitle: 'PS5 save transfers on iPhone and iPad',
    description: 'The iOS app of GarlicTransfer, maintained and shipped with GarlicTransfer Enhanced releases.',
    website: site,
    tintColor: '#7C5CFF',
    apps: [{
      name: 'GarlicTransfer',
      bundleIdentifier: 'dev.garlictransfer.ios',
      developerName: 'Rival960 · earthonion',
      subtitle: 'Move PS5 saves over your local network',
      localizedDescription: 'Download and upload PS5 saves with Data Transfer, without a jailbreak. iOS app of GarlicTransfer (started by jxz4y), maintained and released with GarlicTransfer Enhanced.',
      iconURL: `https://raw.githubusercontent.com/${repository}/main/electron/icon.png`,
      tintColor: '#7C5CFF',
      category: 'utilities',
      versions: [{
        version: appVersion,
        date: date.toISOString().slice(0, 10),
        localizedDescription: `Released with GarlicTransfer Enhanced ${release}. Notes: ${site}/releases/tag/v${release}`,
        downloadURL: `${site}/releases/download/v${release}/${ipa}`,
        size: Number(size) || undefined,
        minOSVersion: '17.0',
      }],
      appPermissions: { entitlements: [], privacy },
    }],
    news: [],
  };
}

if (require.main === module) {
  const args = options(process.argv.slice(2));
  let privacy = {};
  if (args.info) {
    const info = JSON.parse(fs.readFileSync(args.info, 'utf8'));
    privacy = Object.fromEntries(Object.entries(info).filter(([key]) => /^NS\w+UsageDescription$/.test(key)));
  }
  const value = source({ release: args.release, appVersion: args['app-version'], size: args.size, repository: args.repository, ipa: args.ipa, privacy });
  fs.writeFileSync(args.output || 'altstore-source.json', JSON.stringify(value, null, 2) + '\n');
  console.log(`AltStore/SideStore source written for ${value.apps[0].versions[0].downloadURL}`);
}

module.exports = { source };
