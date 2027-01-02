// Save Editor (0.6.0, new interface in 0.6.1): the page logic.
const test = require('node:test');
const assert = require('node:assert/strict');
const page = require('../../dist/ui/enhanced/save_editor_page.js');
const items = require('../../dist/ui/enhanced/save_editor_items.js');
const views = require('../../dist/ui/enhanced/save_editor_views.js');
const icons = require('../../dist/ui/enhanced/save_editor_icons.js');
const pictures = require('../../dist/ui/enhanced/save_editor_pictures.js');
const fs = require('node:fs');
const path = require('node:path');
const UI = path.join(__dirname, '../../dist/ui');
const DATA = path.join(__dirname, '../../src-tauri/core/data/save-editors');

test('the page sends only what changed', () => {
  const character = {
    id: 'userdata0001',
    fields: [{ key: 'Name', value: 'Tester', editable: true }, { key: 'Vigor', value: 10, editable: true }, { key: 'Level', value: 37, editable: false }],
    inventory: [{ ref: '7724', quantity: 5, editable: true }, { ref: '7740', quantity: 1, editable: false }],
  };
  assert.equal(page.hasChanges(page.collectChanges(character, { fields: { Vigor: '10' }, quantities: { 7724: '5' }, add: [] })), false);
  assert.deepEqual(page.collectChanges(character, { fields: { Vigor: '30', Level: '99' }, quantities: { 7724: '42', 7740: '9' }, add: [] }),
    { character: 'userdata0001', fields: { Vigor: 30 }, quantities: { 7724: 42 } });
});

test('Library saves are matched by their title ID, or by name when not every ID is known', () => {
  const saves = [{ titleId: 'CUSA18723' }, { titleId: 'ppsa04608' }, { titleId: 'CUSA00001', title: 'Lies of P Deluxe' }, { titleId: 'CUSA00002' }];
  assert.equal(page.matchingSaves(saves, { titleIds: ['CUSA18723', 'PPSA04608'] }).length, 2);
  assert.deepEqual(page.matchingSaves(saves, { titleIds: ['CUSA36848'], titleName: 'Lies of P' }), [saves[2]]);
});

test('the two Resident Evil 4, and the two games of the Origins Collection, keep their own saves', () => {
  const { groups } = JSON.parse(fs.readFileSync(path.join(DATA, 'editors.json'), 'utf8'));
  const editors = groups.flatMap(group => group.editors);
  const saves = [
    { titleId: 'CUSA04704', title: 'resident evil 4', file: 'sdimg_SAVEDATA000' },
    { titleId: 'PPSA07412', title: 'Resident Evil 4', file: 'sdimg_SAVESERVICE-LINE-0-1Slot' },
    { titleId: 'CUSA01067', title: 'Resident Evil', file: 'sdimg_SAVEDATA0000' },
    { titleId: 'CUSA01067', title: 'Resident Evil 0', file: 'sdimg_BH0HD0000.zip' },
  ];
  const found = id => {
    const editor = editors.find(other => other.id === id);
    const others = new Set(editors.filter(other => other !== editor).flatMap(other => other.titleIds));
    return page.matchingSaves(saves, editor, others).map(save => saves.indexOf(save));
  };
  assert.deepEqual(['resident-evil-4-2005', 'resident-evil-4', 'resident-evil-hd', 'resident-evil-0', 'resident-evil-2'].map(found), [[0], [1], [2], [3], []]);
});

test('levels, infusions, removals, effects and panels are sent only when they change', () => {
  const character = {
    id: '0', fields: [],
    inventory: [
      { ref: 'a', quantity: 1, level: 0, infusion: 0, removable: true },
      { ref: 'b', quantity: 1, level: 5, infusion: 2, removable: true },
      { ref: 'c', quantity: 1, effects: [{ key: 'effect1', value: 7, pool: '110' }] }],
    panels: [{ id: 'bonfires', entries: [{ key: '2650', value: 1 }, { key: '4650', value: 0 }] }],
  };
  const form = { ...items.emptyForm(), levels: { a: '10', b: '5' }, infusions: { a: 3, b: 4 }, remove: { b: true },
    effects: { c: { effect1: 9 } }, panels: { bonfires: { 2650: '1', 4650: '10' } } };
  assert.deepEqual(page.collectChanges(character, form), {
    character: '0', levels: { a: 10 }, infusions: { a: 3 }, effects: { c: { effect1: 9 } }, panels: { bonfires: { 4650: 10 } }, remove: ['b'] });
});

function dom() {
  const { JSDOM } = require('jsdom');
  return new JSDOM('<main></main>').window.document;
}

test('the item picker filters its own list and works with the keyboard', () => {
  const document = dom();
  const { Event, KeyboardEvent } = document.defaultView;
  const picked = [];
  const list = Array.from({ length: 500 }, (_, index) => ({ id: index, name: `Sword ${index}` }));
  const picker = items.createPicker(document, { items: list, onPick: item => picked.push(item.id) });
  document.body.append(picker.box);
  assert.equal(document.querySelector('datalist'), null);
  picker.input.dispatchEvent(new Event('focus'));
  assert.equal(picker.list.hidden, false);
  assert.match(picker.list.lastChild.textContent, /300 more/);
  picker.input.value = '42 swo';
  picker.input.dispatchEvent(new Event('input'));
  assert.deepEqual([...picker.list.children].map(row => row.textContent), ['Sword 42', 'Sword 142', 'Sword 242', 'Sword 342', 'Sword 420', 'Sword 421', 'Sword 422', 'Sword 423', 'Sword 424', 'Sword 425', 'Sword 426', 'Sword 427', 'Sword 428', 'Sword 429', 'Sword 442']);
  picker.input.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowDown' }));
  picker.input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter' }));
  assert.deepEqual(picked, [142]);
  assert.equal(picker.input.value, 'Sword 142');
  assert.equal(picker.list.hidden, true);
});

// A context like the one of the page, with one character.
function context(document, character, catalog = {}) {
  const ctx = { character: { places: [], groups: [], infusions: [], canAdd: [], inventory: [], fields: [], ...character }, data: {}, form: items.emptyForm(), view: items.viewState(),
    loadCatalog: async () => catalog, box: null };
  ctx.act = (name, change) => { change(ctx.form); ctx.box.redraw?.(); };
  ctx.typed = (name, change) => change(ctx.form);
  return ctx;
}

function show(document, ctx, view) {
  ctx.box = view(document, ctx);
  document.body.append(ctx.box);
  return ctx.box;
}

const settled = () => new Promise(resolve => { setImmediate(resolve); });

function type(input, value, event = 'input') {
  input.value = value;
  input.dispatchEvent(new input.ownerDocument.defaultView.Event(event));
}

const BOTH = [{ id: 'bag', name: 'Inventory', slots: 10 }, { id: 'box', name: 'Storage box', slots: 10 }];
const LIST = [
  { ref: '1', name: 'Soul', category: 'Goods', quantity: 2, max: 9999, editable: true, removable: true, movable: true, replaceable: true, place: 'bag' },
  { ref: '2', name: 'Club', category: 'Weapons', quantity: 1, max: 1, level: 0, levelMax: 5, infusion: 0, removable: true, movable: true, replaceable: true, place: 'bag', durability: 3, durabilityMax: 90 },
  { ref: '3', name: 'Bow', category: 'Weapons', quantity: 1, max: 1, level: 2, levelMax: 10, infusion: 0, worn: true, note: 'Worn', replaceable: true, place: 'bag' },
  { ref: '4', name: 'Soul', category: 'Goods', quantity: 30, max: 99, editable: true, removable: true, movable: true, replaceable: true, place: 'box' }];

test('a whole category is added with one quantity, levels stop at the highest of each item', async () => {
  const document = dom();
  const catalog = { Goods: [{ id: 1, name: 'Soul' }, { id: 2, name: 'Herb' }], Weapons: [{ id: 3, name: 'Club', levelMax: 5, infusable: true }, { id: 4, name: 'Bow', levelMax: 10 }] };
  const ctx = context(document, { canAdd: ['Goods', 'Weapons'], separateCopies: ['Weapons'], infusions: ['None', 'Fire'], places: BOTH }, catalog);
  const box = show(document, ctx, items.addView);
  await settled();
  const field = label => box.querySelector(`[aria-label="${label}"]`);
  type(field('Quantity'), '999');
  box.querySelector('[data-action="add-all"]').click();
  assert.deepEqual(ctx.form.add.map(item => [item.id, item.quantity, item.to]), [[1, 999, undefined], [2, 999, undefined]]);
  box.querySelector('[data-category="Weapons"]').click();
  type(field('Upgrade'), '10');
  type(field('Where'), 'box', 'change');
  box.querySelector('[data-action="add-all"]').click();
  assert.deepEqual(ctx.form.add.slice(2).map(item => [item.name, item.copies, item.level, item.to]), [['Club', 1, 5, 'box'], ['Bow', 1, 10, 'box']]);
  // One click more adds one more copy.
  box.querySelector('.se-catalogue .se-item').click();
  assert.equal(ctx.form.add[2].copies, 2);
  // The drawing of an item is not sent.
  ctx.form.add[2].icon = 'sword';
  assert.equal('icon' in page.collectChanges({ id: '0', ...ctx.character }, ctx.form).add[2], false);
});

test('where the game keeps stacks apart, the same item is added several times', async () => {
  const document = dom();
  const catalog = { Goods: [{ id: 1, name: 'Soul' }, { id: 2, name: 'Herb' }] };
  const added = async splits => {
    const ctx = context(document, { canAdd: ['Goods'], splits, places: BOTH }, catalog);
    const box = show(document, ctx, items.addView);
    await settled();
    type(box.querySelector('[aria-label="Quantity"]'), '99');
    const stacks = box.querySelector('[aria-label="Stacks"]');
    assert.equal(Boolean(stacks), Boolean(splits));
    if (stacks) type(stacks, '4');
    box.querySelector('.se-catalogue .se-item').click();
    box.querySelector('.se-catalogue .se-item').click();
    box.remove();
    return ctx.form.add.map(item => [item.id, item.quantity, item.copies]);
  };
  assert.deepEqual(await added(true), [[1, 99, 8]], 'two clicks of four stacks');
  assert.deepEqual((await added(false)).map(([id, , copies]) => [id, copies]), [[1, undefined]]);
});

test('the tips are found by a word of the place or of the answer', () => {
  const document = dom();
  const tips = JSON.parse(fs.readFileSync(path.join(DATA, 'tips.json'), 'utf8'));
  const { groups } = JSON.parse(fs.readFileSync(path.join(DATA, 'editors.json'), 'utf8'));
  const known = new Set(groups.flatMap(group => group.editors.map(editor => editor.id)));
  for (const [id, sections] of Object.entries(tips)) {
    assert.ok(known.has(id), id);
    for (const { title, lines } of sections) for (const line of lines) assert.ok(title && line.length === 2 && line.every(Boolean), `${id}: ${line}`);
  }
  const ctx = context(document, {});
  ctx.data = { tips: [{ title: 'Safes', lines: [['Bar', 'Left 10'], ['Lab', 'Right 60']] }, { title: 'Trophies', lines: [['Speed', 'Under 4 hours']] }] };
  const box = show(document, ctx, views.tipsView);
  const shown = () => [...box.querySelectorAll('dt')].map(node => node.textContent);
  assert.deepEqual(shown(), ['Bar', 'Lab', 'Speed']);
  type(box.querySelector('input'), 'right');
  assert.deepEqual(shown(), ['Lab']);
  type(box.querySelector('input'), 'zzz');
  assert.match(box.textContent, /Nothing with these words/);
});

test('several items are changed, stored and removed at once, a worn item stays', () => {
  const document = dom();
  const ctx = context(document, { id: '0', inventory: LIST, infusions: ['None', 'Fire'], places: BOTH });
  const box = show(document, ctx, items.itemsView);
  assert.equal(box.querySelectorAll('.se-pane').length, 2);
  box.querySelector('[data-place="bag"] [data-action="select-all"]').click();
  assert.equal(box.querySelector('.se-inspector h4').textContent, '3 items selected');
  const press = action => box.querySelector(`.se-inspector [data-action="${action}"]`).click();
  press('store');
  press('upgrade');
  press('repair');
  assert.deepEqual(page.collectChanges(ctx.character, ctx.form), { character: '0', levels: { 2: 5, 3: 10 }, move: { 1: 'box', 2: 'box' }, repair: ['2'] });
  assert.equal(box.querySelectorAll('[data-place="box"] .se-item').length, 3);
  press('remove');
  assert.deepEqual(page.collectChanges(ctx.character, ctx.form), { character: '0', levels: { 3: 10 }, remove: ['1', '2'] });
  assert.equal(box.querySelectorAll('.se-removed').length, 2);
  press('keep');
  assert.deepEqual(ctx.form.remove, {});
});

test('an item is replaced from the list of its group and keeps the upgrade it can have', async () => {
  const document = dom();
  const catalog = { Weapons: [{ id: 3, name: 'Club', levelMax: 5 }, { id: 9, name: 'Spear', levelMax: 1 }], Shields: [{ id: 7, name: 'Buckler', levelMax: 10 }], Goods: [{ id: 1, name: 'Soul' }] };
  const ctx = context(document, { id: '0', inventory: LIST, places: BOTH, groups: [['Weapons', 'Shields'], ['Goods']] }, catalog);
  const box = show(document, ctx, items.itemsView);
  box.querySelector('[data-ref="3"]').click();
  assert.equal(box.querySelector('[data-action="move"]'), null, 'a worn item cannot be stored');
  box.querySelector('[data-action="replace"]').click();
  await settled();
  const dialog = box.querySelector('dialog');
  assert.deepEqual([...dialog.querySelectorAll('.se-cat')].map(chip => chip.dataset.category), ['All', 'Weapons', 'Shields']);
  [...dialog.querySelectorAll('.se-item')].find(item => item.textContent.startsWith('Spear')).click();
  assert.equal(box.querySelector('dialog'), null);
  assert.deepEqual(page.collectChanges(ctx.character, ctx.form), { character: '0', replace: { 3: { id: 9, category: 'Weapons', level: 1 } } });
  assert.match(page.listChanges(ctx.character, ctx.form)[0].text, /^Bow: replaced with Spear \+1$/);
  page.listChanges(ctx.character, ctx.form)[0].undo(ctx.form);
  assert.equal(page.hasChanges(page.collectChanges(ctx.character, ctx.form)), false);
});

test('stacks of the same item in the same place are joined, up to the most of one stack', () => {
  const list = [1, 2, 3].map(index => ({ ref: `g${index}`, name: 'Shard', category: 'Goods', quantity: 99, max: 200, editable: true, removable: true, place: 'bag' }));
  const character = { id: '0', fields: [], inventory: [...list, { ...list[0], ref: 'box', place: 'box' }] };
  const form = items.emptyForm();
  items.mergeStacks(character, form);
  assert.deepEqual(page.collectChanges(character, form), { character: '0', quantities: { g1: 200 }, remove: ['g2', 'g3'] });
  // Dark Souls II would cut a bigger stack again.
  const limited = items.emptyForm();
  items.mergeStacks({ ...character, stackLimit: 99 }, limited);
  assert.deepEqual(page.collectChanges(character, limited), { character: '0', remove: ['g2', 'g3'] });
});

test('an infusion that stops early lowers the upgrade, never raises it', () => {
  const character = { infusionLevels: [15, 5, null] };
  assert.deepEqual([items.highestLevel(character, 10, 0), items.highestLevel(character, 15, 1), items.highestLevel(character, 10, 2)], [10, 5, 10]);
});

test('the world counts its lines, ticks what is listed and moves the tendency', () => {
  const document = dom();
  const panels = [{ id: 'bosses', title: 'Bosses', entries: [{ key: 'a', label: 'A', value: 1, toggle: true }, { key: 'b', label: 'B', value: 0, toggle: true }] },
    { id: 'tendency', title: 'Tendency', entries: [{ key: 'W', label: 'World', value: 0, min: -200, max: 200, slider: ['Black', 'Neutral', 'White'] }] }];
  const ctx = context(document, { id: '0', panels });
  const box = show(document, ctx, views.worldView);
  assert.equal(box.querySelector('[data-panel="bosses"] .se-world-count').textContent, '1 / 2');
  [...box.querySelectorAll('button')].find(button => button.textContent === 'Tick all listed').click();
  assert.equal(box.querySelector('[data-panel="bosses"] .se-world-count').textContent, '2 / 2');
  box.querySelector('.se-world-item[data-panel="tendency"]').click();
  [...box.querySelectorAll('.se-slider-names button')].at(-1).click();
  assert.deepEqual(page.collectChanges(ctx.character, ctx.form).panels, { bosses: { b: 1 }, tendency: { W: 200 } });
});

test('the level follows the attributes on the character sheet', () => {
  const document = dom();
  const entry = (key, value, more = {}) => ({ key, label: key, value, group: 'Attributes', min: 1, max: 99, editable: true, ...more });
  const ctx = context(document, { id: '0', fields: [entry('Vigor', 10), entry('Luck', 10), entry('Level', 5, { editable: false, base: 15 }),
    { key: 'Class', label: 'Class', value: 1, group: 'Character', min: 0, max: 2, editable: true, options: ['Knight', 'Thief', 'Priest'] }] });
  const box = show(document, ctx, views.characterView);
  assert.equal(views.levelOf(ctx.character, ctx.form).value, 5);
  type(box.querySelector('input[name="Vigor"]'), '40');
  assert.deepEqual([views.levelOf(ctx.character, ctx.form).value, box.querySelector('input[type="range"]').value], [35, '40']);
  type(box.querySelector('select[name="Class"]'), '2', 'change');
  assert.deepEqual(page.collectChanges(ctx.character, ctx.form).fields, { Vigor: 40, Class: 2 });
  assert.equal(page.listChanges(ctx.character, ctx.form)[1].text, 'Class: Thief → Priest');
});

test('the page undoes, saves every changed character and shows the files to put back', async () => {
  const document = dom();
  const applied = [];
  const character = id => ({ id, file: id, name: id, fields: [{ key: 'Souls', label: 'Souls', value: 5, group: 'Character', min: 0, max: 99, editable: true }], inventory: [], panels: [] });
  const api = { list: async () => ({ groups: [{ id: 'g', name: 'G', editors: [{ id: 'dark-souls-2', name: 'Dark Souls II', platforms: ['PS4'], titleIds: ['CUSA00001'], author: 'alfizari', license: 'MIT', files: 'userdata0001', upstream: 'x' }] }] }),
    inspect: async () => ({ characters: [character('userdata0001'), character('userdata0002')] }), catalog: async () => ({}),
    apply: async request => { applied.push(request.changes); return { changes: ['Souls'], written: [request.changes.character], putBack: [request.changes.character, 'userdata0011'] }; } };
  const container = document.querySelector('main');
  const view = page.createPage({ document, container, api, actions: { run: async () => [{ titleId: 'CUSA00001' }] } });
  await view.load();
  await settled();
  assert.equal(container.querySelector('.se-tile-count').textContent, '1');
  container.querySelector('[data-editor="dark-souls-2"]').click();
  await settled();
  await view.openEditor('/saves');
  const souls = () => container.querySelector('input[name="Souls"]');
  type(souls(), '6');
  type(souls(), '66');
  assert.equal(container.querySelector('.se-review').textContent, '1 change');
  view.undo();
  assert.equal(souls().value, '5', 'one number typed is one step');
  view.redo();
  assert.equal(souls().value, '66');
  container.querySelectorAll('.se-character')[1].click();
  type(souls(), '7');
  assert.equal(container.querySelectorAll('.se-character.se-changed').length, 2);
  container.querySelector('[data-action="save"]').click();
  await settled();
  await settled();
  assert.deepEqual(applied, [{ character: 'userdata0001', fields: { Souls: 66 } }, { character: 'userdata0002', fields: { Souls: 7 } }]);
  assert.equal(container.querySelectorAll('.se-put-back .se-chip').length, 3);
  assert.equal(container.querySelector('[data-action="save"]').disabled, true);
});

test('every kind of item has its own drawing', () => {
  const kind = (category, name) => icons.iconOf({ category, name });
  assert.deepEqual([kind('Weapons', 'Bandit Axe'), kind('Weapons', 'Longbow'), kind('Weapons', 'Claymore'), kind('Weapons', 'Light Crossbow'), kind('Armor', 'Fluted Helm'), kind('Armor', 'Knight Gauntlets'),
    kind('Key items', 'Master Key'), kind('Talismans', 'Erdtree'), kind('Consumables', 'Firebomb'), kind('Something new', 'X')],
  ['axe', 'bow', 'sword', 'crossbow', 'head', 'arms', 'key', 'amulet', 'bomb', 'misc']);
  const document = dom();
  for (const name of icons.names) assert.ok(icons.icon(document, name).children.length, name);
});

test('a quick change fills the form, shows as done, and each value can be undone', () => {
  const document = dom();
  const character = { id: 'data001Slot.bin', name: 'Leon', canAdd: ['Weapons'],
    fields: [{ key: 'HP', label: 'Health', value: 1200, editable: true, min: 0, max: 999999999, group: 'Health' }, { key: 'PlayTime', label: 'Play time', value: 7500, editable: true, time: true, min: 0, max: 3599999, group: 'Game' }],
    inventory: [{ ref: 'bag0:0', name: 'Matilda', category: 'Weapons', quantity: 12, editable: true, gun: true, max: 999999999 }],
    panels: [{ id: 'records', title: 'Records', entries: [{ key: '1', label: 'Record 1', value: 0, toggle: true }] }],
    presets: [{ id: 'all', name: 'Everything', icon: 'heart', note: 'A test.', changes: { fields: { HP: 999999999, PlayTime: 3600 }, quantities: { 'bag0:0': 999999 }, panels: { records: { 1: 1 } }, add: [{ id: 5, name: 'Knife', category: 'Weapons', copies: 1 }] } }] };
  const form = items.emptyForm();
  const ctx = { character, form, view: items.viewState(), act: (name, change) => change(form), typed: (name, change) => change(form) };
  document.body.append(views.characterView(document, ctx));
  document.querySelector('[data-preset="all"]').click();
  assert.deepEqual(page.collectChanges(character, form), { character: character.id, fields: { HP: 999999999, PlayTime: 3600 }, quantities: { 'bag0:0': 999999 }, panels: { records: { 1: 1 } }, add: [{ id: 5, name: 'Knife', category: 'Weapons', copies: 1 }] });
  const lines = page.listChanges(character, form);
  assert.equal(lines.find(line => line.text.startsWith('Play time')).text, 'Play time: 2:05:00 → 1:00:00');
  document.body.replaceChildren(views.characterView(document, ctx));
  assert.equal(document.querySelector('[data-preset="all"]').disabled, true);
  lines[0].undo(form);
  document.body.replaceChildren(views.characterView(document, ctx));
  assert.equal(document.querySelector('[data-preset="all"]').disabled, false);
});

test('each trophy is chosen on its own, whole or piece by piece', () => {
  const document = dom();
  const record = key => ({ key, label: `Record ${key}`, value: 0, toggle: true });
  const character = { id: '0', name: 'Leon', canAdd: ['Rings'], inventory: [],
    fields: [{ key: 'Saves', label: 'Times saved', value: 9, editable: true, min: 0, max: 99, group: 'Game' }],
    panels: [{ id: 'records', title: 'Records', entries: [record('1'), record('2')] }],
    presets: [{ id: 'god', name: 'God mode', icon: 'shield', note: '', changes: { fields: { Saves: 5 } } },
      { id: 'a', name: 'A perfect run', icon: 'trophy', note: '', changes: { fields: { Saves: 0 } } },
      { id: 'b', name: 'Every record', icon: 'trophy', note: '', changes: { panels: { records: { 1: 1, 2: 1 } } } }] };
  const form = items.emptyForm();
  const ctx = { character, form, view: items.viewState(), act: (name, change) => change(form), typed: (name, change) => change(form) };
  const draw = () => document.body.replaceChildren(views.characterView(document, ctx));
  const boxes = () => [...document.querySelectorAll('.se-trophy-main input')];
  const press = text => { [...document.querySelectorAll('.se-trophies button')].find(button => button.textContent.includes(text)).click(); draw(); };
  const changes = () => page.collectChanges(character, form);
  draw();
  assert.deepEqual([document.querySelectorAll('.se-preset').length, boxes().length], [1, 2]);
  boxes()[0].click();
  draw();
  assert.deepEqual([changes(), boxes().map(box => box.checked)], [{ character: '0', fields: { Saves: 0 } }, [true, false]]);
  press('Select all');
  assert.deepEqual(changes(), { character: '0', fields: { Saves: 0 }, panels: { records: { 1: 1, 2: 1 } } });
  items.takeBack(form, { panels: { records: { 2: 1 } } });
  draw();
  assert.deepEqual([boxes()[1].checked, boxes()[1].indeterminate], [false, true]);
  press('Select none');
  assert.deepEqual(changes(), { character: '0' });
});

test('a quick change can remove items, as the repair of a Wukong save does', () => {
  const inventory = ['gear:1', 'gear:2'].map(ref => ({ ref, name: 'Staff', category: 'Weapons', quantity: 1, removable: true }));
  const character = { id: '0', fields: [], inventory, panels: [] };
  const form = items.emptyForm();
  const changes = { fields: {}, quantities: {}, remove: ['gear:2'] };
  assert.equal(items.isApplied(character, form, changes), false);
  items.applyPreset(form, changes);
  assert.equal(items.isApplied(character, form, changes), true);
  assert.deepEqual(page.collectChanges(character, form), { character: '0', remove: ['gear:2'] });
});

test('a time is typed as hours, minutes and seconds', () => {
  const document = dom();
  const seen = [];
  const box = items.timeInput(document, { value: 7384, max: 3599999, label: 'Play time', name: 'PlayTime', onChange: value => seen.push(value) });
  const [hours, minutes, seconds] = box.querySelectorAll('input[type="number"]');
  assert.deepEqual([hours, minutes, seconds].map(input => input.value), ['2', '3', '4']);
  hours.value = '10'; minutes.value = '75';
  minutes.dispatchEvent(new document.defaultView.Event('input'));
  assert.deepEqual(seen, [String(10 * 3600 + 59 * 60 + 4)]);
  assert.equal(items.hours(36064), '10:01:04');
});

// The table of items of each Resident Evil.
const RESIDENT_EVIL = {
  'resident-evil-0': 'resident-evil-classics/re0', 'resident-evil-hd': 'resident-evil-classics/hd', 'resident-evil-code-veronica': 'resident-evil-classics/veronica', 'resident-evil-4-2005': 'resident-evil-classics/re4',
  'resident-evil-5': 'resident-evil-classics/re5', 'resident-evil-6': 'resident-evil-classics/re6',
  'resident-evil-2': 'resident-evil/re2', 'resident-evil-3': 'resident-evil/re3', 'resident-evil-4': 'resident-evil/re4',
  'resident-evil-7': 'resident-evil/re7', 'resident-evil-village': 'resident-evil/village', 'resident-evil-requiem': 'resident-evil/requiem',
};

test('every picture an item can have is in the app, and the added ones come first', () => {
  const missing = [];
  const without = {};
  for (const [id, file] of Object.entries(RESIDENT_EVIL)) {
    pictures.useGame(id);
    const table = JSON.parse(fs.readFileSync(path.join(DATA, `${file}.json`), 'utf8'));
    for (const [category, rows] of Object.entries(table)) {
      if (['Bonuses', 'Records', 'Rewards', 'Skills'].includes(category)) continue;
      for (const row of rows) {
        const picture = pictures.pictureOf({ name: row[1], category });
        if (picture && !fs.existsSync(path.join(UI, picture))) missing.push(picture);
        if (!picture) (without[id] ||= []).push(row[1]);
      }
    }
  }
  assert.deepEqual(missing, []);
  assert.deepEqual(without, {}, 'Every Resident Evil item has a picture');
  pictures.useGame('elden-ring', { moonveil: 'data:image/webp;base64,AA==' });
  assert.equal(pictures.pictureOf({ name: 'Moonveil', category: 'Weapons' }), 'data:image/webp;base64,AA==');
  assert.equal(pictures.pictureOf({ name: 'Uchigatana', category: 'Weapons' }), 'enhanced/items/m_katana.webp');
  assert.equal(pictures.slug("Marais Executioner's Sword (Épée)"), 'marais_executioner_s_sword_epee');
  pictures.useGame('');
});

test('any item of any game shows one of our 3D pictures, whatever its name and its category', () => {
  const words = new Set();
  const collect = value => {
    if (typeof value === 'string') { if (value.length < 80) words.add(value); return; }
    if (value && typeof value === 'object') for (const [key, inner] of Object.entries(value)) { collect(key); collect(inner); }
  };
  const games = fs.readdirSync(DATA, { withFileTypes: true }).filter(entry => entry.isDirectory() && entry.name !== 'resident-evil');
  for (const { name } of games) for (const file of fs.readdirSync(path.join(DATA, name))) {
    if (file.endsWith('.json')) collect(JSON.parse(fs.readFileSync(path.join(DATA, name, file), 'utf8')));
  }
  assert.ok(words.size > 5000, `${words.size} names`);
  const there = new Set(fs.readdirSync(path.join(UI, 'enhanced/items')).map(file => file.replace('.webp', '')));
  const missing = new Set();
  pictures.useGame('elden-ring');
  for (const category of ['Weapons', 'Armour', 'Head', 'Legs', 'Arrows', 'Rings', 'Talismans', 'Curios', 'Accessories', 'Spells', 'Incantations', 'Spirit Ashes', 'Spirits', 'Souls', 'Gems', 'Drinks', 'Gourds', 'Goods', 'Key Items', 'Phantom Edges', 'Defense Parts', 'Legion Arms', 'Relics', 'Books and Records', 'Upgrade Materials', '']) {
    for (const name of words) { const picture = pictures.bundled({ name, category }); if (!there.has(picture)) missing.add(`${picture} (${name})`); }
  }
  for (const game of ['witcher-3', 'gta-vice-city', 'devil-may-cry-1']) {
    pictures.useGame(game);
    for (const category of ['Weapons', 'Crossbows', 'Armour', 'Horse gear', 'Potions', 'Oils', 'Bombs', 'Runes and glyphs', 'Mutagens', 'Dyes', 'Trophies', 'Items', 'Key items', 'Other', '']) {
      for (const name of words) { const picture = pictures.bundled({ name, category }); if (!there.has(picture)) missing.add(`${game}: ${picture} (${name})`); }
    }
  }
  for (const [game, kinds] of Object.entries({
    'crimson-desert': ['Abyss Gear', 'Alchemy Material', 'Alchemy Result', 'Animal', 'Body armour', 'Cultivation Item', 'Currency', 'Eyewear', 'Feed', 'Furniture', 'Headgear', 'Horse Tack', 'Ingredient', 'Mount Equipment',
      'One-Handed Weapon', 'Pack', 'Pet Equipment', 'Projectile', 'Provisions', 'Ranged Weapon', 'Ring', 'Tool', 'Two-Handed Weapon', 'Unpackaged Trade Good'],
    'kingdom-hearts-3': ['Consumables', 'Tents and boosts', 'Keyblades', 'Staves', 'Weapons of the guests', 'Armour', 'Accessories', 'Dishes', 'Key items', 'Gummi blocks and prizes', 'Synthesis materials'],
    'dragon-quest-3': ['Weapons', 'Helmets', 'Items'], 'aliens-fireteam-elite-2': ['Attachments', 'Challenge cards', 'Class perks', 'Decals', 'Intel', 'Outfits', 'Weapon colours'], 'rise-of-the-ronin': ['Gear', 'Materials', ''],
  })) {
    pictures.useGame(game);
    const names = new Set(JSON.stringify(JSON.parse(fs.readFileSync(path.join(DATA, `${game.replace('-elite-2', '')}.json`), 'utf8'))).match(/[^"\\]{3,80}/g));
    for (const category of kinds) for (const name of names) { const picture = pictures.bundled({ name, category }); if (!there.has(picture)) missing.add(`${game}: ${picture} (${name})`); }
  }
  assert.deepEqual([...missing], []);
  pictures.useGame('');
});

test('every game of the hub has its image', () => {
  const { groups } = JSON.parse(fs.readFileSync(path.join(DATA, 'editors.json'), 'utf8'));
  for (const { id } of groups.flatMap(group => group.editors)) {
    assert.ok(fs.existsSync(path.join(UI, 'enhanced/covers', `${id}.webp`)), id);
    assert.notEqual(icons.themeOf(id).emblem, 'misc', id);
  }
});

test('a game is found by its short name, its number and its title ID', () => {
  const { groups } = JSON.parse(fs.readFileSync(path.join(DATA, 'editors.json'), 'utf8'));
  const all = text => groups.flatMap(group => group.editors.map(editor => ({ id: editor.id, name: editor.name, group: group.name, note: page.findable(editor, text) })));
  const found = text => items.matching(all(text), text).map(one => one.id);
  assert.deepEqual(found('gta 5'), ['gta-5']);
  assert.deepEqual(found('god of war 3'), ['god-of-war-3']);
  assert.deepEqual(found('cusa00411'), ['gta-5']);
  assert.equal(found('need for speed').length, 5);
});

test('the hub shows twenty games a page, by saga, open or locked', async () => {
  const { JSDOM } = require('jsdom');
  const { document } = new JSDOM('<main></main>').window;
  const container = document.querySelector('main');
  const catalogue = JSON.parse(fs.readFileSync(path.join(DATA, 'editors.json'), 'utf8'));
  const all = catalogue.groups.flatMap(group => group.editors);
  const view = page.createPage({ document, container, actions: { run: async () => [] }, api: { list: async () => catalogue } });
  await view.load();
  await new Promise(resolve => { setTimeout(resolve, 0); });
  const tiles = () => [...container.querySelectorAll('.se-tile')].map(one => one.dataset.editor);
  const press = selector => container.querySelector(selector).click();
  assert.equal(tiles().length, 20);
  assert.equal(container.querySelectorAll('.se-page').length, Math.ceil(all.length / 20));
  const seen = [];
  for (let at = 0; at < container.querySelectorAll('.se-page').length; at += 1) {
    container.querySelectorAll('.se-page')[at].click();
    seen.push(...tiles());
    assert.ok(container.querySelector('.se-support'), 'the people are on every page');
  }
  assert.deepEqual(seen, all.map(editor => editor.id));
  press('[data-choice="dragon-ball"]');
  assert.deepEqual(tiles(), catalogue.groups.find(group => group.id === 'dragon-ball').editors.map(editor => editor.id));
  assert.equal(container.querySelector('.se-pager').hidden, true);
  press('[data-choice="locked"]');
  assert.deepEqual(tiles(), all.filter(editor => editor.id.startsWith('dragon-ball') && editor.status === 'locked').map(editor => editor.id));
  press('.se-sagas [data-choice=""]');
  assert.equal(tiles().length, all.filter(editor => editor.status === 'locked').length);
});

test('a save of the second game of a saga is not one of the first', () => {
  const saves = [{ titleId: 'PPSA99999', title: 'DRAGON BALL XENOVERSE 2' }, { titleId: 'CUSA99999', title: 'DRAGON BALL XENOVERSE' }];
  const names = ['DRAGON BALL XENOVERSE', 'DRAGON BALL XENOVERSE 2'];
  assert.deepEqual(names.map(titleName => page.matchingSaves(saves, { titleName }, new Set(), names)), [[saves[1]], [saves[0]]]);
});
