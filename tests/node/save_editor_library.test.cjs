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
  assert.deepEqual(names('elden-ring', 'sdimg_sce_sdmemory', 'sdimg_UNKNOWN7'), ['All slots', 'UNKNOWN7']);
});

test('settings and profiles are told apart from the saves', () => {
  for (const file of ['sdimg_SAVEDATAPlayer', 'sdimg_SAVEDATASettingsProfileSettings']) assert.equal(library.nameOf('gta-6', file).other, true, file);
  assert.equal(library.nameOf('god-of-war-ragnarok', 'sdimg_userpreferences').other, true);
  assert.equal(library.nameOf('demons-souls', 'sdimg_SAVEDATA0OptionsProfile0').other, true);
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
