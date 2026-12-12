// GarlicTransfer Enhanced 0.4.31: upload watchdog, saves already on the PS5,
// Privacy mode details and file windows.
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { JSDOM, VirtualConsole } = require('jsdom');
const { cachedResources } = require('./support/cached_resources.cjs');
const { createUploadWatch, WARN_MS, STOP_MS } = require('../../electron/enhanced/upload_watch.cjs');
const privateText = require('../../electron/enhanced/private_text.js');
const { installPrivateDialogs } = require('../../electron/enhanced/private_dialogs.cjs');

const root = path.resolve(__dirname, '../..');

// Function = Fake Clock
function clock() {
  let now = 0, timer = null;
  return {
    now: () => now,
    setTimer: fn => { timer = fn; return 1; },
    clearTimer: () => { timer = null; },
    advance(ms) { now += ms; timer?.(); },
    get running() { return Boolean(timer); },
  };
}

test('the upload watch warns after a silent minute and stops after six', () => {
  const time = clock(), events = [];
  const watch = createUploadWatch({ now: time.now, setTimer: time.setTimer, clearTimer: time.clearTimer,
    onWarn: () => events.push('warn'), onStop: () => events.push('stop') });
  watch.start();
  time.advance(WARN_MS - 1000);
  assert.deepEqual(events, []);
  time.advance(2000);
  assert.deepEqual(events, ['warn']);
  time.advance(10000);
  assert.deepEqual(events, ['warn'], 'one warning per silence');
  time.advance(STOP_MS);
  assert.deepEqual(events, ['warn', 'stop']);
  assert.equal(time.running, false);
});

test('backend lines and GarlicSaves key requests keep the upload watch quiet', () => {
  const time = clock(), events = [];
  let busy = false;
  const watch = createUploadWatch({ now: time.now, setTimer: time.setTimer, clearTimer: time.clearTimer, busy: () => busy,
    onWarn: () => events.push('warn'), onStop: () => events.push('stop') });
  watch.start();
  for (let step = 0; step < 20; step++) { time.advance(30000); watch.touch(); }
  busy = true;
  for (let step = 0; step < 30; step++) time.advance(30000);
  busy = false;
  time.advance(30000);
  assert.deepEqual(events, []);
  watch.stop();
  time.advance(STOP_MS);
  assert.deepEqual(events, []);
});

test('private text finds paths, addresses, IDs, e-mails and known names only', () => {
  const cases = [
    ['Downloaded 3 selected entries to C:\\Users\\Player\\Documents\\Saves', 'Downloaded 3 selected entries to [hidden]'],
    ['The PS5 (192.168.1.20) is back.', 'The PS5 ([hidden]) is back.'],
    ['deriving keys via 127.0.0.1:50263', 'deriving keys via [hidden]'],
    ['Account 0102030405060708, console A1B2C3D4E5F6', 'Account [hidden], console [hidden]'],
    ['/home/player/Saves/PPSA12345 copied', '[hidden] copied'],
    ['link fe80::abcd ready', 'link [hidden] ready'],
    ['mail player@example.com', 'mail [hidden]'],
    ['Waiting for a GarlicSaves worker: position 1 of 3.', 'Waiting for a GarlicSaves worker: position 1 of 3.'],
    ['Step 1/3: building metadata for sce_sys/param.sfo', 'Step 1/3: building metadata for sce_sys/param.sfo'],
    ['Downloading entry 1234567890 (1/3).', 'Downloading entry 1234567890 (1/3).'],
  ];
  for (const [input, expected] of cases) assert.equal(privateText.redact(input), expected, input);
  assert.equal(privateText.addNames(['Living Room', 'PS5', 'Jo']), true);
  assert.equal(privateText.redact('Choose Living Room on the PS5. Jo waits.'), 'Choose [hidden] on the PS5. Jo waits.');
  assert.equal(privateText.redact('Living Rooms'), 'Living Rooms');
});

test('Privacy mode opens system file windows in the saves folder', async () => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'gte-private-'));
  const calls = [];
  const dialog = {
    showOpenDialog: async (...args) => { calls.push(['open', args]); return { canceled: true }; },
    showSaveDialog: async (...args) => { calls.push(['save', args]); return { canceled: true }; },
  };
  let enabled = false;
  installPrivateDialogs(dialog, { enabled: () => enabled, folder: () => folder });
  const window = { webContents: {} };
  await dialog.showOpenDialog(window, { properties: ['openFile'], defaultPath: '/home/player/private' });
  enabled = true;
  await dialog.showOpenDialog(window, { properties: ['openFile'], defaultPath: '/home/player/private' });
  await dialog.showSaveDialog({ defaultPath: '/home/player/private/save.zip' });
  await dialog.showOpenDialog({ properties: ['openDirectory'] });
  assert.equal(calls[0][1][1].defaultPath, '/home/player/private');
  assert.equal(calls[1][1][0], window);
  assert.equal(calls[1][1][1].defaultPath, folder);
  assert.deepEqual(calls[1][1][1].properties, ['openFile']);
  assert.equal(calls[2][1][0].defaultPath, path.join(folder, 'save.zip'));
  assert.equal(calls[3][1][0].defaultPath, folder);
  fs.rmSync(folder, { recursive: true, force: true });
  await dialog.showOpenDialog({ properties: ['openFile'], defaultPath: '/kept' });
  assert.equal(calls[4][1][0].defaultPath, '/kept', 'a missing saves folder leaves the window as asked');
});

// Function = Wait For UI
async function until(condition) {
  const deadline = Date.now() + 5000;
  while (!condition()) {
    if (Date.now() > deadline) assert.fail('UI did not settle');
    await new Promise(resolve => setTimeout(resolve, 10));
  }
}

const accountId = '0102030405060708';
const save = { id: `${accountId}/PPSA12345`, owner: accountId, accountId, title: 'PPSA12345', name: 'Adventure',
  kind: 'save', localSource: 'pc', storage: true, storageRoot: '/profiles/Saves', downloaded: true,
  files: [{ file: 'sdimg_DATA', path: `${accountId}/PPSA12345/sdimg_DATA`, size: 4096 }] };

// Function = Upload Fixture
async function uploadFixture(t, { confirm }) {
  const errors = [], calls = { uploads: [], confirms: [] };
  const virtualConsole = new VirtualConsole();
  virtualConsole.on('jsdomError', error => errors.push(error.message));
  const dom = new JSDOM(fs.readFileSync(path.join(root, 'electron/index.html'), 'utf8'), {
    url: `file://${path.join(root, 'electron/index.html')}`, runScripts: 'dangerously', resources: cachedResources(), virtualConsole,
    beforeParse(window) {
      window.TextEncoder = TextEncoder; window.TextDecoder = TextDecoder;
      window.eval(fs.readFileSync(path.join(__dirname, 'fixtures/cmp_bridge.js'), 'utf8'));
      window.saveTransfer.getSkins = async () => ({ skins: [{ id: 'cmp', name: 'Spicy Garlic', colors: {} }], warnings: [] });
      window.saveTransfer.getSkinMascot = async () => ({ mascot: 'data:image/png;base64,AA==' });
      window.saveTransfer.checkForUpdates = async () => ({ updateAvailable: false });
      window.saveTransfer.discover = async () => [{ type: 'PS5', host: '192.168.0.125', hostId: '112233445566', firmware: '14230000', name: 'Receiver' }];
      window.saveTransfer.localProfiles = async () => ({ profiles: [] });
      window.saveTransfer.localSaves = async () => ({ entries: [save], warnings: [] });
      const storage = () => ({ libraryRoot: window.cmpFixture.settings.output, root: `${window.cmpFixture.settings.output}/Saves`,
        users: [{ id: accountId, name: 'Owner' }, { id: 'localfolder', name: 'LocalFolder' }], entries: [save], warnings: [] });
      window.saveTransfer.storageState = async () => storage();
      window.saveTransfer.storageInventory = async () => storage();
      const users = [{ id: '22aabbcc', name: 'Owner', accountId }];
      window.saveTransfer.inventory = async () => ({ entries: [save], users, root: '/profiles/Saves' });
      window.saveTransfer.upload = async value => { calls.uploads.push(JSON.parse(JSON.stringify(value))); };
      window.saveTransfer.confirm = async message => { calls.confirms.push(message); return confirm; };
      window.saveAccounts = { getState: async () => ({ accounts: [{ id: accountId, name: 'Saved Owner' }], displayMode: 'name' }) };
    },
  });
  t.after(() => dom.window.close());
  await new Promise(resolve => dom.window.addEventListener('load', resolve, { once: true }));
  const { window } = dom, { document } = window;
  const el = id => document.getElementById(id);
  await until(() => document.body.dataset.layout === 'cmp');
  el('discoverBtn').click();
  await until(() => document.querySelector('#consoleLocatorRows input[data-role="ofw"]'));
  document.querySelector('#consoleLocatorRows input[data-role="ofw"]').click();
  // A browse of the receiving PS5: it already has PPSA12345 for this user.
  window.cmpFixture.emit({ type: 'entries', users: [{ id: '22aabbcc', name: 'Owner', accountId }], entries: [
    { id: 7, title: 'PPSA12345', kind: 'save', owner: '22aabbcc', size: 4096, downloaded: true },
    { id: 8, title: 'PPSA99999', kind: 'save', owner: '22aabbcc', size: 4096, downloaded: false },
  ] });
  window.cmpFixture.emit({ type: 'status', message: 'Transfer stopped.' });
  document.querySelector('[data-page="library"]').click();
  await until(() => document.querySelector('#cmpLibraryTree .cmp-file-open') && !el('refreshMySavesBtn').disabled);
  document.querySelector('#cmpLibraryTree .cmp-file-open').click();
  el('uploadSaveBtn').click();
  await until(() => !el('confirmUploadBtn').hidden);
  return { window, document, el, calls, errors };
}

test('a save the PS5 already has is flagged before the upload starts', async t => {
  const f = await uploadFixture(t, { confirm: false });
  f.el('confirmUploadBtn').click();
  await until(() => f.calls.confirms.length);
  assert.match(f.calls.confirms[0], /The last save list read from this PS5 includes Adventure \(PPSA12345\)/);
  await until(() => /skips it/.test(f.el('status').textContent));
  assert.deepEqual(f.calls.uploads, []);
  assert.equal(f.el('confirmUploadBtn').hidden, false);
  assert.deepEqual(f.errors, []);
});

test('"Send anyway" still sends a save the PS5 may already have', async t => {
  const f = await uploadFixture(t, { confirm: true });
  f.el('confirmUploadBtn').click();
  await until(() => f.calls.uploads.length);
  assert.equal(f.calls.confirms.length, 1);
  assert.deepEqual(f.calls.uploads[0].entryIds, [save.id]);
  assert.deepEqual(f.errors, []);
});
