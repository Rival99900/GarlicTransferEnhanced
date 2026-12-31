// Save Editor (0.6.3): the saves of the Library by account and slot, the messages
// that stay with their game, and the people behind the editors.
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { JSDOM } = require('jsdom');
const library = require('../../dist/ui/enhanced/save_editor_library.js');
const support = require('../../dist/ui/enhanced/save_editor_support.js');
const { createPage } = require('../../dist/ui/enhanced/save_editor_page.js');

const names = (editor, ...files) => files.map(file => library.nameOf(editor, file).name);
const save = (owner, file, more = {}) => ({ key: `${owner}/${file}`, owner, ownerName: owner, file, titleId: 'PPSA01547', title: 'Grand Theft Auto VI', ...more });

test('the files of each game have the name of their slot', () => {
  assert.deepEqual(names('gta-6', 'sdimg_SAVEDATASARC0000', 'sdimg_SAVEDATASARC0013.zip', 'sdimg_sce_sdmemory'), ['Slot 1', 'Slot 14', 'Autosave']);
  assert.deepEqual(names('resident-evil-4', 'sdimg_SAVESERVICE-LINE-0-0', 'sdimg_SAVESERVICE-LINE-0-12Slot', 'sdimg_SAVESERVICE-LINE-0--1'), ['Autosave', 'Slot 12', 'Records of the game']);
  assert.deepEqual(names('god-of-war-ragnarok', 'GOWRSAVE0', 'sdimg_GOWRSAVE12', 'GOWRSAVE70'), ['Autosave 1', 'Slot 3', 'Valhalla, the shore']);
  assert.deepEqual(names('demons-souls', 'sdimg_SAVEDATA0PlayerProfile0', 'sdimg_sce_bu_SAVEDATA0PlayerProfile0'), ['Slot 1', 'Slot 1 (backup of the PS5)']);
  assert.deepEqual(names('phantom-blade-zero', 'sdimg_PBZSaveGame', 'sdimg_PBZSaveGame 2'), ['Save 1', 'Save 2']);
  assert.deepEqual(names('spider-man', 'i20slot0-s-manual-1', 'i20slot1-s-autosave'), ['Slot 1 - Save 2', 'Slot 2 - Autosave']);
  assert.deepEqual(names('spider-man-2', 'sdimg_i30-slot1-game-manual-3', 'sdimg_i30-slot2-game-snapshot-3139'), ['Slot 1 - Save 3', 'Slot 2 - Checkpoint']);
  assert.equal(library.nameOf('spider-man-2', 'sdimg_i30-null-prefs').other, true);
  assert.match(names('god-of-war-3', 'SD-240930192301')[0], /^Save of .*2024/);
  assert.deepEqual(names('clair-obscur', 'sdimg_EXPEDITION0', 'BackupEXPEDITION1'), ['Slot 1', 'Copy of slot 2']);
  assert.deepEqual(names('ghost-of-yotei', 'suckerpunchUser2', 'sdimg_sce_sdmemory'), ['Slot 3', 'Autosave']);
  assert.deepEqual(names('dying-light', 'sdimg_GAMESAVESaveCoop0', 'GAMESAVESaveBtz1'), ['Slot 1', 'Be the Zombie 2']);
  assert.deepEqual(names('midnight-suns', 'ManualSave1Day23'), ['Slot 2, day 23']);
  assert.deepEqual(names('satisfactory', '0123456789abcdef0123456789abcdef'), ['World']);
  assert.deepEqual(names('elden-ring', 'sdimg_sce_sdmemory', 'sdimg_UNKNOWN7'), ['All slots', 'UNKNOWN7']);
});

test('settings and profiles are told apart from the saves', () => {
  for (const file of ['sdimg_SAVEDATAPlayer', 'sdimg_SAVEDATASettingsProfileSettings']) assert.equal(library.nameOf('gta-6', file).other, true, file);
  assert.equal(library.nameOf('god-of-war-ragnarok', 'sdimg_userpreferences').other, true);
  assert.equal(library.nameOf('demons-souls', 'sdimg_SAVEDATA0OptionsProfile0').other, true);
  for (const [editor, file] of [['clair-obscur', 'SavesContainer'], ['dying-light', 'PROFILE'], ['satisfactory', 'CurrentSettings0']]) assert.equal(library.nameOf(editor, file).other, true, file);
});

test('each account has its own part, in the order of the slots', () => {
  const groups = library.group([
    save('localfolder', 'sdimg_SAVEDATASARC0003'), save('00aa', 'sdimg_SAVEDATASARC0010'), save('00aa', 'sdimg_SAVEDATASARC0001'), save('00aa', 'sdimg_sce_sdmemory'),
    save('00bb', 'sdimg_SAVEDATASARC0001', { ownerName: 'Zed' }), save('00bb', 'sdimg_SAVEDATAPlayer', { ownerName: 'Zed' }),
  ], 'gta-6');
  assert.deepEqual(groups.map(group => [group.id, group.name, group.saves.map(row => row.name), group.others.length]), [
    ['00bb', 'Zed', ['Slot 2'], 1], ['00aa', '', ['Autosave', 'Slot 2', 'Slot 11'], 0], ['localfolder', '', ['Slot 4'], 0]]);
});

test('two accounts with the same save can be told apart, and each button opens its own', () => {
  const { document } = new JSDOM('').window;
  const opened = [];
  const parts = library.view(document, [save('00aa', 'sdimg_SAVEDATASARC0000', { ownerName: 'Ada' }), save('00bb', 'sdimg_SAVEDATASARC0000')], 'gta-6', one => opened.push(one.key));
  assert.deepEqual(parts.map(part => part.querySelector('.se-account-name').textContent), ['Ada', 'Account 2']);
  assert.ok(parts[0].querySelector('.se-account-name').hasAttribute('data-youtube-private'));
  parts.forEach(part => part.querySelector('button').click());
  assert.deepEqual(opened, ['00aa/sdimg_SAVEDATASARC0000', '00bb/sdimg_SAVEDATASARC0000']);
});

test('what a save answered does not follow to the editor of another game', async () => {
  const { document } = new JSDOM('<div class="page"><main></main></div>').window;
  const container = document.querySelector('main');
  const editor = id => ({ id, name: id, author: 'x', license: 'MIT', upstream: 'https://github.com/x', platforms: ['PS5'], titleIds: [], files: 'SARC0000' });
  let answer = { needsKeys: true, characters: [] };
  const api = { list: async () => ({ groups: [{ id: 'g', editors: [editor('gta-6'), editor('bloodborne')] }] }), inspect: async () => { if (answer instanceof Error) throw answer; return answer; }, pictures: async () => ({}) };
  const page = createPage({ document, container, api, actions: { run: async () => [] } });
  await page.load();
  await page.openSource(editor('gta-6'));
  await page.openEditor('/a/SARC0000');
  assert.ok(container.querySelector('.se-keys'));
  await page.openSource(editor('bloodborne'));
  assert.equal(container.querySelector('.se-keys'), null);
  answer = new Error('This is not a save of this game.');
  await page.openEditor('/a/userdata0000');
  assert.match(container.querySelector('.se-error').textContent, /not a save/);
  await page.openSource(editor('gta-6'));
  assert.equal(container.querySelector('.se-keys, .se-error'), null);
});

// 0.7.3: a whole folder, or several files at once, and the page says what each one is.
test('several files are listed with what they hold, and the wrong ones say why', async () => {
  const { document } = new JSDOM('<div class="page"><main></main></div>').window;
  const container = document.querySelector('main');
  const editor = { id: 'clair-obscur', name: 'x', author: 'x', license: 'MIT', upstream: 'https://github.com/x', platforms: ['PS5'], titleIds: ['PPSA00001'], files: 'EXPEDITION' };
  const line = (file, more) => ({ target: `/saves/${file}`, chosen: `/saves/${file}`, file, names: [], time: 0, size: 2048, ...more });
  const opened = [], asked = [];
  let found = [line('EXPEDITION_1', { names: ['Gustave'], time: 5 }), line('EXPEDITION_0', { time: 2 }), line('notes.bin', { error: 'This is not a save of this game.' })];
  const api = { list: async () => ({ groups: [{ id: 'g', editors: [editor] }] }), pictures: async () => ({}), choose: async options => { asked.push(options); return ['/saves/EXPEDITION_1', '/saves/EXPEDITION_0', '/saves/notes.bin']; },
    choices: async () => found, inspect: async request => { opened.push(request.target); return { characters: [{ id: '0', name: 'x', fields: [], inventory: [], panels: [] }] }; } };
  let saves = [];
  const page = createPage({ document, container, api, actions: { run: async () => saves } });
  await page.load();
  await page.openSource(editor);
  const press = async () => { container.querySelector('[data-action="open-file"]').click(); for (let i = 0; i < 6; i += 1) await new Promise(resolve => { setImmediate(resolve); }); };
  await press();
  assert.equal(asked[0].several, true);
  const rows = [...container.querySelectorAll('.se-choice')];
  assert.equal(rows.length, 3);
  assert.match(rows[0].textContent, /Gustave.*Most recent/);
  assert.ok(rows[0].querySelector('strong').hasAttribute('data-youtube-private'));
  assert.match(rows[2].textContent, /Not this one: This is not a save/);
  assert.equal(rows[2].querySelector('button'), null);
  assert.equal(opened.length, 0, 'nothing is opened before the choice');
  rows[1].querySelector('button').click();
  for (let i = 0; i < 6; i += 1) await new Promise(resolve => { setImmediate(resolve); });
  assert.match(opened[0], /EXPEDITION_0/);
  // One file only: it opens at once.
  await page.openSource(editor);
  found = [found[0]];
  await press();
  assert.equal(opened.length, 2);
  // A download ended: the open page shows the new save by itself.
  await page.openSource(editor);
  const before = container.querySelectorAll('.se-account').length;
  saves = [save('00aa', 'sdimg_EXPEDITION_0', { titleId: 'PPSA00001' })];
  await page.refreshSaves();
  assert.ok(container.querySelectorAll('.se-account').length > before);
});

test('each support button opens a page the app knows, and nobody else is paid next to Save Garage', () => {
  const { document } = new JSDOM('').window;
  const project = fs.readFileSync(path.join(__dirname, '../../src-tauri/core/src/project.rs'), 'utf8');
  const asked = [];
  const view = support.view(document, { openSupport: async id => { asked.push(id); }, openLink: async () => {} });
  const buttons = [...view.querySelectorAll('[data-support]')];
  buttons.forEach(button => button.click());
  assert.deepEqual(asked, ['rival960', 'earthonion', 'noxde', 'bucanero-patreon', 'bucanero-paypal', 'nothgm']);
  for (const id of asked) assert.ok(project.includes(`("${id}", `), id);
  assert.ok(project.includes('("nothgm", "https://savegarage.dev/support")'));
});
