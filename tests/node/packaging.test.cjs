// Settings of the packages that only a real macOS or Windows would show wrong.
const test = require('node:test');
const assert = require('node:assert/strict');

const read = name => require(`../../src-tauri/${name}`).bundle;

test('the macOS dmg opens without a license to accept', () => {
  // hdiutil waits for an answer then, and the automatic update cannot open it.
  assert.equal(read('tauri.conf.json').licenseFile, undefined);
  assert.equal(read('tauri.macos.conf.json').licenseFile, undefined);
});
