// GarlicTransfer Enhanced: translated backend texts, in-app dialogs, transfer
// steps in the activity log, hidden emulated consoles and menu placement.
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { JSDOM } = require('jsdom');

const root = path.join(__dirname, '../..');
const i18n = require('../../dist/ui/i18n.js');
require('../../scripts/locales.cjs');
const backend = require('../../dist/ui/enhanced/backend_text.js');
const log = require('../../dist/ui/enhanced/activity_log.js');
const consoleInfo = require('../../dist/ui/console_info.js');
const source = new Set(require('../../src/locales/source.json'));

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
  const transfer = fs.readFileSync(path.join(root, 'src-tauri/core/src/transfer.rs'), 'utf8');
  for (const match of transfer.matchAll(/(?:\.status\(|"message": )"([^"{]+)"/g)) messages.push(match[1]);
  assert.ok(messages.length > 8);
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
  // The errors of Tauri come without a wrapper.
  assert.match(backend.clean('GarlicSaves does not take sdimg_playline0: it is 507 MB, and its limit is 64 MB per file for now. Nothing was changed. Your own jailbroken PS5 has no such limit (Settings → Oracle).'),
    /^GarlicSaves n’accepte pas sdimg_playline0 : cette save fait 507 Mo, et sa limite est de 64 Mo/);
});

test('the in-app dialog answers like the native one and opens one at a time', async () => {
  const dom = new JSDOM('<!doctype html><body></body>');
  const { window } = dom;
  window.garlicApp = true;
  window.HTMLDialogElement.prototype.showModal = function showModal() { this.open = true; };
  window.HTMLDialogElement.prototype.close = function close() { this.open = false; this.dispatchEvent(new window.Event('close')); };
  delete require.cache[require.resolve('../../dist/ui/enhanced/app_dialog.js')];
  const previous = globalThis.window;
  globalThis.window = window;
  const dialogs = require('../../dist/ui/enhanced/app_dialog.js');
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
  delete require.cache[require.resolve('../../dist/ui/enhanced/ui.js')];
  const ui = require('../../dist/ui/enhanced/ui.js');
  delete globalThis.window;
  delete globalThis.document;
  menu.hidden = false;
  ui.placeMenu(menu);
  assert.equal(menu.classList.contains('align-end'), true);
  assert.equal(menu.classList.contains('open-up'), false);
  dom.window.close();
});
