const test = require('node:test');
const assert = require('node:assert/strict');
const auto = require('../../dist/ui/enhanced/auto_backup.js');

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
