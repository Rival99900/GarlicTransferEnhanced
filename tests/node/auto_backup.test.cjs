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

// 0.7.3: the copies made before a save is changed can be turned off, from two pages.
test('one checkbox changes the backup setting, and every other one follows', async () => {
  const { JSDOM } = require('jsdom');
  const { document, Event } = new JSDOM('<input type="checkbox" data-keep-backups id="a" checked><input type="checkbox" data-keep-backups id="b" checked>').window;
  let settings = { keepBackups: false, output: '/saves' };
  let refuse = false;
  const api = { getSettings: async () => settings, saveSettings: async next => { if (refuse) throw new Error('no'); settings = next; } };
  const settled = () => new Promise(resolve => { setImmediate(resolve); });
  const [a, b] = document.querySelectorAll('input');
  await auto.wireKeep(document, api);
  assert.deepEqual([a.checked, b.checked], [false, false]);
  a.click();
  await settled();
  assert.deepEqual([a.checked, b.checked, settings], [true, true, { keepBackups: true, output: '/saves' }]);
  // Drawn a second time: still one listener, so one click is one change.
  await auto.wireKeep(document, api);
  refuse = true;
  b.checked = false;
  b.dispatchEvent(new Event('change'));
  await settled();
  assert.deepEqual([a.checked, b.checked, settings.keepBackups], [true, true, true], 'a refused change goes back');
});
