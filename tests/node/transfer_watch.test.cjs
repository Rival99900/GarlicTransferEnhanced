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

test('the history keeps the PS5 and user names and what an upload can redo, never IDs or addresses', t => {
  const { result, history } = watch(t);
  result.begin('upload', { names: ['ASTRO BOT (PPSA01325)'], count: 2, consoleName: 'PS5-Salon', userName: 'Alex',
    entryIds: [12, '14', -1, 'x'], storage: true });
  result.event('done', { message: 'Save upload completed. The client may reboot to finish.' });
  result.begin('download', { consoleName: 'PS5-Salon' });
  result.event('ready', {});
  result.event('done', { message: 'Disconnect sent. The console is rebooting.' });
  assert.equal(history.list().length, 1, 'nothing downloaded, nothing recorded');
  const [upload] = history.list();
  assert.equal(upload.consoleName, 'PS5-Salon');
  assert.equal(upload.userName, 'Alex');
  assert.deepEqual(upload.redo, { entryIds: [12, 14], storage: true });
  const text = JSON.stringify(history.list());
  assert.doesNotMatch(text, /\d+\.\d+\.\d+\.\d+|[0-9a-f]{12}/i);
});

test('History items show where they went, filter by game and offer a redo', () => {
  const { JSDOM } = require('jsdom');
  const dom = new JSDOM('<ol id="list"></ol>', { url: 'http://localhost/' });
  const { window } = dom;
  global.window = window; global.document = window.document;
  try {
    window.uiText = (source, ...values) => typeof source === 'string' ? source
      : source.reduce((text, part, index) => text + part + (index < values.length ? values[index] : ''), '');
    const redone = [];
    window.redoTransfer = entry => redone.push(entry.kind);
    window.eval(fs.readFileSync(path.join(__dirname, '../../electron/enhanced/ui.js'), 'utf8'));
    const ui = window.GarlicEnhancedUi;
    const list = window.document.getElementById('list');
    list.append(
      ui.historyItem({ kind: 'download', outcome: 'done', count: 2, names: ['ASTRO BOT', 'Returnal'], consoleName: 'PS5-Salon', finished: '2026-12-05T10:00:00Z' }),
      ui.historyItem({ kind: 'upload', outcome: 'done', count: 1, names: ['Bloodborne (CUSA00900)'], userName: 'Alex', redo: { entryIds: [3] } }),
      ui.historyItem({ kind: 'upload', outcome: 'error', count: 1, names: ['External'], message: 'Transfer stopped.' }),
    );
    const [first, second, third] = list.children;
    assert.equal(first.querySelector('.history-place').textContent, 'PS5-Salon');
    assert.ok(first.querySelector('.history-place').hasAttribute('data-youtube-private'));
    assert.equal(third.querySelector('.history-redo'), null, 'an upload without Library saves cannot be redone');
    first.querySelector('.history-redo').click();
    second.querySelector('.history-redo').click();
    assert.deepEqual(redone, ['download', 'upload']);
    assert.equal(ui.filterHistory(list, { query: 'astro' }), 1);
    assert.equal(first.hidden, false); assert.equal(second.hidden, true);
    assert.equal(ui.filterHistory(list, { query: 'alex' }), 1);
    assert.equal(ui.filterHistory(list, { kind: 'upload' }), 2);
    assert.equal(ui.filterHistory(list, { kind: 'download', query: 'bloodborne' }), 0);
  } finally {
    delete global.window; delete global.document;
    dom.window.close();
  }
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

test('a problem report says what happened, can leave out the log and the history, and makes a short summary', () => {
  const { summaryText } = require('../../electron/enhanced/bug_report.cjs');
  const osModule = {
    type: () => 'Windows_NT', release: () => '10.0.26100', platform: () => 'win32', arch: () => 'x64',
    totalmem: () => 16 * 1024 ** 3, cpus: () => [{}], networkInterfaces: () => ({}),
  };
  const problem = { area: 'upload', text: 'Upload stops at 0 %\nfrom C:\\Users\\Someone\\Saves', includeLog: false, includeHistory: false,
    errors: ['10:02 Upload failed: 192.168.1.20 closed the connection'] };
  const data = buildBugReport({
    app: { version: '0.4.50' }, settings: { useRemoteOracle: true },
    history: [{ kind: 'upload', outcome: 'error', count: 1, seconds: 3, message: 'x' }],
    log: 'never written', osModule, problem,
    garlic: { level: 'busy', queued: 12, workersOnline: 4 },
  });
  const files = readZip(data);
  assert.deepEqual(Object.keys(files), ['report.txt'], 'log and history left out');
  const report = files['report.txt'];
  assert.match(report, /While: Upload/);
  assert.match(report, /  Upload stops at 0 %/);
  assert.match(report, /closed the connection/);
  assert.match(report, /busy: 12 job\(s\) waiting, 4 worker\(s\) online/);
  assert.match(report, /\[Last transfers\]\nnot included/);
  assert.doesNotMatch(report, /Someone|192\.168\.1\.20/);
  const unknown = readZip(buildBugReport({ app: {}, settings: {}, osModule, problem: { area: 'bogus' } }))['report.txt'];
  assert.match(unknown, /While: Something else/);
  assert.match(unknown, /\(not described\)/);
  const summary = summaryText({ app: { version: '0.4.50', portable: true }, osModule, problem });
  assert.match(summary, /^GarlicTransfer Enhanced 0\.4\.50 \(portable\)\nSystem: Windows_NT 10\.0\.26100 \(x64\)\nWhile: Upload/);
  assert.match(summary, /Last error in the log:/);
  assert.doesNotMatch(summary, /Someone|192\.168\.1\.20/);
});

test('a bug report names Python, the last network check and a suspended free queue (0.5.1)', () => {
  const { reportText } = require('../../electron/enhanced/bug_report.cjs');
  const osModule = { type: () => 'Linux', release: () => '6', platform: () => 'linux', arch: () => 'x64', totalmem: () => 8e9,
    cpus: () => [1, 2], networkInterfaces: () => ({}) };
  const text = reportText({ osModule, python: 'Python 3.12.4', networkCheck: [{ state: 'fail', title: 'The firewall blocks Python' }],
    garlic: { level: 'ok', queued: 0, workersOnline: 30, freeQueueClosed: true, freeQueued: 0 } });
  assert.match(text, /Python: Python 3\.12\.4/);
  assert.match(text, /\[Network check\]\n\[fail\] The firewall blocks Python/);
  assert.match(text, /free queue closed \(empty\) \(0 waiting\)/);
  assert.match(reportText({ osModule }), /not run in this session/);
});

test('History statistics cut an unknown error at 110 characters and keep it whole in the tooltip (0.5.1)', () => {
  const { JSDOM } = require('jsdom');
  const dom = new JSDOM('<div id="historyStats"><span id="historyStatTransfers"></span><div id="historyStatErrors"><ul id="historyStatErrorList"></ul></div></div>', { url: 'http://localhost/' });
  const { window } = dom;
  global.window = window; global.document = window.document;
  try {
    window.eval(fs.readFileSync(path.join(__dirname, '../../electron/enhanced/ui.js'), 'utf8'));
    const long = `Something unusual happened ${'x'.repeat(150)}`;
    const stats = window.GarlicEnhancedUi.historyStats([{ outcome: 'error', message: long }, { outcome: 'error', message: long }]);
    assert.equal(stats.errors[0].count, 2);
    assert.equal(stats.errors[0].title.length, 110);
    assert.ok(stats.errors[0].title.endsWith('…'));
    assert.equal(stats.errors[0].full, long);
  } finally {
    delete global.window; delete global.document;
    window.close();
  }
});

test('0.5.5 (A4): an upload of a queue keeps its queue in History; a bad queue is dropped', t => {
  const { result, history } = watch(t);
  result.begin('upload', { names: ['ASTRO BOT (PPSA01325)'], count: 1, entryIds: [4], queue: { id: 'qabc1', index: 2, size: 3 } });
  result.event('done', {});
  result.begin('upload', { names: ['Other'], count: 1, queue: { id: 'bad id!', index: 1, size: 2 } });
  result.event('done', {});
  const [second, first] = history.list();
  assert.deepEqual(first.queue, { id: 'qabc1', index: 2, size: 3 });
  assert.equal(second.queue, undefined);
});
