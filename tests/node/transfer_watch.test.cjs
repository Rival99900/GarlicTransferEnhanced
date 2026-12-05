// GarlicTransfer Enhanced: transfer history, taskbar progress, notifications
// and the bug report ZIP.
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const zlib = require('node:zlib');
const { createHistoryStore, createTransferWatch } = require('../../electron/enhanced/transfer_watch.cjs');
const { buildBugReport, crc32 } = require('../../electron/enhanced/bug_report.cjs');

// Function = Fake Window
function fakeWindow({ focused = false } = {}) {
  const calls = [];
  return {
    calls,
    isDestroyed: () => false,
    isFocused: () => focused,
    setProgressBar: (value, options) => calls.push(options ? [value, options.mode] : [value]),
    flashFrame: value => calls.push(['flash', value]),
  };
}

// Function = Watch
function watch(t, { focused = false } = {}) {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'gte-history-'));
  t.after(() => fs.rmSync(folder, { recursive: true, force: true }));
  const history = createHistoryStore(path.join(folder, 'transfer-history.json'));
  const window = fakeWindow({ focused });
  const notes = [];
  let clock = Date.UTC(2026, 11, 5, 10, 0, 0);
  const timers = [];
  const result = createTransferWatch({
    history, window: () => window, notify: note => notes.push(note), now: () => clock,
    setTimer: callback => { timers.push(callback); return timers.length; }, clearTimer: () => {},
  });
  return { result, history, window, notes, timers, tick: seconds => { clock += seconds * 1000; } };
}

test('a download records its saves, size and time, and moves the taskbar progress', t => {
  const { result, history, window, notes, tick } = watch(t);
  result.event('entries', { entries: [{ id: 3, name: 'ASTRO BOT' }, { id: 7, name: 'Demon\'s Souls' }] });
  result.begin('download');
  result.event('ready', {});
  result.event('status', { progress: { entryId: 3, current: 1, total: 2 } });
  result.event('file-progress', { path: 'a/sdimg', received: 512, total: 1024 });
  result.event('file-progress', { path: 'a/sdimg', received: 1024, total: 1024, complete: true });
  result.event('downloaded', { entryIds: [3, 7] });
  tick(42);
  result.event('done', { message: 'Disconnect sent. The console is rebooting.' });
  const [entry] = history.list();
  assert.equal(entry.kind, 'download');
  assert.equal(entry.outcome, 'done');
  assert.equal(entry.count, 2);
  assert.equal(entry.bytes, 1024);
  assert.equal(entry.seconds, 42);
  assert.deepEqual(entry.names, ['ASTRO BOT', 'Demon\'s Souls']);
  assert.deepEqual(window.calls.slice(0, 4), [[-1], [-1], [0], [0.5]]);
  assert.deepEqual(window.calls.at(-2), [-1]);
  assert.deepEqual(notes, [{ title: 'Download finished', body: 'Saves downloaded: 2.' }]);
  assert.deepEqual(window.calls.at(-1), ['flash', true]);
});

test('listing saves without downloading records nothing', t => {
  const { result, history, notes } = watch(t);
  result.begin('download');
  result.event('done', { metadataOnly: true, message: 'Save list ready.' });
  result.begin('download');
  result.event('ready', {});
  result.event('done', { message: 'Disconnect sent. The console is rebooting.' });
  assert.deepEqual(history.list(), []);
  assert.deepEqual(notes, []);
});

test('a failed upload is recorded with its reason and shows an error progress', t => {
  const { result, history, window, notes, timers } = watch(t);
  result.begin('upload', { names: ['ASTRO BOT (PPSA01325)'], count: 1 });
  assert.deepEqual(window.calls.at(-1), [2, 'indeterminate']);
  result.event('error', { message: 'The PS5 stopped answering before any save data was sent.' });
  const [entry] = history.list();
  assert.equal(entry.outcome, 'error');
  assert.equal(entry.message, 'The PS5 stopped answering before any save data was sent.');
  assert.deepEqual(entry.names, ['ASTRO BOT (PPSA01325)']);
  assert.deepEqual(window.calls.find(call => call[1] === 'error'), [1, 'error']);
  assert.equal(notes[0].title, 'Upload failed');
  timers[0]();
  assert.deepEqual(window.calls.at(-1), [-1]);
});

test('no notification when the window is in front, and a stop is recorded', t => {
  const { result, history, notes } = watch(t, { focused: true });
  result.begin('upload', { count: 2 });
  result.end('stopped', 'Transfer stopped.');
  assert.equal(history.list()[0].outcome, 'stopped');
  assert.deepEqual(notes, []);
  assert.equal(result.end('stopped', 'again'), null);
});

test('the history keeps the newest entries and can be cleared', t => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'gte-history-'));
  t.after(() => fs.rmSync(folder, { recursive: true, force: true }));
  const history = createHistoryStore(path.join(folder, 'h.json'), { limit: 3 });
  for (let index = 0; index < 5; index++) history.add({ kind: 'upload', outcome: 'done', count: index });
  assert.deepEqual(history.list().map(entry => entry.count), [4, 3, 2]);
  fs.writeFileSync(history.file, '{broken');
  assert.deepEqual(history.list(), []);
  history.clear();
  assert.equal(fs.existsSync(history.file), false);
});

// Function = Read Zip
// Enough of a ZIP reader to check the files the bug report writes.
function readZip(buffer) {
  const files = {};
  let offset = 0;
  while (buffer.readUInt32LE(offset) === 0x04034b50) {
    const crc = buffer.readUInt32LE(offset + 14);
    const size = buffer.readUInt32LE(offset + 18);
    const nameLength = buffer.readUInt16LE(offset + 26);
    const name = buffer.toString('utf8', offset + 30, offset + 30 + nameLength);
    const start = offset + 30 + nameLength;
    const data = zlib.inflateRawSync(buffer.subarray(start, start + size));
    assert.equal(crc32(data), crc, `${name} checksum`);
    files[name] = data.toString('utf8');
    offset = start + size;
  }
  assert.equal(buffer.readUInt32LE(buffer.length - 22), 0x06054b50);
  assert.equal(buffer.readUInt16LE(buffer.length - 12), Object.keys(files).length);
  return files;
}

test('the bug report ZIP holds the report, the log and the history, without personal details', () => {
  const osModule = {
    type: () => 'Windows_NT', release: () => '10.0.26100', platform: () => 'win32', arch: () => 'x64',
    totalmem: () => 16 * 1024 ** 3, cpus: () => new Array(8).fill({}),
    networkInterfaces: () => ({ 'Wi-Fi': [{ family: 'IPv4', address: '192.168.1.20', internal: false }],
      Loopback: [{ family: 'IPv4', address: '127.0.0.1', internal: true }] }),
  };
  const data = buildBugReport({
    app: { version: '0.4.40', packaged: true, portable: true, language: 'fr', systemLanguages: ['fr-FR'] },
    settings: { uiLanguage: 'fr', youtubeMode: true, workerKey: 'secret-key', output: 'C:\\Users\\Someone\\Saves' },
    history: [{ kind: 'upload', outcome: 'error', count: 1, seconds: 3, finished: '2026-12-05T10:00:00.000Z',
      message: 'Could not reach 192.168.1.20:9022' }],
    log: '10:00 [oracle] using 192.168.1.20:9022\n10:01 Saved to C:\\Users\\Someone\\Saves\\a.zip\n',
    versions: { electron: '28.3.3', chrome: '120', node: '18.18.2' },
    osModule,
    now: new Date(Date.UTC(2026, 11, 5, 10, 0, 0)),
  });
  const files = readZip(data);
  assert.deepEqual(Object.keys(files), ['report.txt', 'activity-log.txt', 'transfer-history.json']);
  assert.match(files['report.txt'], /Version: 0\.4\.40/);
  assert.match(files['report.txt'], /Portable: yes/);
  assert.match(files['report.txt'], /Wi-Fi: IPv4/);
  assert.match(files['report.txt'], /youtubeMode: true/);
  assert.doesNotMatch(files['report.txt'], /secret-key|Someone|Loopback/);
  assert.match(files['activity-log.txt'], /using \[hidden\]/);
  assert.doesNotMatch(files['activity-log.txt'] + files['transfer-history.json'] + files['report.txt'], /192\.168\.1\.20|Someone/);
});
