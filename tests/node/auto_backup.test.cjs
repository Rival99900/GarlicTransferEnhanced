const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const auto = require('../../electron/enhanced/auto_backup.js');
const store = require('../../electron/enhanced/auto_backup_store.cjs');

function memoryStorage() {
  const data = new Map();
  return { getItem: key => (data.has(key) ? data.get(key) : null), setItem: (key, value) => data.set(key, String(value)) };
}

// GarlicTransfer Enhanced 0.5.0 (N2): daily automatic backup.
test('the automatic backup is off by default and runs at most once a day', () => {
  const storage = memoryStorage();
  const host = 'aabbccddeeff';
  const now = Date.UTC(2026, 11, 12, 10);
  assert.equal(auto.due(host, now, storage), false, 'off by default');
  storage.setItem('gte.autoBackup', '1');
  assert.equal(auto.due(host, now, storage), true);
  auto.started(host, now, storage);
  assert.equal(auto.due(host, now + 30 * 60000, storage), false, 'one attempt an hour');
  assert.equal(auto.due(host, now + auto.RETRY_MS, storage), true, 'a failed attempt is tried again later');
  auto.succeeded(host, now + auto.RETRY_MS, storage);
  assert.equal(auto.due(host, now + auto.RETRY_MS + auto.DAY_MS - 1, storage), false);
  assert.equal(auto.due(host, now + auto.RETRY_MS + auto.DAY_MS, storage), true);
  assert.equal(auto.due('', now, storage), false);
});

test('a snapshot copies the PS5 users\' saves and keeps the last 3', async t => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'gte-auto-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  fs.mkdirSync(path.join(root, 'Saves', '1a2b3c4d', 'PPSA00001'), { recursive: true });
  fs.writeFileSync(path.join(root, 'Saves', '1a2b3c4d', 'PPSA00001', 'save.bin'), 'v1');
  fs.mkdirSync(path.join(root, 'Saves', '99999999'), { recursive: true });
  const host = 'AABBCCDDEEFF';
  const base = Date.UTC(2026, 11, 1, 12);
  for (let day = 0; day < 5; day++) {
    const result = await store.snapshot({ root, hostId: host, users: ['1A2B3C4D', 'ffffffff', 'bad'], now: base + day * auto.DAY_MS });
    assert.deepEqual(result.users, ['1a2b3c4d'], 'only this PS5\'s users that have saves');
  }
  const kept = fs.readdirSync(path.join(root, store.FOLDER, host)).sort();
  assert.equal(kept.length, 3);
  assert.equal(fs.readFileSync(path.join(root, store.FOLDER, host, kept[2], 'Saves', '1a2b3c4d', 'PPSA00001', 'save.bin'), 'utf8'), 'v1');
  assert.equal(await store.snapshot({ root, hostId: host, users: ['00000000'], now: base }), null);
  await assert.rejects(store.snapshot({ root: '', hostId: host }), /saves folder/);
});
