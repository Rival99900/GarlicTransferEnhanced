// GarlicTransfer Enhanced: the saves folder check before an upload reads the
// PS5 user list (which needs a console restart).
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { JSDOM } = require('jsdom');
const { checkSavesFolder } = require('../../electron/enhanced/saves_folder.cjs');
const folderPaths = require('../../electron/folder_paths.js');

const HOST = 'a1b2c3d4e5f6';

function library(root, { saves = 0, manifest = false } = {}) {
  for (let index = 0; index < saves; index++) {
    const folder = path.join(root, 'Saves', '0102030405060708', `PPSA0000${index}`);
    fs.mkdirSync(folder, { recursive: true });
    fs.writeFileSync(path.join(folder, `sdimg_SAVE${index}`), 'encrypted');
  }
  if (manifest) {
    const file = folderPaths.consoleManifestPath(root, HOST);
    fs.mkdirSync(path.dirname(file), { recursive: true });
    fs.writeFileSync(file, '{}');
  }
  return root;
}

test('a wrong saves folder points to the folder that knows this PS5', t => {
  const base = fs.mkdtempSync(path.join(os.tmpdir(), 'gte-saves-'));
  t.after(() => fs.rmSync(base, { recursive: true, force: true }));
  const wrong = library(path.join(base, 'Garlic'), { saves: 2 });
  const right = library(path.join(base, 'GarlicTransferEnhanced'), { saves: 3, manifest: true });
  const empty = path.join(base, 'Empty'); fs.mkdirSync(empty);
  const result = checkSavesFolder({ root: wrong, hostId: HOST, places: [empty, right, wrong, path.join(base, 'missing')] });
  assert.equal(result.exists, true);
  assert.equal(result.saves, 2);
  assert.equal(result.manifest, false);
  assert.equal(result.ready, true);
  assert.deepEqual(result.candidates.map(item => [item.path, item.saves, item.manifest]), [[right, 3, true]]);
  const missing = checkSavesFolder({ root: path.join(base, 'nope'), hostId: HOST, places: [right] });
  assert.equal(missing.exists, false);
  assert.equal(missing.ready, false);
  const known = checkSavesFolder({ root: right, hostId: HOST, places: [wrong] });
  assert.equal(known.manifest, true);
  assert.deepEqual(known.candidates.map(item => item.path), [wrong]);
});

test('the choice dialog resolves the button clicked, or null for Cancel', async () => {
  const dom = new JSDOM('<body></body>');
  const dialogs = require('../../electron/enhanced/app_dialog.js');
  const HTMLDialog = dom.window.HTMLDialogElement.prototype;
  HTMLDialog.showModal ||= function showModal() { this.open = true; };
  HTMLDialog.close ||= function close() { this.open = false; };
  const choices = [{ value: 'use', label: 'Use it', primary: true }, { value: 'fetch', label: 'Read on the PS5' }];
  const picked = dialogs.choose('Folder?', { document: dom.window.document, choices });
  await new Promise(resolve => setTimeout(resolve, 0));
  const buttons = [...dom.window.document.querySelectorAll('.app-dialog-actions button')];
  assert.deepEqual(buttons.map(button => button.textContent), ['Use it', 'Read on the PS5', 'Cancel']);
  buttons[1].click();
  assert.equal(await picked, 'fetch');
  const cancelled = dialogs.choose('Folder?', { document: dom.window.document, choices });
  await new Promise(resolve => setTimeout(resolve, 0));
  dom.window.document.querySelector('.app-dialog-actions button:last-child').click();
  assert.equal(await cancelled, null);
});
