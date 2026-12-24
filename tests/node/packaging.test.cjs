// Settings of the packages that only a real macOS or Windows would show wrong.
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const read = name => require(`../../src-tauri/${name}`).bundle;

test('the macOS dmg opens without a license to accept', () => {
  // hdiutil waits for an answer then, and the automatic update cannot open it.
  assert.equal(read('tauri.conf.json').licenseFile, undefined);
  assert.equal(read('tauri.macos.conf.json').licenseFile, undefined);
});

test('the workflows use the Rust of rust-toolchain.toml', () => {
  const file = name => fs.readFileSync(path.join(__dirname, '../..', name), 'utf8');
  const [, channel] = /^channel = "([\d.]+)"$/m.exec(file('rust-toolchain.toml'));
  const used = [...file('.github/workflows/build.yml').matchAll(/dtolnay\/rust-toolchain@(\S+)/g)].map(match => match[1]);
  assert.deepEqual([...new Set(used)], [channel]);
});

test('each platform is published alone, once built and checked', () => {
  const workflow = fs.readFileSync(path.join(__dirname, '../../.github/workflows/build.yml'), 'utf8');
  const needs = Object.fromEntries([...workflow.matchAll(/^  publish-(\w+):\n    needs: \[([^\]]+)\]/gm)].map(match => [match[1], match[2].split(', ')]));
  assert.deepEqual(needs, {
    windows: ['build-windows', 'smoke-windows'], linux: ['build-linux', 'smoke-linux'],
    macos: ['build-macos'], android: ['build-android'], ios: ['build-ios'],
  });
});
