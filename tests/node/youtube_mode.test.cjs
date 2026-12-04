const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { JSDOM, VirtualConsole } = require('jsdom');
const { create } = require('../../electron/youtube_mode.js');

const root = path.resolve(__dirname, '../..');
const pause = () => new Promise(resolve => setTimeout(resolve, 5));

// Function = Privacy Fixture
async function fixture(t, { enabled = false, save = async value => value } = {}) {
  const dom = new JSDOM('<!doctype html><html><body><input id="youtubeMode" type="checkbox"><p id="youtubeModeStatus" role="status"></p></body></html>', {
    url: `file:///demo/index.html?youtubeMode=${enabled ? 1 : 0}`,
  });
  dom.window.GarlicPrivateText = require('../../electron/enhanced/private_text.js');
  const privacy = create(dom.window.document, { bridge: { setYouTubeMode: save } });
  t.after(() => { privacy.destroy(); dom.window.close(); });
  await pause();
  return { window: dom.window, document: dom.window.document, privacy };
}

// Function = Example Option
function option(document, select, { value = '0102030405060708', text = 'Demo Player', label } = {}) {
  const item = document.createElement('option');
  if (value !== null) item.value = value;
  item.textContent = text;
  if (label !== undefined) item.label = label;
  item.dataset.name = 'Actual demo name';
  item.title = '0102030405060708';
  select.appendChild(item);
  return item;
}

test('the startup flag applies before personal content is added', async t => {
  const f = await fixture(t, { enabled: true });
  assert.equal(f.privacy.enabled, true);
  assert.equal(f.document.documentElement.classList.contains('youtube-mode'), true);
  assert.equal(f.document.getElementById('youtubeMode').checked, true);
  const input = f.document.createElement('input'); input.id = 'oracleHost'; input.value = '192.0.2.10';
  f.document.body.appendChild(input);
  assert.equal(input.value, '192.0.2.10');
});

test('the idle watcher does no tree scans while Privacy mode is off', async t => {
  const f = await fixture(t);
  let scans = 0;
  const documentQuery = f.document.querySelectorAll.bind(f.document);
  const elementQuery = f.window.Element.prototype.querySelectorAll;
  t.mock.method(f.document, 'querySelectorAll', (...args) => { scans++; return documentQuery(...args); });
  t.mock.method(f.window.Element.prototype, 'querySelectorAll', function (...args) { scans++; return elementQuery.apply(this, args); });
  const rows = f.document.createDocumentFragment();
  for (let index = 0; index < 1000; index++) {
    const row = f.document.createElement('button'); row.className = 'cmp-file-open'; row.textContent = `sdimg_Demo_${index}`;
    rows.appendChild(row);
  }
  f.document.body.appendChild(rows);
  await pause();
  assert.equal(scans, 0);
  f.privacy.setEnabled(true);
  f.privacy.setEnabled(false);
  scans = 0;
  f.document.body.lastChild.textContent = 'sdimg_Updated';
  f.document.body.lastChild.title = 'Demo personal tooltip';
  await pause();
  assert.equal(scans, 0);
  assert.equal(f.document.body.lastChild.title, 'Demo personal tooltip');
});

test('enabling privacy synchronously masks content added while its watcher was off', async t => {
  const f = await fixture(t);
  const select = f.document.createElement('select'); select.id = 'targetAccountSelect'; f.document.body.appendChild(select);
  const item = option(f.document, select);
  const path = f.document.createElement('strong'); path.id = 'editorFileName'; path.textContent = 'C:\\Demo\\private-folder\\save.dat';
  f.document.body.appendChild(path);
  await pause();
  assert.equal(item.label, 'Demo Player');
  assert.equal(item.title, '0102030405060708');
  assert.equal(path.hasAttribute('data-youtube-path'), false);
  f.privacy.setEnabled(true);
  assert.equal(f.document.documentElement.classList.contains('youtube-mode'), true);
  assert.equal(item.label, 'Account 1');
  assert.equal(item.title, 'Hidden in Privacy mode');
  assert.equal(path.hasAttribute('data-youtube-path'), true);
  const next = option(f.document, select, { value: '1020304050607080', text: 'Another demo account' });
  await pause();
  assert.equal(next.label, 'Account 2');
  assert.equal(next.title, 'Hidden in Privacy mode');
});

test('one successful privacy activation scans the document once', async t => {
  let finish;
  const f = await fixture(t, { save: value => new Promise(resolve => { finish = () => resolve(value); }) });
  const selectors = [], changes = [];
  const query = f.document.querySelectorAll.bind(f.document);
  t.mock.method(f.document, 'querySelectorAll', selector => { selectors.push(selector); return query(selector); });
  f.document.addEventListener('youtube-mode-changed', event => changes.push(event.detail.enabled));
  const saved = f.privacy.setPreference(true);
  assert.equal(selectors.length, 4);
  assert.deepEqual(changes, [true]);
  finish();
  assert.equal(await saved, true);
  await pause();
  assert.equal(selectors.length, 4);
  assert.deepEqual(changes, [true]);
});

test('native select labels hide names without changing text, values or metadata', async t => {
  const f = await fixture(t, { enabled: true });
  for (const id of ['consoleSelect', 'cmpUserSelect', 'localUserSelect', 'userSelect', 'targetAccountSelect', 'resignAccountSelect', 'uploadSaveSelect']) {
    const select = f.document.createElement('select'); select.id = id; f.document.body.appendChild(select);
    const selected = option(f.document, select);
    select.value = selected.value;
    const other = option(f.document, select, { value: '__other__', text: 'Other…' });
    await pause();
    assert.match(selected.label, /^(?:Console|User|Account|Save) 1$/);
    assert.equal(selected.textContent, 'Demo Player');
    assert.equal(selected.value, '0102030405060708');
    assert.equal(selected.dataset.name, 'Actual demo name');
    assert.equal(select.value, '0102030405060708');
    assert.equal(other.label, 'Other…');
    assert.equal(selected.title, 'Hidden in Privacy mode');
  }
});

test('save choices keep their useful names while account details remain private', async t => {
  const f = await fixture(t, { enabled: true });
  const select = f.document.createElement('select'); select.id = 'uploadSaveSelect'; f.document.body.appendChild(select);
  const item = option(f.document, select, { value: '0102030405060708/PPSA12345', text: 'Demo Game — Demo Player — entry 0102030405060708/PPSA12345' });
  item.dataset.privacyLabel = 'Demo Game (PPSA12345)';
  await pause();
  assert.equal(item.label, 'Demo Game (PPSA12345)');
  assert.equal(item.value, '0102030405060708/PPSA12345');
  assert.match(item.textContent, /Demo Player/);
  item.dataset.privacyLabel = 'External: sdimg_SaveSlot';
  await pause();
  assert.equal(item.label, 'External: sdimg_SaveSlot');
  f.privacy.setEnabled(false);
  assert.equal(item.hasAttribute('label'), false);
  assert.match(item.label, /Demo Player/);
});

test('turning privacy off restores explicit labels, implicit values and empty titles', async t => {
  const f = await fixture(t, { enabled: true });
  const select = f.document.createElement('select'); select.id = 'targetAccountSelect'; f.document.body.appendChild(select);
  const explicit = option(f.document, select, { label: 'Display nickname' });
  const implicit = option(f.document, select, { value: null, text: 'Implicit demo value' });
  const empty = f.document.createElement('span'); empty.title = ''; f.document.body.appendChild(empty);
  await pause();
  assert.equal(implicit.value, 'Implicit demo value');
  f.privacy.setEnabled(false);
  assert.equal(explicit.getAttribute('label'), 'Display nickname');
  assert.equal(implicit.hasAttribute('label'), false);
  assert.equal(implicit.value, 'Implicit demo value');
  assert.equal(explicit.title, '0102030405060708');
  assert.equal(empty.title, '');
});

test('new option labels and tooltips remain private and restore their latest values', async t => {
  const f = await fixture(t, { enabled: true });
  const select = f.document.createElement('select'); select.id = 'resignAccountSelect'; f.document.body.appendChild(select);
  const item = option(f.document, select);
  await pause();
  item.textContent = 'Renamed demo account'; item.label = 'New display label'; item.title = 'Updated demo tooltip';
  await pause();
  assert.equal(item.label, 'Account 1');
  assert.equal(item.textContent, 'Renamed demo account');
  assert.equal(item.title, 'Hidden in Privacy mode');
  f.privacy.setEnabled(false);
  assert.equal(item.label, 'New display label');
  assert.equal(item.title, 'Updated demo tooltip');
});

for (const settleRemoval of [false, true]) test(`detached controls restore before reuse with privacy off (${settleRemoval ? 'settled' : 'queued'} removal)`, async t => {
  const f = await fixture(t, { enabled: true });
  const select = f.document.createElement('select'); select.id = 'targetAccountSelect'; f.document.body.appendChild(select);
  const item = option(f.document, select, { label: 'Demo nickname' });
  await pause();
  assert.equal(item.label, 'Account 1');
  select.remove();
  if (settleRemoval) await pause();
  f.privacy.setEnabled(false);
  f.document.body.appendChild(select);
  assert.equal(item.label, 'Demo nickname');
  assert.equal(item.title, '0102030405060708');
  assert.equal(item.textContent, 'Demo Player');
  assert.equal(item.value, '0102030405060708');
  await pause();
  assert.equal(item.label, 'Demo nickname');
  f.privacy.setEnabled(true);
  assert.equal(item.label, 'Account 1');
  assert.equal(item.title, 'Hidden in Privacy mode');
});

test('console option clones retain their real label when rediscovered and privacy is turned off', async t => {
  const f = await fixture(t, { enabled: true });
  const select = f.document.createElement('select'); select.id = 'consoleSelect'; f.document.body.appendChild(select);
  const original = option(f.document, select, { value: '192.0.2.10', text: 'Demo console — 192.0.2.10', label: 'Saved demo console' });
  await pause();
  const clone = f.privacy.cloneOption(original);
  assert.equal(clone.label, 'Saved demo console');
  assert.equal(clone.title, '0102030405060708');
  select.replaceChildren(clone);
  await pause();
  assert.equal(clone.label, 'Console 1');
  f.privacy.setEnabled(false);
  assert.equal(clone.label, 'Saved demo console');
  assert.equal(clone.textContent, 'Demo console — 192.0.2.10');
});

test('masked manual input remains editable without changing its type or caret', async t => {
  const f = await fixture(t);
  const input = f.document.createElement('input'); input.id = 'resignAccountId'; input.value = '0102030405060708';
  f.document.body.appendChild(input); input.focus(); input.setSelectionRange(3, 7);
  f.privacy.setEnabled(true);
  assert.equal(input.type, 'text');
  assert.equal(input.value, '0102030405060708');
  assert.equal(f.document.activeElement, input);
  assert.equal(input.selectionStart, 3); assert.equal(input.selectionEnd, 7);
});

test('privacy turns on immediately and turns off only after persistence succeeds', async t => {
  let finish;
  const values = [], f = await fixture(t, { save: value => { values.push(value); return new Promise(resolve => { finish = resolve; }); } });
  const on = f.privacy.setPreference(true);
  assert.equal(f.privacy.enabled, true);
  assert.equal(f.document.getElementById('youtubeMode').disabled, true);
  finish(true); assert.equal(await on, true);
  const off = f.privacy.setPreference(false);
  assert.equal(f.privacy.enabled, true);
  assert.equal(f.document.getElementById('youtubeMode').checked, true);
  finish({ youtubeMode: false }); assert.equal(await off, true);
  assert.equal(f.privacy.enabled, false);
  assert.deepEqual(values, [true, false]);
});

test('persistence failures never reveal details or a private configuration path', async t => {
  const f = await fixture(t, { save: async () => { throw new Error('Could not write C:\\Demo\\private-folder\\config.ini'); } });
  assert.equal(await f.privacy.setPreference(true), false);
  assert.equal(f.privacy.enabled, true);
  assert.equal(await f.privacy.setPreference(false), false);
  assert.equal(f.privacy.enabled, true);
  assert.equal(f.document.getElementById('youtubeMode').checked, true);
  assert.equal(f.document.getElementById('youtubeModeStatus').textContent.includes('private-folder'), false);
  const select = f.document.createElement('select'); select.id = 'targetAccountSelect'; f.document.body.appendChild(select);
  const item = option(f.document, select);
  await pause();
  assert.equal(item.label, 'Account 1');
  assert.equal(item.title, 'Hidden in Privacy mode');
});

test('a missing persistence bridge keeps requested privacy enabled', async t => {
  const f = await fixture(t, { save: null });
  assert.equal(await f.privacy.setPreference(true), false);
  assert.equal(f.privacy.enabled, true);
});

test('incremental progress and row updates do not rebuild the page or replace log nodes', async t => {
  const f = await fixture(t, { enabled: true });
  const log = f.document.createElement('pre'); log.id = 'log';
  const line = f.document.createTextNode('Demo account 0102030405060708: 1 byte'); log.appendChild(line); f.document.body.appendChild(log);
  const row = f.document.createElement('button'); f.document.body.appendChild(row);
  await pause();
  let scans = 0;
  const select = f.document.querySelectorAll.bind(f.document);
  t.mock.method(f.document, 'querySelectorAll', (...args) => { scans++; return select(...args); });
  for (let count = 2; count < 100; count++) { line.data = `Demo account 0102030405060708: ${count} bytes`; row.setAttribute('aria-selected', String(count % 2)); }
  await pause();
  assert.equal(scans, 0);
  assert.equal(log.firstChild, line);
  assert.match(log.textContent, /99 bytes/);
  assert.equal(f.privacy.copyText(log.textContent), 'Demo account [hidden]: 99 bytes');
  f.privacy.setEnabled(false);
  assert.equal(f.privacy.copyText(log.textContent), log.textContent);
});

test('personal fields, dialogs and paths stay blurred across layout changes; the log stays readable', async t => {
  const f = await fixture(t, { enabled: true });
  const style = f.document.createElement('style'); style.textContent = fs.readFileSync(path.join(root, 'electron/youtube_mode.css'), 'utf8');
  f.document.head.appendChild(style);
  f.document.body.insertAdjacentHTML('beforeend', `
    <input id="oracleHost" value="192.0.2.10"><input id="resignAccountId" value="0102030405060708">
    <span id="workspaceAccountId">Demo Player</span><p id="saveStoragePath">C:\\Demo\\Saves</p>
    <pre id="log">Demo raw transfer metadata</pre><pre id="mySavesLog">Demo save metadata</pre>
    <p id="importWarning">Replace Demo Player's file?</p><p id="pairingState">Demo connection 192.0.2.10</p>
    <p id="workspaceBatchWarning">Could not inspect C:\\Demo\\file</p>
    <div class="cmp-file-placeholder"><span class="cmp-tree-label">C:\\Demo\\external-save</span></div>
    <table><tbody id="workspaceFiles"><tr><td>Demo save filename</td><td>123 B</td></tr></tbody></table>
    <button class="cmp-file-open">sdimg_SaveSlot</button><span class="workspace-tree-label">sce_sys/param.sfo</span>
    <strong id="editorFileName">sdimg_SaveSlot/sce_sys/param.sfo</strong>
    <p id="localDownloadSessionStatus" role="status">Finish the download session to use local save actions.</p>
    <textarea id="fileEditor">Demo private file contents</textarea>
    <dialog><p id="resignResultSummary" data-youtube-private>Account 0102030405060708</p></dialog>`);
  // GarlicTransfer Enhanced: the log and the notices stay readable; a notice
  // is blurred only while it shows an address, an ID or a path.
  const targets = ['#oracleHost', '#resignAccountId', '#workspaceAccountId', '#saveStoragePath',
    '#pairingState', '#workspaceBatchWarning', '.cmp-file-placeholder > .cmp-tree-label',
    '#fileEditor', '#resignResultSummary'];
  const visible = ['.cmp-file-open', '.workspace-tree-label', '#editorFileName', '#workspaceFiles td:first-child', '#localDownloadSessionStatus',
    '#log', '#mySavesLog', '#importWarning'];
  for (const layout of ['classic', 'cmp', 'ebt']) {
    f.document.body.dataset.layout = layout === 'classic' ? 'classic' : 'cmp';
    f.document.body.dataset.themeLayout = layout === 'ebt' ? 'ebt' : '';
    f.privacy.setEnabled(true);
    f.document.getElementById('resignAccountId').focus();
    for (const target of targets) assert.equal(f.window.getComputedStyle(f.document.querySelector(target)).filter, 'blur(7px)', `${layout}: ${target}`);
    for (const target of visible) assert.equal(f.window.getComputedStyle(f.document.querySelector(target)).filter, '', `${layout}: ${target}`);
    f.privacy.setEnabled(false);
    for (const target of targets) assert.equal(f.window.getComputedStyle(f.document.querySelector(target)).filter, '', `${layout}: ${target}`);
  }
  assert.equal(f.document.getElementById('oracleHost').value, '192.0.2.10');
  assert.equal(f.document.getElementById('fileEditor').value, 'Demo private file contents');
});

test('absolute file paths stay private when filenames and relative editor paths are visible', async t => {
  const f = await fixture(t, { enabled: true });
  const style = f.document.createElement('style'); style.textContent = fs.readFileSync(path.join(root, 'electron/youtube_mode.css'), 'utf8');
  f.document.head.appendChild(style);
  const heading = f.document.createElement('strong'); heading.id = 'editorFileName';
  heading.textContent = 'sdimg_SaveSlot/sce_sys/param.sfo'; f.document.body.appendChild(heading);
  await pause();
  assert.equal(f.window.getComputedStyle(heading).filter, '');
  heading.textContent = 'C:\\Demo\\private-folder\\sdimg_SaveSlot';
  await pause();
  assert.equal(f.window.getComputedStyle(heading).filter, 'blur(7px)');
  assert.equal(heading.textContent, 'C:\\Demo\\private-folder\\sdimg_SaveSlot');
  heading.textContent = 'sdimg_SaveSlot/game.dat';
  await pause();
  assert.equal(f.window.getComputedStyle(heading).filter, '');
  const table = f.document.createElement('table');
  table.innerHTML = '<tbody id="workspaceFiles"><tr><td>C:\\Demo\\private-folder\\save.dat</td><td>12 B</td></tr></tbody>';
  f.document.body.appendChild(table);
  await pause();
  assert.equal(f.window.getComputedStyle(table.querySelector('td')).filter, 'blur(7px)');
});

// Function = Browser Privacy Fixture
async function browser(t, fallback = false) {
  const copies = [], errors = [], virtualConsole = new VirtualConsole();
  virtualConsole.on('jsdomError', error => errors.push(error.message));
  const dom = new JSDOM(fs.readFileSync(path.join(root, 'electron/index.html'), 'utf8'), {
    url: `file://${path.join(root, 'electron/index.html')}?youtubeMode=1`, runScripts: 'dangerously', resources: 'usable', virtualConsole,
    beforeParse(window) {
      window.TextEncoder = TextEncoder; window.TextDecoder = TextDecoder;
      window.eval(fs.readFileSync(path.join(__dirname, 'fixtures/cmp_bridge.js'), 'utf8'));
      const loader = require('../../electron/skins.cjs'), bundled = path.join(root, 'electron/skins');
      window.saveTransfer.getSkins = async () => loader.loadSkins(bundled, '/nonexistent');
      window.saveTransfer.getSkinMascot = async id => loader.getSkinMascot(bundled, '/nonexistent', id);
      window.saveTransfer.checkForUpdates = async () => ({ updateAvailable: false });
      window.saveTransfer.setYouTubeMode = async value => value;
      Object.defineProperty(window.navigator, 'clipboard', { value: { writeText: async value => {
        if (fallback) throw new Error('Clipboard unavailable');
        copies.push(value);
      } } });
      window.document.execCommand = () => { copies.push(window.document.activeElement.value); return true; };
    },
  });
  t.after(() => { dom.window.close(); assert.deepEqual(errors, []); });
  await new Promise(resolve => dom.window.addEventListener('load', resolve, { once: true }));
  for (let count = 0; count < 200 && !dom.window.document.getElementById('appVersion').textContent; count++) await pause();
  assert.ok(dom.window.document.getElementById('appVersion').textContent);
  return { window: dom.window, document: dom.window.document, copies };
}

test('Privacy mode has one settings control and saves immediately', async t => {
  const f = await browser(t), checkbox = f.document.getElementById('youtubeMode');
  const sidebar = f.document.getElementById('privacySidebar');
  assert.equal(f.document.querySelectorAll('#youtubeMode').length, 1);
  assert.equal(f.document.querySelectorAll('#youtubeModeStatus').length, 1);
  assert.equal(sidebar.closest('#settingsPage'), f.document.getElementById('settingsPage'));
  assert.equal(sidebar.classList.contains('card'), true);
  assert.equal(f.document.querySelector('.sidebar > .nav').contains(sidebar), false);
  assert.match(sidebar.textContent, /Privacy mode/);
  assert.doesNotMatch(sidebar.textContent, /YouTube mode/);
  assert.match(f.document.getElementById('privacyModeHint').textContent, /Blurs names, IDs, network addresses and file paths/);
  const saved = [];
  f.window.saveTransfer.setYouTubeMode = async value => { saved.push(value); return value; };
  checkbox.checked = false;
  checkbox.dispatchEvent(new f.window.Event('change'));
  for (let count = 0; count < 200 && checkbox.disabled; count++) await pause();
  assert.deepEqual(saved, [false]);
  assert.equal(f.window.YouTubeMode.enabled, false);
  f.document.querySelector('.nav-item[data-page="settings"]').click();
  assert.equal(f.window.YouTubeMode.enabled, false);
  assert.equal(checkbox.isConnected, true);
});

for (const fallback of [false, true]) test(`privacy log copy uses neutral text through ${fallback ? 'fallback' : 'clipboard'} copying`, async t => {
  const f = await browser(t, fallback), log = f.document.getElementById('log');
  log.textContent = 'Demo account 0102030405060708 at C:\\Demo\\private-save';
  f.document.getElementById('logCopyBtn').click();
  for (let count = 0; count < 200 && !f.copies.length; count++) await pause();
  assert.deepEqual(f.copies, ['Demo account [hidden] at [hidden]']);
  assert.match(log.textContent, /0102030405060708/);
});

test('turning privacy on while clipboard access fails also protects fallback copying', async t => {
  const f = await browser(t, true), log = f.document.getElementById('log');
  log.textContent = 'Demo private account 0102030405060708';
  f.window.YouTubeMode.setEnabled(false);
  f.document.getElementById('logCopyBtn').click();
  f.window.YouTubeMode.setEnabled(true);
  for (let count = 0; count < 200 && !f.copies.length; count++) await pause();
  assert.deepEqual(f.copies, ['Demo private account [hidden]']);
});
