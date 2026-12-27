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

test('one platform can be built and published again without the others', () => {
  const workflow = fs.readFileSync(path.join(__dirname, '../../.github/workflows/build.yml'), 'utf8');
  const only = [...workflow.matchAll(/^  build-(\w+):\n(?:.+\n)*?    if: (.+)$/gm)].map(match => [match[1], /fromJSON\('(.+?)'\)/.exec(match[2])?.[1]]);
  assert.deepEqual(only.map(([name, list]) => [name, JSON.parse(list)]), ['linux', 'windows', 'macos', 'ios', 'android'].map(name => [name, ['', 'all', name]]));
});

test('a build starts again after a failed download, never after a real error', { skip: process.platform === 'win32' }, () => {
  const folder = fs.mkdtempSync(path.join(require('node:os').tmpdir(), 'gte-build-app-'));
  const run = (message, fails) => {
    fs.writeFileSync(path.join(folder, 'tries'), '');
    fs.writeFileSync(path.join(folder, 'npx'), `#!/bin/sh\necho x >> "${folder}/tries"\n[ "$(wc -l < "${folder}/tries")" -gt ${fails} ] && exit 0\necho '${message}'\nexit 1\n`, { mode: 0o755 });
    const { status } = require('node:child_process').spawnSync('bash', [path.join(__dirname, '../../.github/scripts/build-app.sh')], { env: { ...process.env, PATH: `${folder}:${process.env.PATH}`, PAUSE: '0' } });
    return [status, fs.readFileSync(path.join(folder, 'tries'), 'utf8').trim().split('\n').length];
  };
  try {
    assert.deepEqual(run('failed to bundle project: `http status: 502`', 1), [0, 2]);
    assert.deepEqual(run('failed to bundle project: `http status: 502`', 9), [1, 4]);
    assert.deepEqual(run('error[E0308]: mismatched types', 1), [1, 1]);
  } finally { fs.rmSync(folder, { recursive: true, force: true }); }
});
