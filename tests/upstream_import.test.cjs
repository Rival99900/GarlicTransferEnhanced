const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { importUpstreamData, configWithoutCredentials } = require('../electron/upstream_import.cjs');

function folders(t) {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'gt-import-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  const upstream = path.join(root, 'GarlicTransfer');
  const enhanced = path.join(root, 'GarlicTransferEnhanced');
  fs.mkdirSync(upstream);
  return { root, upstream, enhanced };
}

const CONFIG = [
  '; GarlicTransfer settings',
  'useRemoteOracle=true',
  'serverUrl=https://garlicsaves.com',
  'workerKey=secret-worker-key',
  'workerKeyRevision=2',
  'installationId=install-1',
  'authorizedUser=someone',
  'uiLayout=cmp',
  'output=/home/me/Documents/GarlicTransfer',
  '',
].join('\n');

test('config import keeps settings and drops the per-installation credential', () => {
  const text = configWithoutCredentials(CONFIG);
  assert.match(text, /uiLayout=cmp/);
  assert.match(text, /output=\/home\/me\/Documents\/GarlicTransfer/);
  for (const field of ['workerKey', 'workerKeyRevision', 'installationId', 'authorizedUser']) {
    assert.doesNotMatch(text, new RegExp(`^${field}=`, 'm'), field);
  }
});

test('first launch imports settings, account names and pairings once', t => {
  const { upstream, enhanced } = folders(t);
  fs.writeFileSync(path.join(upstream, 'config.ini'), CONFIG);
  fs.writeFileSync(path.join(upstream, 'account-list.json'), JSON.stringify({ accounts: [] }));
  const pairing = path.join(upstream, 'pairings', 'A1B2C3D4E5F6-14220000');
  fs.mkdirSync(pairing, { recursive: true });
  fs.writeFileSync(path.join(pairing, 'pairing-prefix.bin'), Buffer.alloc(32, 1));
  // Ignored: wrong size and wrong folder name.
  fs.mkdirSync(path.join(upstream, 'pairings', 'B1B2C3D4E5F6-14220000'));
  fs.writeFileSync(path.join(upstream, 'pairings', 'B1B2C3D4E5F6-14220000', 'pairing-prefix.bin'), Buffer.alloc(5));
  fs.mkdirSync(path.join(upstream, 'pairings', 'not-a-console'));

  const result = importUpstreamData({ userData: enhanced, upstreamUserData: upstream, now: () => new Date(0) });
  assert.deepEqual(result, { config: true, accounts: true, pairings: 1 });
  const config = fs.readFileSync(path.join(enhanced, 'config.ini'), 'utf8');
  assert.match(config, /uiLayout=cmp/);
  assert.doesNotMatch(config, /secret-worker-key/);
  assert.deepEqual(fs.readFileSync(path.join(enhanced, 'pairings', 'A1B2C3D4E5F6-14220000', 'pairing-prefix.bin')), Buffer.alloc(32, 1));
  assert.equal(fs.existsSync(path.join(enhanced, 'pairings', 'B1B2C3D4E5F6-14220000')), false);
  assert.ok(fs.existsSync(path.join(enhanced, 'upstream-import.json')));

  // Second launch: nothing happens, even after the user changes settings.
  fs.writeFileSync(path.join(enhanced, 'config.ini'), 'uiLayout=classic\n');
  assert.equal(importUpstreamData({ userData: enhanced, upstreamUserData: upstream }), null);
  assert.equal(fs.readFileSync(path.join(enhanced, 'config.ini'), 'utf8'), 'uiLayout=classic\n');
});

test('nothing is imported without an official config or when settings already exist', t => {
  const { upstream, enhanced } = folders(t);
  assert.equal(importUpstreamData({ userData: enhanced, upstreamUserData: upstream }), null);
  assert.equal(fs.existsSync(enhanced), false);

  fs.writeFileSync(path.join(upstream, 'config.ini'), CONFIG);
  fs.mkdirSync(enhanced);
  fs.writeFileSync(path.join(enhanced, 'config.ini'), 'uiLayout=classic\n');
  assert.equal(importUpstreamData({ userData: enhanced, upstreamUserData: upstream }), null);
  assert.equal(importUpstreamData({ userData: upstream, upstreamUserData: upstream }), null);
});

test('symbolic links in the official folder are not followed', { skip: process.platform === 'win32' }, t => {
  const { root, upstream, enhanced } = folders(t);
  const outside = path.join(root, 'outside.ini');
  fs.writeFileSync(outside, CONFIG);
  fs.symlinkSync(outside, path.join(upstream, 'config.ini'));
  assert.equal(importUpstreamData({ userData: enhanced, upstreamUserData: upstream }), null);

  fs.rmSync(path.join(upstream, 'config.ini'));
  fs.writeFileSync(path.join(upstream, 'config.ini'), CONFIG);
  const target = path.join(root, 'elsewhere');
  fs.mkdirSync(path.join(target, 'A1B2C3D4E5F6-14220000'), { recursive: true });
  fs.writeFileSync(path.join(target, 'A1B2C3D4E5F6-14220000', 'pairing-prefix.bin'), Buffer.alloc(32));
  fs.symlinkSync(target, path.join(upstream, 'pairings'));
  assert.equal(importUpstreamData({ userData: enhanced, upstreamUserData: upstream }).pairings, 0);
});

test('the first official folder with a config.ini is used', t => {
  const { root, enhanced } = folders(t);
  const current = path.join(root, 'garlic-transfer');
  fs.mkdirSync(current);
  fs.writeFileSync(path.join(current, 'config.ini'), 'uiLayout=evil\n');
  const missing = path.join(root, 'missing');
  const result = importUpstreamData({ userData: enhanced, upstreamUserData: [missing, current, path.join(root, 'GarlicTransfer')] });
  assert.deepEqual(result, { config: true, accounts: false, pairings: 0 });
  assert.equal(fs.readFileSync(path.join(enhanced, 'config.ini'), 'utf8'), 'uiLayout=evil\n');
  assert.equal(JSON.parse(fs.readFileSync(path.join(enhanced, 'upstream-import.json'), 'utf8')).from, current);
});
