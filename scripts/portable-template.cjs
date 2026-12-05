#!/usr/bin/env node
// Puts the GarlicTransfer Enhanced portable launcher (build/windows/portable.nsi)
// in place of electron-builder's own before a Windows build. electron-builder
// has no option for a custom portable script, so the template file is
// replaced. The stock template is checked first: a newer electron-builder with
// a different launcher stops the build instead of being overwritten unseen.
const crypto = require('node:crypto');
const fs = require('node:fs');
const path = require('node:path');

const root = path.resolve(__dirname, '..');
const ours = path.join(root, 'build/windows/portable.nsi');
const target = path.join(path.dirname(require.resolve('app-builder-lib/package.json', { paths: [root] })), 'templates/nsis/portable.nsi');
// electron-builder 24.13.3 (app-builder-lib/templates/nsis/portable.nsi).
const STOCK = '80fa75cf8cb68f4999eb92afc9f37f8e5b605cb1c3a077821bbc350a9b907a48';

const sha = file => crypto.createHash('sha256').update(fs.readFileSync(file)).digest('hex');
const current = sha(target), wanted = sha(ours);
if (current === wanted) {
  console.log('portable launcher: already in place');
} else if (current === STOCK) {
  fs.copyFileSync(ours, target);
  console.log(`portable launcher: ${path.relative(root, target)} replaced`);
} else {
  console.error(`portable launcher: ${target} is not the electron-builder 24.13.3 template (sha256 ${current}).`);
  console.error('Compare it with build/windows/portable.nsi, update the launcher, then update STOCK in this script.');
  process.exit(1);
}
