// GarlicTransfer Enhanced: translated backend texts, in-app dialogs, transfer
// steps in the activity log, hidden emulated consoles, menu placement and
// in-place updates.
const test = require('node:test');
const assert = require('node:assert/strict');
const crypto = require('node:crypto');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { JSDOM, ResourceLoader } = require('jsdom');

const root = path.join(__dirname, '../..');
const i18n = require('../../electron/i18n.js');
require('../../electron/locales/all.cjs');
const backend = require('../../electron/enhanced/backend_text.js');
const log = require('../../electron/enhanced/activity_log.js');
const consoleInfo = require('../../electron/console_info.js');
const autoUpdate = require('../../electron/enhanced/auto_update.cjs');
const { checkForUpdates } = require('../../electron/updates.cjs');
const source = new Set(require('../../electron/locales/source.json'));

const REPO = 'https://github.com/Rival99900/GarlicTransferEnhanced';

function withLanguage(t, language) {
  globalThis.GarlicI18n = i18n;
  i18n.setLanguage(language);
  t.after(() => { i18n.setLanguage('en'); delete globalThis.GarlicI18n; });
}

test('every backend text and pattern template is in the catalog', () => {
  for (const key of [...backend.KEYS, ...backend.templates()]) assert.ok(source.has(key), key);
});

test('every fixed backend status line reaches the catalog', () => {
  const messages = [];
  for (const file of fs.readdirSync(path.join(root, 'poc')).filter(name => name.endsWith('.py'))) {
    const text = fs.readFileSync(path.join(root, 'poc', file), 'utf8');
    for (const match of text.matchAll(/emit\("(?:status|ready|done)"[^)]*?message="([^"{]+)"/g)) messages.push(match[1]);
  }
  const main = fs.readFileSync(path.join(root, 'electron/main.cjs'), 'utf8');
  for (const match of main.matchAll(/send\('(?:status|done|ready)', \{[^}]*?message: '([^']+)'/g)) messages.push(match[1]);
  assert.ok(messages.length > 10);
  for (const message of messages) assert.ok(source.has(message), message);
});

test('backend texts are translated, with their values, and IPC wrappers are removed', t => {
  withLanguage(t, 'fr');
  assert.equal(backend.text('Pairing listener ready. Select GarlicTransfer Pairing on the PS5.'),
    'Appairage prêt. Sur la PS5, choisissez GarlicTransfer Pairing.');
  assert.equal(backend.text('Downloading entry 12 (2/5).'), i18n.t('Downloading entry {0} ({1}/{2}).').replace('{0}', '12').replace('{1}', '2').replace('{2}', '5'));
  assert.match(backend.text('Metadata ready in /tmp/x; found 3 previously downloaded saves. Console is rebooting.'), /\(3 déjà dans la bibliothèque\)/);
  assert.equal(backend.text('The key oracle sent no keys (EOFError: 0/40 bytes); asking again in 10 s.'),
    'L’oracle de clés n’a envoyé aucune clé ; nouvelle demande dans 10 s.');
  assert.match(backend.text('The PS5 stopped waiting, which is normal after a minute: its request is saved. Waiting for the pairing keys, up to 10 min.'), /jusqu’à 10 min\.$/);
  assert.match(backend.text('The PS5 disconnected too early (the PS5 left). Still listening: select GarlicTransfer Pairing on the PS5 again.'), /^La PS5 s’est déconnectée trop tôt\./);
  const wrapped = "Impossible de lancer l’envoi : Error invoking remote method 'transfer:upload': Error: another transfer is already running";
  assert.equal(backend.clean(wrapped), 'Impossible de lancer l’envoi : Un autre transfert est encore en cours. Attendez qu’il se termine ou cliquez sur Annuler.');
  assert.equal(backend.clean('Nothing to change.'), 'Nothing to change.');
});

test('the in-app dialog answers like the native one and opens one at a time', async () => {
  const dom = new JSDOM('<!doctype html><body></body>', { resources: new ResourceLoader({ userAgent: 'Mozilla/5.0 Electron/28.3.3' }) });
  const { window } = dom;
  window.HTMLDialogElement.prototype.showModal = function showModal() { this.open = true; };
  window.HTMLDialogElement.prototype.close = function close() { this.open = false; this.dispatchEvent(new window.Event('close')); };
  delete require.cache[require.resolve('../../electron/enhanced/app_dialog.js')];
  const previous = globalThis.window;
  globalThis.window = window;
  const dialogs = require('../../electron/enhanced/app_dialog.js');
  globalThis.window = previous;
  assert.equal(dialogs.supported(window.document), true);
  assert.equal(dialogs.supported(new JSDOM('').window.document), false, 'jsdom tests keep the native confirmation');
  const first = dialogs.confirm('Close Data Transfer?', { document: window.document });
  const second = dialogs.confirm('Forget pairings?', { document: window.document, danger: true, confirmLabel: 'Forget pairings' });
  await new Promise(resolve => setImmediate(resolve));
  let open = window.document.querySelectorAll('dialog.app-dialog');
  assert.equal(open.length, 1);
  assert.equal(open[0].querySelector('.app-dialog-message').textContent, 'Close Data Transfer?');
  assert.equal(window.document.activeElement.value, 'cancel', 'Cancel has focus');
  open[0].querySelector('button[value="confirm"]').click();
  assert.equal(await first, true);
  await new Promise(resolve => setImmediate(resolve));
  open = window.document.querySelectorAll('dialog.app-dialog');
  assert.equal(open.length, 1);
  assert.equal(open[0].querySelector('button[value="confirm"]').className, 'btn-danger');
  open[0].dispatchEvent(new window.Event('cancel', { cancelable: true }));
  assert.equal(await second, false);
  assert.equal(window.document.querySelectorAll('dialog').length, 0);
  dom.window.close();
});

test('after the saves are sent, the PS5 closing the connection is normal', t => {
  t.after(() => log.setContext({ closing: '' }));
  assert.equal(log.describe('[data] session ended: connection closed after 0/24 bytes').level, 'error');
  log.setContext({ closing: 'upload' });
  const first = log.describe('[data] session ended: connection closed after 0/24 bytes');
  assert.equal(first.level, 'success');
  assert.match(first.text, /after receiving the saves.*normal/);
  assert.equal(log.describe('[cmd] session ended: EOF').technical, true, 'one plain sentence, then details');
  log.setContext({ closing: 'download' });
  assert.match(log.describe('[cmd] session ended: EOF').text, /close Data Transfer.*normal/);
  log.setContext({ closing: '' });
  assert.equal(log.describe('[tcp] waiting for the next command connection on 1004').technical, true);
  assert.match(log.describe('[tcp] source listening on 1004; select GarlicTransfer on the PS5').text, /choose GarlicTransfer/);
});

test('transfer steps are coloured entries that keep their English text for Copy', () => {
  const { document } = new JSDOM('<div id="log"></div>').window;
  const container = document.getElementById('log');
  const row = log.appendStep(container, { raw: 'Save list received: 4 save(s).', text: 'Liste reçue.', level: 'success' });
  assert.equal(row.className, 'log-entry log-success');
  assert.equal(row.querySelector('.log-text').textContent, 'Liste reçue.');
  assert.match(log.rawText(container), /\[step\] Save list received: 4 save\(s\)\./);
  const step = log.appendStep(container, { raw: 'Downloading save metadata.', text: 'Téléchargement des métadonnées.' });
  assert.equal(step.dataset.level, 'step');
  assert.equal(step.querySelector('.log-icon').textContent, '›');
});

test('the console GarlicTransfer emulates is never listed as a PS5', () => {
  const consoles = consoleInfo.normalizeConsoles([
    { host: '192.168.1.186', type: 'PS5', name: 'GarlicTransfer', hostId: '020000000001', firmware: '14.40' },
    { host: '192.168.1.20', type: 'PS5', name: 'Living room', hostId: 'A1B2C3D4E5F6', firmware: '14.40' },
  ]);
  assert.deepEqual(consoles.map(item => item.name), ['Living room']);
  assert.equal(consoleInfo.isEmulatedConsole({ hostId: ' 020000000001 ' }), true);
});

test('a menu that would leave the window opens toward the left', () => {
  const dom = new JSDOM('<div class="page-scroll"><div class="dropdown"><button>More</button><div class="dropdown-content" hidden></div></div></div>');
  const { window } = dom;
  const document = window.document;
  const menu = document.querySelector('.dropdown-content');
  const rects = { menu: { left: 1180, right: 1370, top: 300, bottom: 420, height: 120 } };
  Object.defineProperty(window, 'innerWidth', { value: 1280 });
  Object.defineProperty(window, 'innerHeight', { value: 720 });
  document.querySelector('.page-scroll').getBoundingClientRect = () => ({ left: 200, right: 1280, top: 44, bottom: 720 });
  menu.parentElement.getBoundingClientRect = () => ({ top: 260, bottom: 295 });
  menu.getBoundingClientRect = () => (menu.classList.contains('align-end') ? { ...rects.menu, left: 1000, right: 1190 } : rects.menu);
  globalThis.window = window;
  globalThis.document = document;
  delete require.cache[require.resolve('../../electron/enhanced/ui.js')];
  const ui = require('../../electron/enhanced/ui.js');
  delete globalThis.window;
  delete globalThis.document;
  menu.hidden = false;
  ui.placeMenu(menu);
  assert.equal(menu.classList.contains('align-end'), true);
  assert.equal(menu.classList.contains('open-up'), false);
  dom.window.close();
});

// Update fixtures ------------------------------------------------------------

function sha256(buffer) { return crypto.createHash('sha256').update(buffer).digest('hex'); }
function body(buffer) {
  let sent = false;
  return { getReader: () => ({ read: async () => (sent ? { done: true } : (sent = true, { done: false, value: new Uint8Array(buffer) })) }) };
}
function update(name, extra = {}) {
  return {
    updateAvailable: true, downloadMatched: true, latestVersion: '0.4.31', assetName: name,
    downloadUrl: `${REPO}/releases/download/v0.4.31/${name}`, assetDigest: '', checksumUrl: '', ...extra,
  };
}

test('each copy knows how it can update itself', () => {
  assert.equal(autoUpdate.installKind({ platform: 'win32', env: {} }), 'installer');
  assert.equal(autoUpdate.installKind({ platform: 'win32', env: { PORTABLE_EXECUTABLE_FILE: 'C:\\Apps\\GT.exe' } }), 'portable');
  assert.equal(autoUpdate.installKind({ platform: 'linux', env: { APPIMAGE: '/home/a/GT.AppImage' } }), 'appimage');
  assert.equal(autoUpdate.installKind({ platform: 'linux', env: {} }), 'manual', '.deb opens the release page');
  assert.equal(autoUpdate.installKind({ platform: 'darwin', env: {} }), 'manual');
  assert.equal(autoUpdate.installKind({ platform: 'win32', env: {}, packaged: false }), 'manual');
  assert.equal(autoUpdate.assetKind('GarlicTransferEnhanced-0.4.31-win-x64.exe'), 'installer');
  assert.equal(autoUpdate.assetKind('GarlicTransferEnhanced-0.4.31-win-x64-portable.exe'), 'portable');
  assert.equal(autoUpdate.assetKind('GarlicTransferEnhanced-0.4.31-linux-x86_64.AppImage'), 'appimage');
  const digest = `sha256:${'a'.repeat(64)}`;
  assert.equal(autoUpdate.canInstall(update('GarlicTransferEnhanced-0.4.31-win-x64.exe', { assetDigest: digest }), 'installer'), true);
  assert.equal(autoUpdate.canInstall(update('GarlicTransferEnhanced-0.4.31-win-x64.exe', { assetDigest: digest }), 'portable'), false);
  assert.equal(autoUpdate.canInstall(update('GarlicTransferEnhanced-0.4.31-win-x64.exe'), 'installer'), false, 'no checksum, no install');
  assert.equal(autoUpdate.canInstall(update('GarlicTransferEnhanced-0.4.31-win-x64.exe', {
    assetDigest: digest, downloadUrl: 'https://example.com/GarlicTransferEnhanced-0.4.31-win-x64.exe' }), 'installer'), false);
});

test('update checks report the GitHub checksum and the latest.yml of the platform', async () => {
  const name = 'GarlicTransferEnhanced-0.4.31-win-x64.exe';
  const result = await checkForUpdates('0.4.30', { platform: 'win32', arch: 'x64', fetchImpl: async () => ({ ok: true, status: 200, json: async () => ({
    tag_name: 'v0.4.31', html_url: `${REPO}/releases/tag/v0.4.31`, draft: false, prerelease: false,
    assets: [
      { name, size: 90000000, digest: `sha256:${'B'.repeat(64)}`, browser_download_url: `${REPO}/releases/download/v0.4.31/${name}` },
      { name: 'latest.yml', browser_download_url: `${REPO}/releases/download/v0.4.31/latest.yml` },
    ] }) }) });
  assert.equal(result.assetName, name);
  assert.equal(result.assetSize, 90000000);
  assert.equal(result.assetDigest, `sha256:${'b'.repeat(64)}`);
  assert.equal(result.checksumUrl, `${REPO}/releases/download/v0.4.31/latest.yml`);
});

test('an update is saved only when its checksum matches', async t => {
  const directory = fs.mkdtempSync(path.join(os.tmpdir(), 'gte-update-'));
  t.after(() => fs.rmSync(directory, { recursive: true, force: true }));
  const name = 'GarlicTransferEnhanced-0.4.31-win-x64.exe';
  const content = Buffer.from('new setup');
  const fetchImpl = async () => ({ ok: true, status: 200, headers: { get: () => String(content.length) }, body: body(content) });
  const progress = [];
  const file = await autoUpdate.downloadUpdate(update(name, { assetDigest: `sha256:${sha256(content)}` }),
    { fetchImpl, directory, onProgress: value => progress.push(value) });
  assert.equal(fs.readFileSync(file, 'utf8'), 'new setup');
  assert.deepEqual(progress.at(-1), { received: content.length, total: content.length });
  await assert.rejects(autoUpdate.downloadUpdate(update(name, { assetDigest: `sha256:${'0'.repeat(64)}` }), { fetchImpl, directory }),
    /damaged/);
  assert.equal(fs.existsSync(`${path.join(directory, name)}.partial`), false);
});

test('latest.yml gives the SHA-512 when GitHub has no digest', async t => {
  const directory = fs.mkdtempSync(path.join(os.tmpdir(), 'gte-update-'));
  t.after(() => fs.rmSync(directory, { recursive: true, force: true }));
  const name = 'GarlicTransferEnhanced-0.4.31-linux-x86_64.AppImage';
  const content = Buffer.from('appimage');
  const sha512 = crypto.createHash('sha512').update(content).digest('base64');
  const yaml = `version: 0.4.31\nfiles:\n  - url: ${name}\n    sha512: ${sha512}\n    size: 8\npath: ${name}\nsha512: ${sha512}\n`;
  assert.equal(autoUpdate.checksumFromYaml(yaml, name), `sha512:${sha512}`);
  assert.equal(autoUpdate.checksumFromYaml(yaml, 'other.AppImage'), '');
  const checksumUrl = `${REPO}/releases/download/v0.4.31/latest-linux.yml`;
  const fetchImpl = async url => (url === checksumUrl
    ? { ok: true, status: 200, text: async () => yaml }
    : { ok: true, status: 200, headers: { get: () => null }, body: body(content) });
  const file = await autoUpdate.downloadUpdate(update(name, { checksumUrl }), { fetchImpl, directory });
  assert.equal(fs.readFileSync(file, 'utf8'), 'appimage');
});

test('installing starts the right updater and replaces portable copies after the app closes', t => {
  const directory = fs.mkdtempSync(path.join(os.tmpdir(), 'gte-install-'));
  t.after(() => fs.rmSync(directory, { recursive: true, force: true }));
  const calls = [];
  const spawnImpl = (command, args, options) => { calls.push({ command, args, options }); return { unref() {} }; };
  const setup = path.join(directory, 'GarlicTransferEnhanced-0.4.31-win-x64.exe');
  fs.writeFileSync(setup, 'setup');
  autoUpdate.installUpdate(setup, 'installer', { spawnImpl });
  assert.deepEqual(calls[0].args, ['/S', '--updated', '--force-run']);
  assert.equal(calls[0].options.detached, true);

  const portable = path.join(directory, 'GarlicTransferEnhanced-0.4.31-win-x64-portable.exe');
  fs.writeFileSync(portable, 'portable');
  autoUpdate.installUpdate(portable, 'portable', { spawnImpl, env: { PORTABLE_EXECUTABLE_FILE: 'C:\\Games\\GarlicTransferEnhanced.exe' } });
  assert.equal(calls[1].command, 'cmd.exe');
  const script = fs.readFileSync(calls[1].args.at(-1), 'utf8');
  assert.match(script, /set "DST=C:\\Games\\GarlicTransferEnhanced\.exe"/);
  assert.match(script, /copy \/Y "%SRC%" "%DST%"/);
  assert.match(script, /start "" "%DST%"/);
  assert.throws(() => autoUpdate.portableScript(portable, 'C:\\100%\\GT.exe'), /cannot be updated automatically/);

  const appImage = path.join(directory, 'GarlicTransferEnhanced.AppImage');
  fs.writeFileSync(appImage, 'old');
  const downloaded = path.join(directory, 'new.AppImage');
  fs.writeFileSync(downloaded, 'new');
  autoUpdate.installUpdate(downloaded, 'appimage', { spawnImpl, env: { APPIMAGE: appImage } });
  assert.equal(fs.readFileSync(appImage, 'utf8'), 'new');
  // Windows has no execute bits; the AppImage only runs on Linux anyway.
  if (process.platform !== 'win32') assert.equal(fs.statSync(appImage).mode & 0o111, 0o111);
  assert.equal(calls[2].command, '/bin/sh');
  assert.equal(calls[2].args.at(-1), appImage);
  fs.writeFileSync(downloaded, 'new');
  assert.throws(() => autoUpdate.installUpdate(downloaded, 'manual', { spawnImpl }), /cannot install updates by itself/);
});
